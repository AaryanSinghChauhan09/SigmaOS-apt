# SigmaOS apt Wrapper

> Part of [SigmaOS](https://github.com/AaryanSinghChauhan09) — a modular, rolling-release operating system.

## Overview

SigmaOS-compatible wrapper for the Debian/Ubuntu apt-get package manager. Delegates to the system's apt-get while tracking installations in the SigmaOS solver database.

## Usage

```bash
# Install a package
sigmaos-apt install <package>

# Remove a package
sigmaos-apt remove <package>

# Search for a package
sigmaos-apt search <query>

# Update system
sigmaos-apt update
```

## Component Metadata

- `kind`: package_manager
- `format`: source
- `tier`: 1
- `stability`: active

## See Also

- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — Main ISO build and installer
- [SigmaOS-system-profile](https://github.com/AaryanSinghChauhan09/SigmaOS-system-profile) — Declarative system configuration
- [SigmaOS-pkg-solver](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-solver) — Package solver
