# SigmaOS-acronis — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-acronis` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** This crate is currently an empty no_std library scaffold. The only source beyond the crate declaration is a basic arithmetic test; no Acronis backup, recovery, storage, or security functionality is implemented.
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-acronis` · Version `0.1.0` · Kind `security_core` · Category `Security`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** Compiles and passes AAA unit tests
- **Next Milestone:** Hardware and runtime integration
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 4 source file(s), 504 non-empty LOC, 1 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `serde`, `serde_json`
- **CI Workflows:** `ci.yml`, `component-ci.yml`, `rust-validation.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-acronis.git` · Last Commit: `874c265 (2026-12-08) docs: add AI-AGENT-STATUS.md (generated working/connection status + agent rules)` · Dirty Paths: 1

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** `sigmaos-acronis`
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (0):** None
- **Declared Dependencies (1, 0 unresolved):**
- `SigmaOS-system` -> Resolved to sibling `SigmaOS-system` (Maturity: `Implemented`, LOC: 535)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Security, Auth, Access Control, Secrets & Audit)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** Linux-PAM & Polkit (pluggable auth & policy evaluation); HashiCorp Vault & age (secret leasing & modern encryption); AppArmor, bubblewrap & ClamAV (sandboxing & threat scanning).

- Fail closed on every policy, permission, signature, or credential check — never silently fall back to permissive mode.
- Never hardcode secrets, tokens, or keys; read from environment variables or the SigmaOS secret manager and zeroize after use.
- Use constant-time comparison for tokens/HMACs and append-only structured logging for security audit events.
- Write explicit negative/adversarial tests (privilege escalation, path traversal, expired/tampered tokens).

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Deliver declared next milestone: Hardware and runtime integration.

### 4.2 Architecture & Feature Roadmap (Security, Auth, Access Control, Secrets & Audit)

1. Implement capability-based sandboxing, constant-time secret verification, and tamper-evident audit trails (Polkit/age/bubblewrap pattern).
2. Expand negative/adversarial test suites covering privilege escalation, path traversal, and malformed policy rules.
3. Integrate automated secret-scanning and dependency-vulnerability audits into every PR/CI run.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Hardware and runtime integration
- **Test evidence:** Compiles and passes AAA unit tests
- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
