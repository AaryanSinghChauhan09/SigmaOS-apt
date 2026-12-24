//! SigmaOS apt — APT package manager wrapper.
//!
//! Delegates to the system's apt-get while tracking installations
//! in the SigmaOS state database.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use thiserror::Error;

pub mod sources;

#[derive(Debug, Error)]
pub enum AptError {
    #[error("Command failed: {0}")]
    CommandFailed(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("APT not found in PATH")]
    AptNotFound,
    #[error("invalid .deb package: {0}")]
    InvalidDeb(#[from] sigmaos_dpkg::DebError),
    #[error("invalid package metadata: {0}")]
    Control(#[from] sigmaos_dpkg::ControlError),
}

/// Package information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    /// Package name.
    pub name: String,
    /// Version.
    pub version: Option<String>,
    /// Description.
    pub description: Option<String>,
    /// Architecture.
    pub architecture: Option<String>,
    /// Whether installed.
    pub installed: bool,
    /// Installation time.
    pub installed_at: Option<DateTime<Utc>>,
}

/// APT manager state.
pub struct AptManager {
    /// Tracked packages.
    pub packages: HashMap<String, Package>,
    /// State file path.
    pub state_path: PathBuf,
}

fn check_program_available(program: &str) -> Result<(), AptError> {
    let result = Command::new(program)
        .arg("--version")
        .output()
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                AptError::AptNotFound
            } else {
                AptError::Io(error)
            }
        })?;
    if result.status.success() {
        Ok(())
    } else {
        Err(AptError::CommandFailed(format!(
            "{program} --version failed: {}",
            String::from_utf8_lossy(&result.stderr)
        )))
    }
}

impl AptManager {
    /// Creates a new manager, loading state if present.
    pub fn new(state_path: PathBuf) -> Result<Self, AptError> {
        let mut packages = HashMap::new();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                packages: Vec<Package>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for pkg in p.packages {
                    packages.insert(pkg.name.clone(), pkg);
                }
            }
        }

        Ok(Self {
            packages,
            state_path,
        })
    }

    /// Persists state to disk.
    pub fn save(&self) -> Result<(), AptError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            packages: Vec<&'a Package>,
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            packages: self.packages.values().collect(),
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    /// Checks if apt-get is available.
    pub fn check_apt_available(&self) -> Result<(), AptError> {
        check_program_available("apt-get")
    }

    /// Installs packages.
    pub fn install(&mut self, packages: &[String]) -> Result<(), AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-get")
            .arg("install")
            .arg("-y")
            .args(packages)
            .output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get install failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        for pkg in packages {
            // apt accepts pkg=version, pkg/suite, pkg* — track the bare name.
            let name = pkg.split(['=', '/']).next().unwrap_or(pkg);
            self.packages.insert(
                name.to_string(),
                Package {
                    name: name.to_string(),
                    version: None,
                    description: None,
                    architecture: None,
                    installed: true,
                    installed_at: Some(Utc::now()),
                },
            );
        }
        Ok(())
    }

    /// Installs a local `.deb` file via `apt-get install <path>`, resolving
    /// its dependencies through the configured APT sources. Package metadata
    /// is read from the archive's control stanza before install.
    pub fn install_local(&mut self, deb_path: &str) -> Result<Package, AptError> {
        self.check_apt_available()?;
        let bytes = fs::read(deb_path)?;
        let archive = sigmaos_dpkg::DebArchive::parse(&bytes)?;
        let control = archive.control()?;
        let name = control.package()?.to_string();
        let version = control.get("Version").map(str::to_string);
        let architecture = control.get("Architecture").map(str::to_string);

        let result = Command::new("apt-get")
            .arg("install")
            .arg("-y")
            .arg("--")
            .arg(deb_path)
            .output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get install {deb_path} failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }

        let pkg = Package {
            name: name.clone(),
            version,
            description: control.get("Description").map(str::to_string),
            architecture,
            installed: true,
            installed_at: Some(Utc::now()),
        };
        self.packages.insert(name, pkg.clone());
        Ok(pkg)
    }

    /// Reads the control stanza of a local `.deb` without installing it.
    pub fn inspect_local(&self, deb_path: &str) -> Result<sigmaos_dpkg::Control, AptError> {
        let bytes = fs::read(deb_path)?;
        Ok(sigmaos_dpkg::read_control(&bytes)?)
    }

    /// Removes packages.
    pub fn remove(&mut self, packages: &[String]) -> Result<(), AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-get")
            .arg("remove")
            .arg("-y")
            .args(packages)
            .output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get remove failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        for pkg in packages {
            let name = pkg.split(['=', '/']).next().unwrap_or(pkg);
            if let Some(p) = self.packages.get_mut(name) {
                p.installed = false;
                p.installed_at = None;
            }
        }
        Ok(())
    }

    /// Updates package lists.
    pub fn update(&self) -> Result<(), AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-get").arg("update").output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get update failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(())
    }

    /// Upgrades packages.
    pub fn upgrade(&self) -> Result<(), AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-get").arg("upgrade").arg("-y").output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get upgrade failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(())
    }

    /// Searches for packages.
    pub fn search(&self, query: &str) -> Result<String, AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-cache")
            .arg("search")
            .arg(query)
            .output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-cache search failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    /// Shows package info.
    pub fn info(&self, package: &str) -> Result<String, AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-cache")
            .arg("show")
            .arg(package)
            .output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-cache show failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    /// Lists installed packages.
    pub fn list(&self, query: Option<&str>) -> Result<String, AptError> {
        self.check_apt_available()?;
        let result = Command::new("dpkg").arg("-l").output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "dpkg -l failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        let output = String::from_utf8_lossy(&result.stdout);
        let filtered = if let Some(q) = query {
            output
                .lines()
                .filter(|line| line.starts_with("ii") && line.contains(q))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            output
                .lines()
                .filter(|line| line.starts_with("ii"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        Ok(filtered)
    }

    /// Lists files in a package.
    pub fn files(&self, package: &str) -> Result<String, AptError> {
        self.check_apt_available()?;
        let result = Command::new("dpkg").arg("-L").arg(package).output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "dpkg -L failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    /// Cleans package cache.
    pub fn clean(&self) -> Result<(), AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-get").arg("clean").output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get clean failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(())
    }

    /// Autoremoves unused dependencies.
    pub fn autoremove(&self) -> Result<(), AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-get")
            .arg("autoremove")
            .arg("-y")
            .output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get autoremove failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(())
    }

    /// Checks system consistency.
    pub fn check(&self, package: Option<&str>) -> Result<String, AptError> {
        self.check_apt_available()?;
        let result = if let Some(pkg) = package {
            Command::new("dpkg").arg("-V").arg(pkg).output()?
        } else {
            Command::new("dpkg").arg("--audit").output()?
        };
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "dpkg check failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    /// Queries `apt-cache policy <package>` and returns the parsed
    /// candidate/installed version table.
    pub fn policy(&self, package: &str) -> Result<PolicyInfo, AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-cache")
            .arg("policy")
            .arg(package)
            .output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-cache policy failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(parse_policy(&String::from_utf8_lossy(&result.stdout)))
    }

    /// Gets a tracked package.
    pub fn get_package(&self, name: &str) -> Option<&Package> {
        self.packages.get(name)
    }

    /// Lists tracked packages.
    pub fn list_tracked(&self) -> Vec<&Package> {
        self.packages.values().collect()
    }

    /// Dry-run: runs `apt-get -s <args>` and parses the simulated
    /// transaction into structured `SimStep`s, like `apt-get -s`
    /// output (`Inst`/`Conf`/`Remv`/`Purg` lines).
    pub fn simulate(&self, args: &[String]) -> Result<SimulatedPlan, AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-get").arg("-s").args(args).output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get -s failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(parse_simulation(&String::from_utf8_lossy(&result.stdout)))
    }
}

/// One line of an `apt-get -s` transaction plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimStep {
    /// Action: `Inst`, `Conf`, `Remv`, or `Purg`.
    pub action: SimAction,
    /// Package name.
    pub package: String,
    /// Version, when present (e.g. `Inst foo (1.0-1 Debian:12 [amd64])`).
    pub version: Option<String>,
}

/// Simulated transaction action (apt's single-letter codes expanded).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimAction {
    /// `Inst` — unpack/install.
    Inst,
    /// `Conf` — configure.
    Conf,
    /// `Remv` — remove.
    Remv,
    /// `Purg` — purge.
    Purg,
}

impl SimAction {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "Inst" => Some(Self::Inst),
            "Conf" => Some(Self::Conf),
            "Remv" => Some(Self::Remv),
            "Purg" => Some(Self::Purg),
            _ => None,
        }
    }
}

/// Parsed `apt-get -s` output.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SimulatedPlan {
    /// Ordered transaction steps.
    pub steps: Vec<SimStep>,
    /// Summary counts from the `N upgraded, N newly installed, ...` line.
    pub upgraded: u32,
    pub newly_installed: u32,
    pub to_remove: u32,
    pub kept_back: u32,
}

impl SimulatedPlan {
    /// Packages that would be installed (Inst steps, deduplicated).
    pub fn installs(&self) -> Vec<&str> {
        let mut seen = std::collections::BTreeSet::new();
        self.steps
            .iter()
            .filter(|s| s.action == SimAction::Inst)
            .filter(|s| seen.insert(s.package.as_str()))
            .map(|s| s.package.as_str())
            .collect()
    }

    /// Packages that would be removed (Remv/Purg steps).
    pub fn removals(&self) -> Vec<&str> {
        let mut seen = std::collections::BTreeSet::new();
        self.steps
            .iter()
            .filter(|s| matches!(s.action, SimAction::Remv | SimAction::Purg))
            .filter(|s| seen.insert(s.package.as_str()))
            .map(|s| s.package.as_str())
            .collect()
    }
}

/// Parses `apt-get -s` stdout into a [`SimulatedPlan`].
pub fn parse_simulation(text: &str) -> SimulatedPlan {
    let mut plan = SimulatedPlan::default();
    for line in text.lines() {
        let line = line.trim();
        // "0 upgraded, 1 newly installed, 0 to remove and 0 not upgraded."
        if line.contains("upgraded,") {
            let nums: Vec<u32> = line
                .split(|c: char| !c.is_ascii_digit())
                .filter(|t| !t.is_empty())
                .filter_map(|t| t.parse().ok())
                .collect();
            if nums.len() >= 4 {
                plan.upgraded = nums[0];
                plan.newly_installed = nums[1];
                plan.to_remove = nums[2];
                plan.kept_back = nums[3];
            }
            continue;
        }
        // "Inst foo (1.2-3 Debian:12 [amd64])" / "Remv foo [1.2-3]"
        let mut parts = line.split_whitespace();
        let Some(action) = parts.next().and_then(SimAction::parse) else {
            continue;
        };
        let Some(package) = parts.next() else {
            continue;
        };
        let rest = parts.collect::<Vec<_>>().join(" ");
        // "Inst pkg [old] (newver repo [arch])" — version is the first
        // token of the parenthesized group; fall back to [arch] group.
        let version = rest
            .split('(')
            .nth(1)
            .and_then(|s| s.split(')').next())
            .and_then(|s| s.split_whitespace().next())
            .map(str::to_string)
            .or_else(|| {
                rest.split('[')
                    .nth(1)
                    .and_then(|s| s.split(']').next())
                    .map(str::trim)
                    .map(str::to_string)
            });
        plan.steps.push(SimStep {
            action,
            package: package.to_string(),
            version,
        });
    }
    plan
}

/// One version line from `apt-cache policy` output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyVersion {
    /// Package version string.
    pub version: String,
    /// Repository priority (`***` = installed-only, `500` typical).
    pub priority: Option<String>,
}

/// Parsed `apt-cache policy` result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyInfo {
    /// Queried package name.
    pub package: String,
    /// Currently installed version, if any.
    pub installed: Option<String>,
    /// Candidate version apt would install.
    pub candidate: Option<String>,
    /// All known versions with priorities.
    pub versions: Vec<PolicyVersion>,
}

/// Parse `apt-cache policy <pkg>` output:
/// `pkg`\n  Installed: x\n  Candidate: y\n  Version table:\n  *** x 500\n      500 uri suite/component arch=amd64\n```
pub fn parse_policy(text: &str) -> PolicyInfo {
    let mut info = PolicyInfo {
        package: String::new(),
        installed: None,
        candidate: None,
        versions: Vec::new(),
    };
    for line in text.lines() {
        if line.starts_with("  Installed:") {
            let v = line.trim_start_matches("  Installed:").trim();
            if v != "(none)" {
                info.installed = Some(v.to_string());
            }
        } else if line.starts_with("  Candidate:") {
            let v = line.trim_start_matches("  Candidate:").trim();
            if v != "(none)" {
                info.candidate = Some(v.to_string());
            }
        } else if !line.starts_with(' ') && !line.is_empty() && info.package.is_empty() {
            info.package = line.trim().trim_end_matches(':').to_string();
        } else if line.starts_with(' ') {
            // Version-table rows look like "  *** 1.2.3-1 500" or
            // "     1.2.3-1 500"; deeper origin lines ("        500
            // http://… suite/component …") have more tokens and are skipped.
            let trimmed = line.trim();
            let mut parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.first() == Some(&"***") {
                parts.remove(0);
            }
            // Priority column is always numeric; origin lines pair a
            // numeric priority with a URI/path second token — excluded.
            if parts.len() == 2
                && !trimmed.ends_with(':')
                && parts[1].chars().all(|c| c.is_ascii_digit())
            {
                let version = parts[0].to_string();
                let priority = parts[1].to_string();
                if !info
                    .versions
                    .iter()
                    .any(|v| v.version == version && v.priority == Some(priority.clone()))
                {
                    info.versions.push(PolicyVersion {
                        version,
                        priority: Some(priority),
                    });
                }
            }
        }
    }
    info
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn parse_policy_extracts_installed_candidate_and_versions_aaa() {
        // Arrange — real apt-cache policy shape incl. origin lines.
        let text = "firefox-esr:\n\
             \x20 Installed: 140.0esr-1\n\
             \x20 Candidate: 140.0esr-1\n\
             \x20 Version table:\n\
             \x20 *** 140.0esr-1 500\n\
             \x20     \x20 500 http://deb.debian.org/debian trixie/main amd64 Packages\n\
             \x20     \x20 100 http://deb.debian.org/debian trixie-updates/main amd64 Packages\n\
             \x20     \x20 100 /var/lib/dpkg/status\n\
             \x20     1.2.3-1 100\n";

        // Act
        let info = parse_policy(text);

        // Assert
        assert_eq!(info.package, "firefox-esr");
        assert_eq!(info.installed.as_deref(), Some("140.0esr-1"));
        assert_eq!(info.candidate.as_deref(), Some("140.0esr-1"));
        assert_eq!(info.versions.len(), 2);
        assert_eq!(info.versions[0].version, "140.0esr-1");
        assert_eq!(info.versions[0].priority.as_deref(), Some("500"));
        assert_eq!(info.versions[1].version, "1.2.3-1");
    }

    #[test]
    fn parse_policy_handles_not_installed_and_no_candidate_aaa() {
        // Arrange
        let text = "newpkg:\n  Installed: (none)\n  Candidate: (none)\n";

        // Act
        let info = parse_policy(text);

        // Assert
        assert_eq!(info.package, "newpkg");
        assert_eq!(info.installed, None);
        assert_eq!(info.candidate, None);
        assert!(info.versions.is_empty());
    }

    #[test]
    fn missing_package_tool_returns_not_found_without_external_which() {
        let error = check_program_available("/sigmaos-test-missing-apt-get").unwrap_err();

        assert!(matches!(error, AptError::AptNotFound));
    }

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apt.json");
        let mgr = AptManager::new(path).unwrap();
        assert_eq!(mgr.packages.len(), 0);
    }

    #[test]
    fn test_package_creation() {
        let pkg = Package {
            name: "test".to_string(),
            version: Some("1.0".to_string()),
            description: None,
            architecture: None,
            installed: true,
            installed_at: Some(Utc::now()),
        };
        assert_eq!(pkg.name, "test");
        assert!(pkg.installed);
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apt.json");
        let mut mgr = AptManager::new(path.clone()).unwrap();
        mgr.packages.insert(
            "test".to_string(),
            Package {
                name: "test".to_string(),
                version: None,
                description: None,
                architecture: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );
        mgr.save().unwrap();

        let loaded = AptManager::new(path).unwrap();
        assert_eq!(loaded.packages.len(), 1);
    }

    #[test]
    fn test_remove_tracking() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apt.json");
        let mut mgr = AptManager::new(path).unwrap();
        mgr.packages.insert(
            "test".to_string(),
            Package {
                name: "test".to_string(),
                version: None,
                description: None,
                architecture: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );

        mgr.packages.get_mut("test").unwrap().installed = false;
        assert!(!mgr.packages.get("test").unwrap().installed);
    }

    #[test]
    fn test_package_not_installed() {
        let pkg = Package {
            name: "test".to_string(),
            version: None,
            description: None,
            architecture: None,
            installed: false,
            installed_at: None,
        };
        assert!(!pkg.installed);
        assert!(pkg.installed_at.is_none());
    }

    #[test]
    fn test_error_display() {
        let err = AptError::AptNotFound;
        assert!(err.to_string().contains("APT not found"));
    }

    #[test]
    fn test_save_creates_directories() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("nested/dir/apt.json");
        let mgr = AptManager::new(path.clone()).unwrap();
        mgr.save().unwrap();
        assert!(path.exists());
    }

    #[test]
    fn test_load_nonexistent_file() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("nonexistent.json");
        let mgr = AptManager::new(path).unwrap();
        assert_eq!(mgr.packages.len(), 0);
    }

    #[test]
    fn test_get_package() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apt.json");
        let mut mgr = AptManager::new(path).unwrap();
        mgr.packages.insert(
            "test".to_string(),
            Package {
                name: "test".to_string(),
                version: None,
                description: None,
                architecture: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );

        assert!(mgr.get_package("test").is_some());
        assert!(mgr.get_package("nonexistent").is_none());
    }

    #[test]
    fn test_list_tracked() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apt.json");
        let mut mgr = AptManager::new(path).unwrap();
        mgr.packages.insert(
            "test1".to_string(),
            Package {
                name: "test1".to_string(),
                version: None,
                description: None,
                architecture: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );
        mgr.packages.insert(
            "test2".to_string(),
            Package {
                name: "test2".to_string(),
                version: None,
                description: None,
                architecture: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );

        let tracked = mgr.list_tracked();
        assert_eq!(tracked.len(), 2);
    }

    #[test]
    fn arrange_sim_output_act_parse_assert_steps() {
        let out = "NOTE: This is only a simulation!\n\
                   Reading package lists... Done\n\
                   The following NEW packages will be installed:\n\
                     hello foo\n\
                   0 upgraded, 2 newly installed, 0 to remove and 0 not upgraded.\n\
                   Inst hello (2.12.1 Debian:12.5 [amd64]) []\n\
                   Inst foo (1.0-1 Debian:12 [all]) []\n\
                   Conf hello (2.12.1 Debian:12.5 [amd64]) []\n\
                   Conf foo (1.0-1 Debian:12 [all]) []\n";
        let plan = parse_simulation(out);
        assert_eq!(plan.steps.len(), 4);
        assert_eq!(plan.newly_installed, 2);
        assert_eq!(plan.installs(), vec!["hello", "foo"]);
        let hello = &plan.steps[0];
        assert_eq!(hello.action, SimAction::Inst);
        assert_eq!(hello.package, "hello");
        assert_eq!(hello.version.as_deref(), Some("2.12.1"));
    }

    #[test]
    fn arrange_sim_upgrade_act_parse_assert_old_new() {
        // Upgrade lines carry [old] before the (new repo [arch]) group.
        let out = "1 upgraded, 0 newly installed, 0 to remove and 0 not upgraded.\n\
                   Inst bash [5.1-2] (5.1-6 Debian:12 [amd64]) []\n\
                   Conf bash (5.1-6 Debian:12 [amd64]) []\n";
        let plan = parse_simulation(out);
        assert_eq!(plan.upgraded, 1);
        assert_eq!(plan.steps[0].version.as_deref(), Some("5.1-6"));
    }

    #[test]
    fn arrange_sim_remove_act_parse_assert_removals() {
        let out = "0 upgraded, 0 newly installed, 1 to remove and 0 not upgraded.\n\
                   Remv oldpkg [1.0-1]\n\
                   Purg oldpkg [1.0-1]\n";
        let plan = parse_simulation(out);
        assert_eq!(plan.to_remove, 1);
        assert_eq!(plan.removals(), vec!["oldpkg"]);
        assert!(plan.installs().is_empty());
    }

    #[test]
    fn arrange_sim_noise_act_parse_assert_no_false_steps() {
        let plan = parse_simulation(
            "E: Unable to locate package foo\n\
             Reading package lists... Done\n\
             Building dependency tree... Done\n",
        );
        assert!(plan.steps.is_empty());
        assert_eq!(plan.upgraded, 0);
    }
}
