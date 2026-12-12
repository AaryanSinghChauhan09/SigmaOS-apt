# Changelog

## Unreleased

### Fixed
- Honor deb822 `Enabled: no` so disabled sources are excluded from active-source results.
- Parse deb822 field names without case sensitivity and reject invalid `Enabled` values.
- Strip inline comments from classic APT source entries and reject package-source type prefix collisions.

### Improved
- Declare the direct SigmaOS-dpkg crate dependency in the component contract.
- Initialize the fleet root before resolving sibling component dependencies.
- Clarify APT source inspection behavior and current integration evidence.

## [0.1.0] - 2026-12-02

### Added
- Initial SigmaOS APT component.
