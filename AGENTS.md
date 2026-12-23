# AGENTS.md — SigmaOS-sosreport

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; feature branches only for work needing tests.
- Tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.

## Component notes

- `sosreport`-compatible system diagnostics collector: gathers OS version,
  kernel info, hardware inventory, loaded modules, network configuration,
  systemd units, service status, recent logs, and package list into a
  compressed tarball for offline analysis.
- Plugin architecture: each plugin implements the `SosPlugin` trait
  (`name()`, `collect()`, `priority()`), enabling composition over
  inheritance and easy addition of new data sources.
- Built-in plugins: `os-info`, `kernel`, `hardware`, `network`, `services`,
  `logs`, `packages`, `config-files`.
- Fail-fast: missing required directories or unreadable critical files are
  reported; optional missing files are skipped with a warning.
- Atomic output: writes to a staging directory, then tar+gzip to the final
  path; staging is cleaned up on failure.
- Safe concurrency: plugin collection runs in parallel via Rayon-style thread
  pool (or std threads), results merged deterministically.
- Logging: every operation logged to `/var/log/sigmaos/sosreport.log`.
- CLI: `sosreport --batch`, `sosreport --list-plugins`, `sosreport --only <plugin>`,
  `sosreport --output <path>`, `sosreport --quiet`, `sosreport --version`.

## Repository Skill

- Read `.agents/skills/sigmaos-sosreport-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
