# SigmaOS-sosreport

System diagnostics and reporting tool for SigmaOS — collects system information, logs, and configuration for troubleshooting.

## Overview

`SigmaOS-sosreport` is a SigmaOS component repository. It provides an
`sosreport`-compatible system diagnostics collector: gathers OS version,
kernel info, hardware inventory, loaded modules, network configuration,
systemd units, service status, recent logs, and package list into a
compressed tarball for offline analysis.

It follows the fleet-wide engineering principles: single responsibility,
fail-fast errors, secure defaults, AAA-tested code, and SigmaOS identity only.

## Build

```sh
cargo build --release
```

## Usage

```sh
# Collect all diagnostics into a tarball
sosreport --batch --output /tmp/sigmaos-sosreport.tar.gz

# List available plugins
sosreport --list-plugins

# Collect only specific plugins
sosreport --only os-info --only kernel --batch
```

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
- [SigmaOS-doctor](https://github.com/AaryanSinghChauhan09/SigmaOS-doctor) — system health check tool
