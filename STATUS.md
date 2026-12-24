# SigmaOS-apt — current status

> Inspected: 2026-12-12 · License: GPL-3.0-or-later · Maturity: Alpha

## Implementation

- Rust library and CLI wrap host APT operations and track SigmaOS package state.
- Supports install/remove/search/update/info/list/check/files/clean/upgrade/autoremove, local `.deb` inspection, and simulated operation parsing.
- Read-only source discovery parses classic `.list` and deb822 `.sources` formats. Disabled deb822 stanzas are omitted; inline comments and case-insensitive field names are handled.
- APT source discovery does not modify repositories or disable signature verification.

## Connections

- Direct Rust dependency: `SigmaOS-dpkg` for local package archive and control metadata.
- Fleet integration: SigmaOS registry and `tools-sigmaos.sh`.
- Dedicated GitHub Wiki is uninitialized; [GITHUB-WIKI.md](GITHUB-WIKI.md) is the repository-hosted reference page.

## Verification and limits

- `cargo test --offline`: 25 library tests and 1 integration test pass.
- `cargo clippy --offline --all-targets --all-features -- -D warnings`, `cargo fmt --all -- --check`, offline build, shell syntax, and component dependency check pass.
- The Debian stable CI job exercises installed-package listing and source discovery without installing or removing packages. No privileged package mutation is performed.

## Next work

1. Run isolated CI against a real Debian stable image for installed-package queries, simulations, and source discovery.
2. Validate all source file names and preserve supported deb822 fields before adding source write/edit operations.
3. Reconcile saved SigmaOS package tracking with authoritative installed state after interruptions.

### Debian-Track Readiness (Debian/Mint-style stability)

This component wraps host APT operations on the Debian track:

1. **Signed publish** — `.deb` packages built by `scripts/build-deb.sh` must be ingested into the `trixie-sigmaos` reprepro suite via `SigmaOS-pkgs-deb/scripts/publish-deb.sh`, signed with a maintainer-held GPG signing key (`SIGMAOS_DEB_SIGN_KEY` from CI secrets, never committed).
2. **Repo hosting** — the suite served over HTTPS and referenced via `SIGMAOS_DEB_REPO_URL` when building the Debian live image.
3. **Installed-system verification** — `apt install sigmaos-apt` on a clean trixie system; `piuparts` install/upgrade and `autopkgtest` smoke (`--help`, exit codes) green in CI.
4. **Parity upkeep** — verify `sigmaos-apt` read-only source discovery and installed-package listing against Debian stable point releases; bump `COMPONENT.toml` `next_milestone` when a gate flips.

### Maintenance & R&D (Debian-like stability)

- Track Debian `apt` stable releases and backport safe read-only discovery semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every `sigmaos-apt` subcommand vs. Debian `apt` reference behavior, with exit-code fidelity notes.
- Regression watch: run discovery tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: atomic package-state tracking with write-ahead staging for interruption-safe updates.

## Agent rules

Read `AGENTS.md`, `COMPONENT.toml`, and `GITHUB-WIKI.md` before changes. Keep mutations explicit and argument-based; fail closed on malformed inputs; test parser and command failures deterministically; never bypass APT signature checks by default. Update the changelog, component manifest, registry, and Wiki fallback together when API or dependency contracts change.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Alpha`
- **Next milestone:** Debian stable CI now exercises list/sources/policy (source discovery, installed-package listing, package availability); sustain across point releases, then promote to Stable.
- **Test evidence:** Offline Cargo suite passes 25 library tests and 1 integration test; Debian stable CI exercises package query and source discovery without installing or removing packages.
- Declared next milestone: Debian stable CI now exercises list/sources/policy (source discovery, installed-package listing, package availability); sustain across point releases, then promote to Stable.
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
