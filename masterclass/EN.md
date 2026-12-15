# OMWebView Masterclass EN
1. Install Rust; run cargo test --locked --all-targets.
2. Render examples/hello.html with omrender. Inspect OMDL1 and text commands.
3. Try p/h1 with color:#RRGGBB and font-size:20px. Unknown tags and scripts must be rejected.
4. Build using docs/ANDROID.md; record device logs and APK hash.
5. Check ABI contract before extensions. Do not load real websites.
Exercise: add a negative test, reproduce the result and record evidence. CSS, JS, GPU and sandbox chapters require implementation first.
