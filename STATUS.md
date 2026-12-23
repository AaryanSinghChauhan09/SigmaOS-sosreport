# SigmaOS-sosreport — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-20 · **License:** `GPL-3.0-or-later` · **Maturity:** `Implemented`

## 1. Current Working Status

- **Description:** System diagnostics and reporting tool for SigmaOS — collects system information, logs, and configuration for troubleshooting
- **Category / Domain:** `system` (OS services & device integration)
- **Primary Language:** `Rust` · **Source Files:** 2 (~714 non-empty LOC) · **Dedicated Test Files:** 0
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** sosreport, sigmaos-sosreport
- **Depends On:** None declared

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-sosreport-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** see domain rules in the repository skill (distro daemon/service conventions).
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

## 4. Debian-Edition Readiness

- [ ] Collected tarballs attach cleanly to the Debian-edition support/`sigmaos-doctor` flow.
- [ ] No hardcoded host paths; runs inside live-build chroot and `sbuild` schroot.
- [ ] Debian-edition `.deb` packaging verified lintian-clean via `scripts/build-deb.sh`.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** log redaction + remote upload support
- **Test evidence:** cargo test
- Declared next milestone: log redaction + remote upload support
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
