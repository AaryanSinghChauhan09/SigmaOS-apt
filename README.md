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

## See Also

- [SigmaOS-dnf](https://github.com/AaryanSinghChauhan09/SigmaOS-dnf)
- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman)
- [SigmaOS-xbps](https://github.com/AaryanSinghChauhan09/SigmaOS-xbps)
