// SPDX-License-Identifier: GPL-3.0-or-later
//! `/etc/apt/sources.list` and `sources.list.d/*.sources` parsing.
//!
//! Supports the classic one-line format:
//! `deb [ options ] uri suite [component...]`
//! (`deb-src` for source indexes) and the deb822 `.sources` format with
//! `Types:`/`URIs:`/`Suites:`/`Components:` fields (multi-valued,
//! space-separated on one line or one-per-line continuations).

use std::fmt;
use std::path::Path;

/// A parsed apt source entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceEntry {
    /// `deb` or `deb-src`.
    pub kind: SourceKind,
    /// Mirror URI (may be `cdrom:[label]`, `file:`, `http(s):`, ...).
    pub uri: String,
    /// Suite (e.g. `stable`, `trixie`, `stable-updates`).
    pub suite: String,
    /// Distributions/components (e.g. `main contrib non-free`).
    pub components: Vec<String>,
    /// Options from `[...]` (e.g. `arch=amd64`, `trusted=yes`).
    pub options: Vec<String>,
}

/// Source entry kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    /// Binary packages.
    Deb,
    /// Source packages.
    DebSrc,
}

impl SourceKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Deb => "deb",
            Self::DebSrc => "deb-src",
        }
    }
}

/// Errors produced while parsing sources files.
#[derive(Debug)]
pub enum SourcesError {
    /// I/O failure reading a sources file.
    Io(std::io::Error),
    /// A line could not be parsed.
    BadLine(String),
}

impl fmt::Display for SourcesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::BadLine(l) => write!(f, "unparseable sources line: {l}"),
        }
    }
}

impl std::error::Error for SourcesError {}

impl From<std::io::Error> for SourcesError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Parse one-line `deb`/`deb-src` sources.list format. Comments (`#`)
/// and blank lines are skipped; continuation via trailing `\` is not
/// part of the format (each entry is a single line).
pub fn parse_line(line: &str) -> Result<Option<SourceEntry>, SourcesError> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(None);
    }
    let mut rest = line;
    let kind = if let Some(r) = rest.strip_prefix("deb-src") {
        rest = r.trim_start();
        SourceKind::DebSrc
    } else if let Some(r) = rest.strip_prefix("deb") {
        // `deb` must be followed by whitespace or `[` to avoid matching
        // words like `debug`.
        if r.starts_with(' ') || r.starts_with('\t') || r.starts_with('[') {
            rest = r.trim_start();
            SourceKind::Deb
        } else {
            return Err(SourcesError::BadLine(line.to_string()));
        }
    } else {
        return Err(SourcesError::BadLine(line.to_string()));
    };

    let mut options = Vec::new();
    if let Some(r) = rest.strip_prefix('[') {
        let Some(end) = r.find(']') else {
            return Err(SourcesError::BadLine(line.to_string()));
        };
        options = r[..end]
            .split(|c: char| c.is_whitespace() || c == ',')
            .map(str::trim)
            .filter(|o| !o.is_empty())
            .map(str::to_string)
            .collect();
        rest = r[end + 1..].trim_start();
    }

    let mut fields = rest.split_whitespace();
    let (Some(uri), Some(suite)) = (fields.next(), fields.next()) else {
        return Err(SourcesError::BadLine(line.to_string()));
    };
    Ok(Some(SourceEntry {
        kind,
        uri: uri.to_string(),
        suite: suite.to_string(),
        components: fields.map(str::to_string).collect(),
        options,
    }))
}

/// Parse a whole sources.list file (one-line format).
pub fn parse_list(text: &str) -> Result<Vec<SourceEntry>, SourcesError> {
    text.lines()
        .map(parse_line)
        .collect::<Result<Vec<_>, _>>()
        .map(|v| v.into_iter().flatten().collect())
}

/// Parse deb822 `.sources` format. Stanzas are separated by blank lines;
/// `Types:`/`URIs:`/`Suites:`/`Components:` may repeat or be
/// space-separated. Each combination of type×uri×suite yields one
/// [`SourceEntry`].
pub fn parse_sources_deb822(text: &str) -> Result<Vec<SourceEntry>, SourcesError> {
    let mut entries = Vec::new();
    let mut types: Vec<String> = Vec::new();
    let mut uris: Vec<String> = Vec::new();
    let mut suites: Vec<String> = Vec::new();
    let mut components: Vec<String> = Vec::new();
    let mut options: Vec<String> = Vec::new();

    let mut flush = |types: &mut Vec<String>,
                     uris: &mut Vec<String>,
                     suites: &mut Vec<String>,
                     components: &mut Vec<String>,
                     options: &mut Vec<String>| {
        for t in types.drain(..) {
            let kind = match t.as_str() {
                "deb" => SourceKind::Deb,
                "deb-src" => SourceKind::DebSrc,
                _ => continue,
            };
            for uri in uris.iter() {
                for suite in suites.iter() {
                    entries.push(SourceEntry {
                        kind,
                        uri: uri.clone(),
                        suite: suite.clone(),
                        components: components.clone(),
                        options: options.clone(),
                    });
                }
            }
        }
        uris.clear();
        suites.clear();
        components.clear();
        options.clear();
    };

    let mut current_key: Option<String> = None;
    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with('#') {
            continue;
        }
        if trimmed.is_empty() {
            flush(
                &mut types,
                &mut uris,
                &mut suites,
                &mut components,
                &mut options,
            );
            current_key = None;
            continue;
        }
        if raw.starts_with(' ') || raw.starts_with('\t') {
            // Continuation: append to last multi-value field.
            let value = raw.trim();
            if let Some(key) = &current_key {
                let target = match key.as_str() {
                    "Types" => &mut types,
                    "URIs" => &mut uris,
                    "Suites" => &mut suites,
                    "Components" => &mut components,
                    "Signed-By" | "Check-Valid-Until" | "Target" | "Repo-Name" => &mut options,
                    _ => continue,
                };
                target.extend(value.split_whitespace().map(str::to_string));
            }
            continue;
        }
        let Some((key, value)) = raw.split_once(':') else {
            return Err(SourcesError::BadLine(raw.to_string()));
        };
        let key = key.trim().to_string();
        let value = value.trim().to_string();
        current_key = Some(key.clone());
        match key.as_str() {
            "Types" => types.extend(value.split_whitespace().map(str::to_string)),
            "URIs" => uris.extend(value.split_whitespace().map(str::to_string)),
            "Suites" => suites.extend(value.split_whitespace().map(str::to_string)),
            "Components" => components.extend(value.split_whitespace().map(str::to_string)),
            "Signed-By" | "Check-Valid-Until" | "Target" | "Repo-Name" => {
                options.push(format!("{key}={value}"));
            }
            _ => {}
        }
    }
    flush(
        &mut types,
        &mut uris,
        &mut suites,
        &mut components,
        &mut options,
    );
    Ok(entries)
}

/// Load all sources from a directory in Debian layout: `sources.list`
/// plus `sources.list.d/*.{list,sources}`. Missing pieces are skipped.
pub fn load_dir(dir: &Path) -> Result<Vec<SourceEntry>, SourcesError> {
    let mut out = Vec::new();
    let main = dir.join("sources.list");
    if let Ok(text) = std::fs::read_to_string(&main) {
        out.extend(parse_list(&text)?);
    }
    let d = dir.join("sources.list.d");
    if let Ok(rd) = std::fs::read_dir(&d) {
        let mut files: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        files.sort();
        for f in files {
            let name = f.file_name().unwrap_or_default().to_string_lossy();
            let Ok(text) = std::fs::read_to_string(&f) else {
                continue;
            };
            if name.ends_with(".sources") {
                out.extend(parse_sources_deb822(&text)?);
            } else if name.ends_with(".list") {
                out.extend(parse_list(&text)?);
            }
        }
    }
    Ok(out)
}

/// Render entries back as sources.list lines (round-trip format).
pub fn to_list_lines(entries: &[SourceEntry]) -> String {
    let mut out = String::new();
    for e in entries {
        let mut line = format!("{} ", e.kind.as_str());
        if !e.options.is_empty() {
            line.push_str(&format!("[{}] ", e.options.join(", ")));
        }
        line.push_str(&e.uri);
        line.push(' ');
        line.push_str(&e.suite);
        for c in &e.components {
            line.push(' ');
            line.push_str(c);
        }
        out.push_str(&line);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_classic_line() {
        // Arrange & Act
        let e =
            parse_line("deb http://deb.debian.org/debian trixie main contrib non-free-firmware")
                .unwrap()
                .unwrap();
        // Assert
        assert_eq!(e.kind, SourceKind::Deb);
        assert_eq!(e.uri, "http://deb.debian.org/debian");
        assert_eq!(e.suite, "trixie");
        assert_eq!(e.components, vec!["main", "contrib", "non-free-firmware"]);
    }

    #[test]
    fn parses_options_and_debsrc() {
        // Arrange & Act
        let e = parse_line("deb-src [arch=amd64 trusted=yes] https://x stable main")
            .unwrap()
            .unwrap();
        // Assert
        assert_eq!(e.kind, SourceKind::DebSrc);
        assert_eq!(e.options, vec!["arch=amd64", "trusted=yes"]);
    }

    #[test]
    fn skips_comments_and_blanks() {
        assert!(parse_line("# comment").unwrap().is_none());
        assert!(parse_line("   ").unwrap().is_none());
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_line("not-a-source").is_err());
    }

    #[test]
    fn parses_deb822_sources() {
        // Arrange
        let text = "Types: deb deb-src\nURIs: https://x https://y\nSuites: stable\nComponents: main contrib\n\nTypes: deb\nURIs: cdrom:[label]\nSuites: oldstable\nComponents: main\n";
        // Act
        let v = parse_sources_deb822(text).unwrap();
        // Assert — 2 types × 2 uris × 1 suite = 4 + 1 = 5
        assert_eq!(v.len(), 5);
        assert!(v.iter().any(|e| e.uri == "cdrom:[label]"));
        assert!(v.iter().any(|e| e.kind == SourceKind::DebSrc));
    }

    #[test]
    fn roundtrip_list_lines() {
        // Arrange
        let text = "deb https://x stable main\n# c\ndeb-src https://y sid contrib\n";
        let entries = parse_list(text).unwrap();
        // Act
        let out = to_list_lines(&entries);
        // Assert
        assert!(out.contains("deb https://x stable main"));
        assert!(out.contains("deb-src https://y sid contrib"));
        assert!(!out.contains('#'));
    }
}
