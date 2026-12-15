package it.cryopg.omwebview

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Typeface
import android.view.View

/** Experimental offline view. All calls must run on the UI thread. */
class OmView(context: Context) : View(context) {
    private data class TextCommand(val x: Float, val y: Float, val size: Float, val color: Int, val text: String)
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { typeface = Typeface.MONOSPACE }
    private var commands = emptyList<TextCommand>()
    private var source = ""
    private var mode = OmProfile.BALANCED
    private var failure = false
    fun loadLocalHtml(html: String, profile: OmProfile = OmProfile.BALANCED) {
        source = if (html.length <= 16384) html else ""
        mode = profile
        if (html.length > 16384) { commands = emptyList(); failure = true; invalidate(); return }
        rebuild()
    }
    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) { rebuild() }
    private fun rebuild() {
        if (width <= 0) return
        commands = emptyList()
        failure = false
        val scale = resources.displayMetrics.density
        val logicalWidth = (width / scale).toInt().coerceIn(64, 4096)
        try {
            val result = NativeBridge.render(source.toByteArray(Charsets.UTF_8), logicalWidth, mode.id)
                ?: throw IllegalArgumentException("Unsupported or oversized document")
            val lines = result.toString(Charsets.UTF_8).lineSequence().iterator()
            require(lines.hasNext() && lines.next() == "OMDL1\t${mode.id}")
            commands = lines.asSequence().filter { it.isNotEmpty() }.map {
                val parts = it.split('\t', limit = 6)
                require(parts.size == 6 && parts[0] == "T")
                TextCommand(parts[1].toFloat(), parts[2].toFloat(), parts[3].toFloat(), Color.parseColor("#" + parts[4]), parts[5])
            }.toList()
        } catch (_: IllegalArgumentException) { failure = true }
        catch (_: LinkageError) { failure = true }
        invalidate()
    }
    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        canvas.drawColor(Color.WHITE)
        canvas.save()
        val density = resources.displayMetrics.density
        canvas.scale(density, density)
        if (failure) {
            paint.color = Color.RED; paint.textSize = 14f
            canvas.drawText("OMWebView: document unavailable", 12f, 30f, paint)
        } else {
            for (cmd in commands) {
                paint.color = cmd.color; paint.textSize = cmd.size
                canvas.drawText(cmd.text, cmd.x, cmd.y, paint)
            }
        }
        canvas.restore()
    }
}
