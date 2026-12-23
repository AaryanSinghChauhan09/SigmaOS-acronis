# SigmaOS-acronis

This crate is currently an empty no_std library scaffold. The only source beyond the crate declaration is a basic arithmetic test; no Acronis backup, recovery, storage, or security functionality is implemented.

## Overview

`SigmaOS-acronis` — backup image model. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-acronis` provides backup-image tooling used by Debian-track system backup flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-acronis`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] backup-image output is compatible with Debian `timeshift`/`restic` restore flows on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian `timeshift`/`restic` stable releases and backport safe backup semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every acronis command vs. Debian backup reference behavior, with exit-code fidelity notes.
- Regression watch: run acronis tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible backup-image output for deterministic system-recovery fixtures.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
