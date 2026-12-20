#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
.venv/bin/python research/audit/reference.py
.venv/bin/python research/audit/reference_external.py
