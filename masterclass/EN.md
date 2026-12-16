# OMWebView Masterclass EN
1. Install Rust; run cargo test --locked --all-targets.
2. Render examples/hello.html with omrender. Inspect OMDL1 and text commands.
3. Try p/h1 with color:#RRGGBB and font-size:20px. Unknown tags and scripts must be rejected.
4. Build using docs/ANDROID.md; record device logs and APK hash.
5. Check ABI contract before extensions. Do not load real websites.
Exercise: add a negative test, reproduce the result and record evidence. CSS, JS, GPU and sandbox chapters require implementation first.

## Wave 02: Unicode and selectors
Use `render_with_css(html, css, width, Profile::Balanced)` on the Rust host. Example: `<p id='x' class='note'>Grüße &amp; 世界</p>` and `.note{color:#123456} #x{font-size:20px}`. ID beats class and tag; inline beats all rules. Use `query` with `Selector::parse(".note")`. Single selectors only; no full CSS layout or Unicode shaping. Inspect APK and ABI evidence separately.
