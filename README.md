# SigmaOS-apt

APT package manager wrapper for SigmaOS (Debian/Ubuntu systems).

## Features

- Delegates to the system's `apt-get` while tracking installations in SigmaOS state
- Install, remove, search, update, info, list, check, files, clean, upgrade, autoremove
- Package tracking with installation timestamps
- JSON persistence at `$XDG_STATE_HOME/sigmaos/apt.json`

## CLI

```
sigmaos-apt install <package>...   Install packages
sigmaos-apt remove <package>...    Remove packages
sigmaos-apt search <query>         Search for packages
sigmaos-apt update                 Update package lists
sigmaos-apt info <package>         Show package info
sigmaos-apt list [query]           List installed packages
sigmaos-apt check [package]        Check system consistency
sigmaos-apt files <package>        List package files
sigmaos-apt clean                  Clean package cache
sigmaos-apt upgrade                Upgrade system
sigmaos-apt autoremove             Remove unused dependencies
```

## See Also

- [SigmaOS-dnf](https://github.com/AaryanSinghChauhan09/SigmaOS-dnf)
- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman)
- [SigmaOS-xbps](https://github.com/AaryanSinghChauhan09/SigmaOS-xbps)
