package it.cryopg.omwebview

import android.app.Activity
import android.os.Bundle

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val view = OmView(this)
        setContentView(view)
        view.loadLocalHtml("""
            <h1 style="color:#087e9a">OMWebView ULTRA</h1>
            <p>Independent Rust rendering core.</p>
            <p style="font-size:20px;color:#2459ac">No Chromium. No System WebView.</p>
            <p>Wave 01 - offline experimental preview.</p>
        """.trimIndent())
    }
}
