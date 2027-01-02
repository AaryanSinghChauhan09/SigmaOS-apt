# SigmaOS-apt — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** Package Management & Distro Parity · **Maturity:** `Beta`

## 1. Current State & Contract

- **Description:** Package-management API for APT operations, package metadata, local package inspection, and classic plus deb822 source configuration parsing.
- **Language / Scope:** `Rust` (3 source files, 1362 non-empty LOC, 1 test files)
- **Provides:** `package_manager`
- **Depends On:** `SigmaOS-dpkg`
- **Test Evidence:** cargo test: 27 lib + 2 integration AAA tests incl. apt-cache policy parsing with origin-line filtering; clippy/fmt clean; Debian stable CI exercises query/source discovery

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-apt` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** Arch pacman/libalpm + AUR, Debian trixie dpkg/apt/deb822/sbuild/lintian/piuparts/autopkgtest, LMDE/Mint apt-mint, NixOS declarative manifests, Fedora dnf, openSUSE zypper, FreeBSD pkg.
- **Debian / Stable Baseline:** Debian `trixie` `dpkg`, `apt` 3.0 EDSP, `deb822` `.sources` with `signed-by=`, `sbuild`, `piuparts`, `autopkgtest`, and `SOURCE_DATE_EPOCH`
- **Cross-Distro Inspiration:** Arch `pacman`/`libalpm`, Mint `mintupdate`/`apt-mint`, Fedora `dnf5`/`rpm-ostree`, Gentoo `portage`/`USE` flags, and CachyOS `x86-64-v3` repo tuning
- **Domain Engineering Rule:** Never use `apt-key` or floating `stable`; reject path traversal (`..`), enforce checksum/signature verification, and use atomic state updates.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- Sustain Debian stable CI across point releases; promote to Stable.

### Phase 2 — Open-Source OS Parity & Hardening
- Verify lockfile/manifest/`deb822` parsing, checksum validation, and failure-path tests.
- Maintain CLI flag parity (`--dry-run`, `--arch`, `--json`, `-h/--help`).
- Keep `COMPONENT.toml` `[contract]` `provides`/`depends_on` synced with `SigmaOS/COMPONENTS.toml`.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)
