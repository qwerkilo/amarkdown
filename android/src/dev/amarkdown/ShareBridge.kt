package dev.amarkdown

import android.app.Activity
import android.content.Intent

/**
 * Thin system-share bridge called from Rust over JNI (`dev/amarkdown/ShareBridge` static methods).
 *
 * Opens the Android chooser with `ACTION_SEND` / `text/plain` and the subject/text extras. No
 * permissions, files or network access are involved; failures return wire error codes.
 */
object ShareBridge {
    @Volatile
    private var activityRef: Activity? = null

    fun bind(activity: Activity) {
        activityRef = activity
    }

    fun unbind(activity: Activity) {
        if (activityRef === activity) {
            activityRef = null
        }
    }

    /** Launches the system chooser; returns "ok", "unavailable" or "failed". */
    @JvmStatic
    fun shareText(subject: String, text: String): String {
        val activity = activityRef ?: return Wire.SHARE_RESULT_UNAVAILABLE
        return try {
            val send = Intent(Intent.ACTION_SEND)
                .setType("text/plain")
                .putExtra(Intent.EXTRA_SUBJECT, subject)
                .putExtra(Intent.EXTRA_TEXT, text)
            activity.startActivity(Intent.createChooser(send, null))
            Wire.SHARE_RESULT_OK
        } catch (_: Exception) {
            Wire.SHARE_RESULT_FAILED
        }
    }
}
