# SigmaOS-apt

Universal APT wrapper for SigmaOS. Reads system.toml [package_manager] and delegates to the system's apt-get while recording the installation in the SigmaOS solver DB. Supports apt-get install, remove, and search actions.

## Overview

`SigmaOS-apt` is a SigmaOS component repository. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
