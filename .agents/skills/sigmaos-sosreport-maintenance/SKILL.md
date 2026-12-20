---
name: sigmaos-sosreport-maintenance
description: "Maintain SigmaOS-sosreport (system): sosreport-compatible system diagnostics collector — plugin architecture, compressed tarball output, log redaction"
---

# SigmaOS-sosreport Maintenance & Parity Skill

Use this skill whenever modifying `SigmaOS-sosreport` code, manifests, tests, or documentation.

## 1. Current Component Status (Observed)

- **Component:** `SigmaOS-sosreport` · **Version:** `0.1.0` · **Category:** `system` · **Maturity:** `Implemented`
- **Primary Language:** `Rust` · **Source Files:** 2 (~714 non-empty LOC) · **Dedicated Test Files:** 0 (`tests/` absent — unit tests live in `src/`)
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes
- **Provides:** `sosreport`, `sigmaos-sosreport`
- **Depends On:** None declared
- **Test Evidence:** `cargo test` per COMPONENT.toml
- **Next Milestone:** log redaction + remote upload support

## 2. Source of Truth

- `COMPONENT.toml`: component contract (`provides`, `depends_on`), version, and maturity.
- `AGENTS.md` & `wiki/`: current working status, connections, and dated roadmap.
- `tools-sigmaos.sh`: fleet interconnect hook.
- Key source files: `src/lib.rs` (plugins, collection, tarball output), `src/main.rs` (CLI)

## 3. Domain Rules & Open-Source OS Parity (System Diagnostics, sosreport conventions)

- **Competitor Parity Benchmarks (Internal Reference Only):** sosreport/sos (Red Hat), Debian `bug` report tooling, FreeBSD `savecore`/`gather` conventions.
- **SigmaOS Core Mandates:**
  - **No Demo & No Stub:** ship real, tested code; never leave `todo!()` or dummy outputs.
  - **SigmaOS Identity Only:** never leak upstream/external project names into shipped code, comments, or UI. Maintain `GPL-3.0-or-later`.
  - **SOLID, GRASP & Systems Discipline:** Single Responsibility, Interface Segregation, Separation of Mechanism & Policy, Fail-Fast, Secure Defaults, DRY/KISS/YAGNI.
  - **Git & Security Hygiene:** single `main` branch (feature branches only for isolated tests, merged after passing), zero hardcoded secrets, no stale tags/releases.
- **Domain-Specific Rules:**
  - **Plugin architecture is the contract:** new data sources are new `SosPlugin` impls (`name()`, `collect()`, `priority()`) — never bolt collection logic into `main.rs` or bypass the plugin registry.
  - **Privacy first:** collected output must not leak secrets — extend log redaction before adding new collectors that read `/etc`, logs, or env. Never collect credential files.
  - **Fail-fast, skip-optional:** unreadable critical files are reported; optional missing files are skipped with a warning — preserve this asymmetry.
  - **Atomic output:** stage → tar+gzip → final path; staging must be cleaned on every failure path.
  - **Deterministic merge:** parallel plugin collection must merge results in a stable order regardless of completion order.
  - **CLI contract:** `--batch`, `--list-plugins`, `--only <plugin>`, `--output <path>`, `--quiet`, `--version` — keep flags truthful with `AGENTS.md`.
  - Keep library logic (`src/lib.rs`) decoupled from CLI parsing (`src/main.rs`); test AAA + FIRST including failure paths.

## 4. Known Gaps & Competitor Parity Checklist

- [ ] Add `tests/` CLI integration tests covering `--help`, `--list-plugins`, invalid flags, and `--only` edge cases.
- [ ] Implement log redaction (next milestone) before any remote-upload feature.
- [ ] Keep `README.md`, `STATUS.md`, `AGENTS.md`, and `wiki/` aligned with implemented flags only.

## 5. Mandatory Verification Gate

Run these checks before committing or marking any change done (never report a check as passing unless run on the final tree):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

When `[contract]` (`provides` or `depends_on`) changes, also run `make verify` in `SigmaOS`.
