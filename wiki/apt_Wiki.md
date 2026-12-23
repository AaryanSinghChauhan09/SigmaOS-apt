# SigmaOS-apt Component Wiki

SigmaOS package-management API for APT operations, package metadata, local package inspection, and classic plus deb822 source configuration parsing

## Component contract

- **Provides:** `package_manager`
- **Depends on:** SigmaOS-dpkg
- **Maturity:** Alpha

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

- Run the build/test/lint gates documented in `AGENTS.md` and `README.md`
  before committing (e.g. `cargo build`, `cargo test`,
  `cargo clippy -- -D warnings`, `cargo fmt --check` for Rust crates).
- Agents must read `.agents/skills/sigmaos-apt-maintenance/SKILL.md` before changing code, tests, manifests, or docs.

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

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation status is established from the component repository's source, CI, and release evidence.*
