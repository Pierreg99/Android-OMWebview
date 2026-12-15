#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
: "${ANDROID_NDK_HOME:?Set ANDROID_NDK_HOME to an installed NDK}"
host="${NDK_HOST_TAG:-linux-x86_64}"
toolchain="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/$host/bin"
for spec in "aarch64-linux-android:arm64-v8a:aarch64-linux-android26-clang:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER" "x86_64-linux-android:x86_64:x86_64-linux-android26-clang:CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER"; do
  IFS=: read -r target abi compiler linker_var <<< "$spec"
  cc="$toolchain/$compiler"
  test -x "$cc"
  env "$linker_var=$cc" cargo build --locked --release --lib --target "$target"
  dest="android/app/src/main/jniLibs/$abi"
  mkdir -p "$dest"
  "$cc" -std=c11 -Wall -Wextra -Werror -fPIC -shared \
    -Wl,--no-undefined -Wl,-z,max-page-size=16384 \
    android/native/bridge.c "target/$target/release/libomwebview.a" \
    -ldl -llog -lm -o "$dest/libomwebview_jni.so"
done
