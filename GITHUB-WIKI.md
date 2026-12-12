# SigmaOS APT — repository Wiki fallback

The dedicated GitHub Wiki is not initialized, so this page is maintained in the component repository.

## Current status

- Maturity: Alpha. The component provides a Rust APT wrapper, package metadata and `.deb` inspection, operation simulation parsing, and read-only source configuration inspection.
- Source inspection supports classic `.list` and deb822 `.sources` files. Disabled deb822 stanzas are omitted; classic inline comments are removed; invalid source-type prefixes and invalid `Enabled` values fail validation.
- CI covers 25 library tests and one integration test, plus a Debian stable image job that lists installed packages and discovers configured sources without installing or removing packages. It does not perform privileged package mutations.

## Architecture and connections

The component uses SigmaOS-dpkg to inspect local package archives and delegates package operations to the host APT tools. `sources::load_dir` reads configuration files without changing repository configuration or bypassing package signature checks.

- Direct library dependency: [SigmaOS-dpkg](https://github.com/AaryanSinghChauhan09/SigmaOS-dpkg).
- Fleet registry and integration scripts: [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS).
- Contract and maturity evidence: [`COMPONENT.toml`](COMPONENT.toml).

## Rules for future agents

1. Read `AGENTS.md`, `COMPONENT.toml`, and this page before changing APT behavior.
2. Keep package mutation behind explicit commands, use argument vectors, and never disable authentication or signature verification by default.
3. Treat source configuration inspection as read-only. Parse both classic and deb822 formats, preserve active/disabled semantics, and reject malformed security-sensitive fields.
4. Use deterministic Arrange–Act–Assert tests for parser edge cases, command errors, package metadata, and unsafe input. Do not invoke privileged package changes in the unit suite.
5. Record the actual host and suite used for integration testing; do not claim Debian stable support from parser tests alone.
6. Keep SigmaOS-dpkg interfaces and this component's declared dependency synchronized with Cargo path dependencies and the fleet registry.
7. Maintain GPL-3.0-or-later, `#![forbid(unsafe_code)]`, secure defaults, stable APIs, and one remote `main` branch.

## Next gaps

1. Keep the Debian stable container job current and add read-only simulation checks for package operations.
2. Add source filename validation and preserve all supported deb822 fields before exposing write/edit operations.
3. Reconcile package-manager state tracking with the authoritative installed state so interrupted operations cannot leave stale local records.
