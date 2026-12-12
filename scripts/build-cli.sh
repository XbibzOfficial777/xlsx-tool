#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
host=$(rustc -vV | sed -n 's/^host: //p')
target=${1:-$host}
if [[ $target == universal ]]; then
  for arch in x86_64 aarch64; do "$0" "$arch-apple-darwin"; done
  out=${CARGO_TARGET_DIR:-target}
  mkdir -p "$out/universal"
  lipo -create "$out/x86_64-apple-darwin/release/xlsxrefine" "$out/aarch64-apple-darwin/release/xlsxrefine" -output "$out/universal/xlsxrefine"
elif [[ $target == "$host" && $# == 0 ]]; then
  cargo build --locked --release -p xlsxrefine-cli
else
  rustup target add "$target"
  if [[ $target != "$host" && $target == *-unknown-linux-gnu ]]; then
    prefix=${target/-unknown/}
    suffix=${target//-/_}
    cc_key=CC_$suffix
    linker_key=CARGO_TARGET_$(printf '%s' "$suffix" | tr '[:lower:]' '[:upper:]')_LINKER
    export "$cc_key=${!cc_key:-$prefix-gcc}"
    export "$linker_key=${!linker_key:-${!cc_key}}"
  fi
  cargo build --locked --release -p xlsxrefine-cli --target "$target"
fi
