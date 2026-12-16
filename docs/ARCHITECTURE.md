# ADR-001: independent bounded renderer
Decision: Rust core and Kotlin custom View through a C ABI/JNI adapter. No embedded browser engine. Android Canvas is a platform drawing backend, not an HTML renderer. Direct Vulkan/GLES and isolated processes remain future work.

Alternatives: system WebView (high compatibility, fails independence); GeckoView (high compatibility, fails from-scratch goal); own core (meets independence, large standards/security cost). Priorities: independence and safety first, then testability, compatibility and measured performance. No empirical performance ranking yet.

Pipeline: source -> strict parser -> tree DOM -> inline style -> approximate text layout -> OMDL1 -> JNI -> Android Canvas. No active content, external resources, DOM mutation or scrolling in MVP. Text nodes render as separate lines; inline HTML semantics and full CSS are not implemented. Wave 02 introduces UTF-8 scalar wrapping (not grapheme segmentation, bidi, font shaping or accurate glyph measurement), quote-aware scanning, bounded named/numeric entities, DOM query, simple tag/class/id stylesheet rules with specificity/source order and inline precedence. External CSS is host API only; no style tag or remote resource. Profile IDs currently alter node caps, not GPU or battery tuning.

Future: incremental invalidation, proper shaping, off-main-thread layout, compositor, JS interpreter, origin model, multiprocess isolation. Benchmark same content and feature coverage against System WebView: cold start, PSS, CPU time, frame p95, energy; record device, OS, sample count, median and variability. Targets are hypotheses, never claimed gains.

Android CI adds cross-linking, debug APK assembly and package/ELF/signature checks; this does not demonstrate on-device rendering.
