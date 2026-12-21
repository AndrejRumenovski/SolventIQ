#!/bin/bash
set -euo pipefail
umask 077
export CARGO_NET_OFFLINE=true
trial=$(mktemp -d)
bash scripts/phase_4ef/package.sh "$trial"
cmp "$trial/package.sha256" target/phase_4ef/package.sha256
echo "Second assembly matches first"
p="$trial/SolventIQ-Workbench"
lib="$trial/user"
mkdir "$lib"
"$p/solventiq-workbench" demo "$lib"
(cd "$lib"; sha256sum * >../project.sha256)
# Uninstall only our temporary extracted copy. The original and projects stay.
test -f "$p/SHA256SUMS"
find "$p" -depth -delete
test ! -e "$p"
(cd "$lib"; sha256sum --quiet -c ../project.sha256)
echo 'Removed temporary application. Project checksums intact.'
