#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
apk=android/app/build/outputs/apk/debug/app-debug.apk
tools="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
build="$ANDROID_HOME/build-tools/35.0.0"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
{
  sha256sum "$apk"
  "$build/apksigner" verify --verbose "$apk"
  "$build/zipalign" -c -P 16 -v 4 "$apk"
  for abi in arm64-v8a x86_64; do
    unzip -p "$apk" "lib/$abi/libomwebview_jni.so" > "$tmp/$abi.so"
    cmp "$tmp/$abi.so" "android/app/src/main/jniLibs/$abi/libomwebview_jni.so"
    header=$("$tools/llvm-readelf" -h "$tmp/$abi.so")
    echo "$header"
    case "$abi" in
      arm64-v8a) grep -q 'AArch64' <<< "$header";;
      x86_64) grep -q 'X86-64' <<< "$header";;
    esac
    "$tools/llvm-readelf" -lW "$tmp/$abi.so" | gawk '/^[[:space:]]*LOAD / {n++; if ($NF !~ /^0x[0-9a-f]+$/ || strtonum($NF)<16384) bad=1} END {exit !(n && !bad)}'
    "$tools/llvm-nm" -D --defined-only "$tmp/$abi.so" | grep 'Java_it_cryopg_omwebview_NativeBridge_render$'
    sha256sum "$tmp/$abi.so"
  done
  echo 'Both packaged ABIs verified; runtime/device smoke test NOT_RUN.'
} | tee android/build-evidence.txt
