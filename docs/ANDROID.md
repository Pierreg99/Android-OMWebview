# Android build and device validation
Toolchain proposal: JDK 17, Gradle 8.9, AGP 8.7.3, Kotlin 2.0.21, Android SDK 35, NDK with API 26 clang and Rust targets. Gradle wrapper not yet included; use a locally installed, verified Gradle distribution. No network fetches at runtime; initial build may require dependency downloads.
```sh
rustup target add aarch64-linux-android x86_64-linux-android
export ANDROID_NDK_HOME=/path/to/installed/ndk
bash scripts/build-android-native.sh
cd android
gradle :app:assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n it.cryopg.omwebview/.MainActivity
```
Inspect visible headings/color, logcat and ABI; verify software and hardware acceleration separately, 16 KiB page alignment, lifecycle and rejected input. Test ARM64 physical device and x86_64 emulator. No release signing key configured. No device or APK evidence yet.

## Wave 02 CI
NDK 27.2.12479018, SDK/build tools 35, Gradle 8.9 with publisher SHA-256 verification, JDK 17. Single standard Linux Android job (22-minute timeout) after Rust regression. Verify packaged ELF machine types, LOAD alignment, JNI export, debug signature, zip alignment, exact library bytes and SHA-256; upload APK plus logs for seven days. No emulator run, release signing or runtime acceptance. Gradle dependencies not yet fully locked.
