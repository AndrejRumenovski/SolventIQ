#!/usr/bin/env bash
set -eu
mkdir -p data/raw/libraries
for lib in polars rayon serde arrow parquet nalgebra faer ndarray burn candle-core linfa smartcore argmin chemfiles petgraph axum tokio criterion pyo3 feos feos-core feos-dft feos-derive num-dual quantity csv quick-xml sha2 calamine zip; do
 path=data/raw/libraries/$lib.json
 if [[ ! -s $path ]];then
   if curl -A 'SolventIQ/0.1 (local scientific dependency evaluation)' -sSfL --retry 2 "https://crates.io/api/v1/crates/$lib" -o "$path.part";then mv "$path.part" "$path";fi
   sleep 1
 fi
done
jq -rs '["crate","stable","released","license","repository","description","docs","source"],(.[] | .crate as $c | .versions[] | select(.num == $c.max_stable_version) | [$c.name,.num,.created_at,.license,$c.repository,($c.description|gsub("\n";" ")),("https://docs.rs/"+$c.name+"/"+.num),("https://crates.io/api/v1/crates/"+$c.name)])|@csv' data/raw/libraries/*.json > research/libraries/releases.csv
