#!/bin/bash
# Internal recovery snapshot only. No redistribution.
set -euo pipefail
cd "$(dirname "$0")/../.."
sha256sum --quiet -c benchmarks/phase_2/acquired.sha256
mkdir -p data/archives
a=data/archives/SolventIQ-phase2-$(sha256sum benchmarks/phase_2/acquired.sha256|cut -c1-12).tar
if [[ ! -f $a ]];then
 umask 077
 tar --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner --mode=600 --format=gnu -cf "$a.part" -T <(cut -c67- benchmarks/phase_2/acquired.sha256)
 mv -n "$a.part" "$a"
fi
tar -tf "$a" |cmp - <(cut -c67- benchmarks/phase_2/acquired.sha256)
if [[ -f benchmarks/phase_2/archive.sha256 ]];then sha256sum -c benchmarks/phase_2/archive.sha256;else sha256sum "$a" >benchmarks/phase_2/archive.sha256;fi
