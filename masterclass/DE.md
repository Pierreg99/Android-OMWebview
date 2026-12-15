# OMWebView Masterclass DE
1. Rust installieren; cargo test --locked --all-targets ausführen.
2. examples/hello.html über omrender rendern. OMDL1 und die Textbefehle lesen.
3. Eigene p/h1-Elemente mit color:#RRGGBB und font-size:20px testen. Unbekannte Tags und Skripte müssen abgelehnt werden.
4. Android-NDK-Build laut docs/ANDROID.md; Gerätelog und APK-Hash dokumentieren.
5. ABI-Vertrag vor Erweiterungen prüfen. Keine echten Webseiten laden.
Übung: zusätzlichen Negativtest schreiben, Ergebnis reproduzieren und in docs/EVIDENCE.md dokumentieren. Weitere Kapitel (CSS, JS, GPU, Sandbox) folgen erst mit Implementierung.
