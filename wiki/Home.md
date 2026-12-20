# SigmaOS-apt

SigmaOS APT package-management API, CLI wrapper, and `deb822`/classic sources parser (`#![forbid(unsafe_code)]`, `GPL-3.0-or-later`).

## Capabilities

- Parses classic one-line `sources.list` entries and `deb822` `.sources` stanzas (including `Enabled`, `Types`, `URIs`, `Suites`, `Components`, and `Signed-By`).
- Wraps APT operations while tracking package state in the SigmaOS database with `SigmaOS-dpkg` integration.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --offline` (25 unit + 2 integration tests)

## Roadmap

- Expand `trixie` + `trixie-sigmaos` container verification for source discovery, installed-package listing, and availability checks.

## Wiki

- [GITHUB-WIKI.md](../GITHUB-WIKI.md) — in-repo wiki fallback (GitHub Wiki not initialized)
