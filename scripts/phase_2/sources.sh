#!/usr/bin/env bash
# Public pinned source archives for isolated comparisons. No upstream checkout is changed.
set -eu
cd "$(dirname "$0")/../.."
mkdir -p tmp/phase2/source data/raw/phase_2
while read -r repo rev;do
 name=${repo#*/}; f=data/raw/phase_2/$name-$rev.tar.gz
 if [[ ! -f $f ]];then curl -fsSL -C - --retry 2 https://codeload.github.com/$repo/tar.gz/$rev -o "$f.part"; tar -tzf "$f.part" >/dev/null;mv -n "$f.part" "$f";fi
 dest=tmp/phase2/source/$name
 if [[ $name == fastsolv ]];then mkdir -p "$dest";tar -xzf "$f" --strip-components=1 -C "$dest";continue;fi
 mkdir -p "$dest"; tar -xzf "$f" --exclude='*/data/*' --strip-components=1 -C "$dest"
done <<'PINS'
AndrejRumenovski/bitmako 931409ba4336973bca121127910a166f2ba250af
AndrejRumenovski/StericX e957aaa5986f184a932adf99d7834ceb5277bce8
feos-org/feos da605c6fdb0af5239d4405f4784b7e8c0cbbf92e
JacksonBurns/fastsolv 821cdda8ba5398ecb7a75104baac33195de1b413
PINS
