#!/bin/bash
# Optional comparison environment. Never used by the Rust executable.
set -euo pipefail
cd "$(dirname "$0")/../.."
sha256sum --quiet -c benchmarks/phase_2/acquired.sha256
py=tmp/phase2/competitor/bin/python
if [[ ! -x $py ]];then uv venv --python .venv/bin/python tmp/phase2/competitor;fi
uv pip install -p "$py" --index-url https://download.pytorch.org/whl/cpu --extra-index-url https://pypi.org/simple --index-strategy unsafe-best-match -r research/phase_2/comparator.lock
"$py" research/phase_2/comparator.py
.venv/bin/python research/phase_2/paired.py
sha256sum --quiet -c benchmarks/phase_2/external.sha256
