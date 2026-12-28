package dev.amarkdown

import android.app.Activity
import android.content.Context

/**
 * Thin SharedPreferences settings bridge called from Rust over JNI
 * (`dev/amarkdown/SettingsBridge` static methods).
 *
 * Stores the user's appearance mode, document font size, code-block wrapping, theme slots,
 * custom-theme collection and theme-motion settings (`theme_motion_intensity`,
 * `theme_motion_respect_reduced_motion`, `theme_motion_pause_typing`,
 * `theme_motion_pause_background`, `theme_motion_disable_large_files`) in a private
 * SharedPreferences file (`amarkdown_settings`). No network, files or permissions are involved; writes use `commit()`
 * so returned success is durable. Every failure returns a wire error code or null and never
 * crashes the app.
 */
object SettingsBridge {
    private const val PREFS = "amarkdown_settings"

    @Volatile
    private var activityRef: Activity? = null

    private fun prefs(context: Context) =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    fun bind(activity: Activity) {
        activityRef = activity
    }

    fun unbind(activity: Activity) {
        if (activityRef === activity) {
            activityRef = null
        }
    }

    /** Returns the stored value for [key], or null when absent/unavailable. */
    @JvmStatic
    fun getSetting(key: String): String? {
        val context = activityRef?.applicationContext ?: return null
        return try {
            prefs(context).getString(key, null)
        } catch (_: Exception) {
            null
        }
    }

    /** Persists [key] = [value]; returns "ok", "unavailable" or "failed". */
    @JvmStatic
    fun setSetting(key: String, value: String): String {
        val context = activityRef?.applicationContext ?: return Wire.SETTINGS_RESULT_UNAVAILABLE
        return try {
            val ok = prefs(context).edit().putString(key, value).commit()
            if (ok) Wire.SETTINGS_RESULT_OK else Wire.SETTINGS_RESULT_FAILED
        } catch (_: Exception) {
            Wire.SETTINGS_RESULT_FAILED
        }
    }
}
