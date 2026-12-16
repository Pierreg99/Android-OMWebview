package it.cryopg.omwebview

internal object NativeBridge {
    init { System.loadLibrary("omwebview_jni") }
    external fun render(source: ByteArray, width: Int, profile: Int): ByteArray?
}

enum class OmProfile(val id: Int) { NANO(0), ECO(1), BALANCED(2), ULTRA(3), SECURE(4), DEVELOPER(5) }
