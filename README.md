# SigmaOS-apt

APT package manager wrapper for SigmaOS.

## Features

- Delegates to the system's `apt-get` while tracking installations in SigmaOS state
- Install, remove, search, update, info, list, check, files, clean, upgrade, autoremove
- Package tracking with installation timestamps
- JSON persistence at `$XDG_STATE_HOME/sigmaos/apt.json`

## CLI

```
sigmaos-apt install <package>...        Install packages
sigmaos-apt install-local <file.deb>... Install local .deb packages
sigmaos-apt inspect <file.deb>          Show .deb control metadata
sigmaos-apt remove <package>...         Remove packages
sigmaos-apt search <query>              Search for packages
sigmaos-apt update                      Update package lists
sigmaos-apt info <package>              Show package info
sigmaos-apt list [query]                List installed packages
sigmaos-apt check [package]             Check system consistency
sigmaos-apt files <package>             List package files
sigmaos-apt clean                       Clean package cache
sigmaos-apt upgrade                     Upgrade system
sigmaos-apt autoremove                  Remove unused dependencies
```

## Repository configuration sources

The `sources` command reads `sources.list` and `sources.list.d` entries in both classic `.list` and deb822 `.sources` formats. It honors inline comments in classic entries, case-insensitive deb822 field names, and `Enabled: no`; disabled source stanzas are not reported as active. This command inspects configuration and does not modify APT sources.

```sh
sigmaos-apt sources [apt-config-directory]
```

The source reader preserves source-specific options where represented by the public API. It does not add repositories or bypass APT signature verification.

## What's next

- Declared next milestone: Verify Debian stable CI for source discovery, installed-package listing, and package availability handling.
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-dnf](https://github.com/AaryanSinghChauhan09/SigmaOS-dnf) — Universal DNF wrapper for SigmaOS. Delegates to the system's dnf/yum while tracking installs in the SigmaOS solver DB. Supports install, remove, and search actions. Reads /etc/os-release to select the correct Fedora / RHEL / CentOS mirrors.
- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman) — Universal Pacman wrapper for SigmaOS. Delegates to the system's pacman while tracking installs in the SigmaOS solver DB. Supports install, remove, and search actions. Generates /etc/pacman.d/sigmaos.conf with core/extra mirrors if needed.
- [SigmaOS-xbps](https://github.com/AaryanSinghChauhan09/SigmaOS-xbps) — Void Linux xbps wrapper for SigmaOS. Delegates to the system's xbps‑install / xbps‑remove while tracking installs in the SigmaOS solver DB. Supports install, remove, and search actions.

## Depends on

- [SigmaOS-dpkg](https://github.com/AaryanSinghChauhan09/SigmaOS-dpkg) — `dpkg`-compatible Debian package manager core for SigmaOS — `.deb` ar
