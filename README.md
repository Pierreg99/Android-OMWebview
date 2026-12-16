<p align="center"><img src="assets/icons/omwebview.svg" width="112" alt="OMWebView logo"></p>
<h1 align="center">OMWebView ULTRA</h1>
<p align="center">Independent Android web engine · Rust + Kotlin · Offline-first MVP</p>
<p align="center">
<a href="docs/ARCHITECTURE.md"><img src="assets/icons/engine.svg" width="24" alt=""> Architecture</a> ·
<a href="docs/ROADMAP.md">100-phase roadmap</a> ·
<a href="docs/EVIDENCE.md">Evidence</a> ·
<a href="masterclass/DE.md">DE Masterclass</a> ·
<a href="masterclass/EN.md">EN Masterclass</a>
</p>

> Experimental source, not a production browser or Android System WebView replacement. Wave 01 host build verified; Wave 02 Android and new regression acceptance pending.

## Start / Schnellstart
Host Rust 1.75+:
```sh
cargo test --locked --all-targets
cargo run --locked --bin omrender < examples/hello.html
```
Android: see [build instructions](docs/ANDROID.md). The demo uses a custom Android View, JNI and an independent Rust parser/layout core. It does not import android.webkit.WebView or Chromium. Android Canvas hardware acceleration is requested; actual GPU execution has not been measured.

## Scope / Umfang
Strict UTF-8 HTML subset, tree DOM/query, bounded entities, inline color/font-size and host tag/class/id stylesheet rules, approximate text layout, versioned display protocol, native bridge, six bounded profile IDs. No network, script execution, browser standards compliance, process isolation, or production security claim. No release authorization.

## Integrations
[ABI contract](integrations/ABI-v1.md) · [Threat model](docs/SECURITY.md) · [Agent roles](agents/ROLES.md).

## Status
Wave 01: 14/14 host tests, release build and CLI verified ([CI](https://github.com/Pierreg99/Android-OMWebview/actions/runs/49444904671)). Wave 02: 30 tests authored, Android CI added; new results pending. No license selected pending owner decision.
