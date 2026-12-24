package dev.amarkdown

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import java.io.ByteArrayOutputStream

/**
 * Thin Android image-picker bridge called from Rust over JNI (`dev/amarkdown/ImageBridge`
 * static methods).
 *
 * Launches the system image picker (`ACTION_PICK_IMAGES` on Android 13+, falling back to
 * `ACTION_OPEN_DOCUMENT` for the image MIME type), reads the chosen URI's bytes through ContentResolver
 * with a bounded buffer, and exposes the one-shot result to Rust's poll loop. All calls happen
 * on the UI thread inside Rune's Android host.
 */
object ImageBridge {
    const val REQUEST_PICK_IMAGE = 0x5241

    private const val MAX_PICK_BYTES = 32 * 1024 * 1024
    private const val STATUS_NONE = "none"
    private const val STATUS_PENDING = "pending"
    private const val STATUS_PICKED = "picked"
    private const val STATUS_CANCELLED = "cancelled"
    private const val STATUS_ERROR = "error"

    private val lock = Any()

    @Volatile
    private var activityRef: Activity? = null

    private var pendingStatus = STATUS_NONE
    private var pendingBytes: ByteArray? = null
    private var pendingName: String? = null

    fun bind(activity: Activity) {
        activityRef = activity
    }

    fun unbind(activity: Activity) {
        if (activityRef === activity) {
            activityRef = null
        }
    }

    /**
     * Launches the system image picker. Returns "ok" (result arrives through [onImagePicked]),
     * "unavailable" when no activity is bound, or "failed" when no picker could be launched.
     */
    @JvmStatic
    fun pickImage(): String {
        val activity = activityRef ?: return "unavailable"
        synchronized(lock) {
            pendingStatus = STATUS_NONE
            pendingBytes = null
            pendingName = null
        }
        val launched = try {
            activity.startActivityForResult(photoPickerIntent(), REQUEST_PICK_IMAGE)
            true
        } catch (_: Exception) {
            try {
                activity.startActivityForResult(openDocumentIntent(), REQUEST_PICK_IMAGE)
                true
            } catch (_: Exception) {
                false
            }
        }
        if (!launched) {
            return "failed"
        }
        synchronized(lock) {
            pendingStatus = STATUS_PENDING
        }
        return "ok"
    }

    /** Handles the picker result: stores bytes + optional display name for Rust to poll. */
    @JvmStatic
    fun onImagePicked(activity: Activity, resultCode: Int, data: Intent?) {
        val uri = data?.data
        if (resultCode != Activity.RESULT_OK || uri == null) {
            synchronized(lock) {
                pendingStatus = STATUS_CANCELLED
                pendingBytes = null
                pendingName = null
            }
            return
        }
        val bytes = readBytes(activity, uri)
        val name = displayName(activity, uri)
        synchronized(lock) {
            if (bytes == null || bytes.isEmpty()) {
                pendingStatus = STATUS_ERROR
                pendingBytes = null
                pendingName = null
            } else {
                pendingStatus = STATUS_PICKED
                pendingBytes = bytes
                pendingName = name
            }
        }
    }

    /**
     * One-shot result status: "none", "pending", "picked", "cancelled" or "error". Picked bytes
     * and name stay available until [takeResultBytes] consumes them; cancelled/error are cleared
     * after being read.
     */
    @JvmStatic
    fun takeResultStatus(): String = synchronized(lock) {
        val status = pendingStatus
        if (status == STATUS_CANCELLED || status == STATUS_ERROR) {
            pendingStatus = STATUS_NONE
            pendingBytes = null
            pendingName = null
        }
        status
    }

    /** Optional display name of the picked image, read before [takeResultBytes]. */
    @JvmStatic
    fun takeResultName(): String? = synchronized(lock) { pendingName }

    /** Consumes the picked image's raw bytes and resets the one-shot result. */
    @JvmStatic
    fun takeResultBytes(): ByteArray? = synchronized(lock) {
        val bytes = pendingBytes
        pendingStatus = STATUS_NONE
        pendingBytes = null
        pendingName = null
        bytes
    }

    private fun photoPickerIntent(): Intent =
        Intent("android.provider.action.PICK_IMAGES")
            .setType("image/*")
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)

    private fun openDocumentIntent(): Intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
        addCategory(Intent.CATEGORY_OPENABLE)
        type = "image/*"
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }

    private fun readBytes(activity: Activity, uri: Uri): ByteArray? {
        return try {
            activity.contentResolver.openInputStream(uri)?.use { stream ->
                val out = ByteArrayOutputStream()
                val buffer = ByteArray(16 * 1024)
                var total = 0
                while (true) {
                    val read = stream.read(buffer)
                    if (read < 0) break
                    total += read
                    if (total > MAX_PICK_BYTES) return null
                    out.write(buffer, 0, read)
                }
                out.toByteArray()
            }
        } catch (_: Exception) {
            null
        }
    }

    private fun displayName(activity: Activity, uri: Uri): String? {
        return try {
            activity.contentResolver
                .query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
                ?.use { cursor ->
                    if (!cursor.moveToFirst()) return@use null
                    val index = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (index < 0) null else cursor.getString(index)
                }
        } catch (_: Exception) {
            null
        }
    }
}
