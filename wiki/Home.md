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

## Debian-Track Readiness (Debian/Mint-style stability)

On the Debian track, `sigmaos-apt` wraps host APT operations (never bypasses signature checks):

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-apt`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] Verify read-only source discovery and installed-package listing against Debian stable point releases; bump `COMPONENT.toml` `next_milestone` when a gate flips.

## Maintenance & R&D (Debian-like stability)

- Track Debian `apt` stable releases and backport safe read-only discovery semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every `sigmaos-apt` subcommand vs. Debian `apt` reference behavior, with exit-code fidelity notes.
- Regression watch: run discovery tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: atomic package-state tracking with write-ahead staging for interruption-safe updates.

## Wiki

- [GITHUB-WIKI.md](../GITHUB-WIKI.md) — in-repo wiki fallback (GitHub Wiki not initialized)
