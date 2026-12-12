#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
rustup target add aarch64-linux-android x86_64-linux-android
cargo ndk -P 26 -t arm64-v8a -t x86_64 -o android/app/src/main/jniLibs build --locked --release --lib -p xlsxrefine-core --features ffi
cargo run --locked --release -p xlsxrefine-core --features bindgen --bin uniffi-bindgen -- generate --library android/app/src/main/jniLibs/arm64-v8a/libxlsxrefine_core.so --language kotlin --out-dir android/app/src/main/java
