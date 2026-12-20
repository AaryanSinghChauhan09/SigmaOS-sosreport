#!/usr/bin/env bash
# SigmaOS interconnect hook for SigmaOS-sosreport.
set -euo pipefail
cmd="${1:-status}"
case "$cmd" in
  status) echo "sosreport: $(command -v sosreport 2>/dev/null || echo 'sigmaos build pending')" ;;
  info) echo "SigmaOS-sosreport — system diagnostics collector" ;;
  *) echo "usage: tools-sigmaos.sh {status|info}" >&2; exit 2 ;;
esac
