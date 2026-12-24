package dev.amarkdown

import android.app.Activity
import android.content.ContentResolver
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import java.io.ByteArrayOutputStream

/**
 * Thin Android image-picker bridge called from Rust over JNI (`dev/amarkdown/ImageBridge`
 * static methods).
 *
 * Launches the system image picker (`ACTION_PICK_IMAGES` on Android 13+, falling back to
 * `ACTION_OPEN_DOCUMENT` for the image MIME type), reads the chosen URI's bytes through
 * ContentResolver on a background thread with a bounded buffer, and exposes the one-shot result
 * to Rust's poll loop. Only the quick picker launch and result hand-off touch the UI thread.
 */
object ImageBridge {
    const val REQUEST_PICK_IMAGE = 0x5241

    /** Picker input cap: 32 MiB (documented; distinct "too_large" status below). */
    private const val MAX_PICK_BYTES = 32 * 1024 * 1024

    private val lock = Any()

    @Volatile
    private var activityRef: Activity? = null

    private var pendingStatus = Wire.IMAGE_STATUS_NONE
    private var pendingBytes: ByteArray? = null
    private var pendingName: String? = null

    /** Monotonic request token so an older background read cannot overwrite a newer pick. */
    private var requestId = 0L

    private sealed class ReadOutcome {
        class Ok(val bytes: ByteArray) : ReadOutcome()
        object TooLarge : ReadOutcome()
        object Failed : ReadOutcome()
    }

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
        val activity = activityRef ?: return Wire.IMAGE_PICK_UNAVAILABLE
        synchronized(lock) {
            requestId += 1
            pendingStatus = Wire.IMAGE_STATUS_NONE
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
            return Wire.IMAGE_PICK_FAILED
        }
        synchronized(lock) {
            pendingStatus = Wire.IMAGE_STATUS_PENDING
        }
        return Wire.IMAGE_PICK_OK
    }

    /** Handles the picker result: starts a background read (or records cancellation). */
    @JvmStatic
    fun onImagePicked(activity: Activity, resultCode: Int, data: Intent?) {
        val uri = data?.data
        if (resultCode != Activity.RESULT_OK || uri == null) {
            synchronized(lock) {
                pendingStatus = Wire.IMAGE_STATUS_CANCELLED
                pendingBytes = null
                pendingName = null
            }
            return
        }
        val token = synchronized(lock) {
            pendingStatus = Wire.IMAGE_STATUS_PENDING
            requestId
        }
        // The app context outlives this short read and avoids retaining the Activity.
        val resolver = activity.applicationContext.contentResolver
        Thread({
            val outcome = readBytes(resolver, uri)
            val name = displayName(resolver, uri)
            synchronized(lock) {
                if (requestId != token) return@synchronized
                when (outcome) {
                    is ReadOutcome.Ok -> {
                        if (outcome.bytes.isEmpty()) {
                            pendingStatus = Wire.IMAGE_STATUS_READ_ERROR
                            pendingBytes = null
                            pendingName = null
                        } else {
                            pendingStatus = Wire.IMAGE_STATUS_PICKED
                            pendingBytes = outcome.bytes
                            pendingName = name
                        }
                    }
                    ReadOutcome.TooLarge -> {
                        pendingStatus = Wire.IMAGE_STATUS_TOO_LARGE
                        pendingBytes = null
                        pendingName = null
                    }
                    ReadOutcome.Failed -> {
                        pendingStatus = Wire.IMAGE_STATUS_READ_ERROR
                        pendingBytes = null
                        pendingName = null
                    }
                }
            }
        }, "amarkdown-image-read").start()
    }

    /**
     * One-shot result status: "none", "pending", "picked", "cancelled", "error", "read_error" or
     * "too_large". Picked bytes and name stay available until [takeResultBytes] consumes them;
     * terminal failure/cancel statuses are cleared after being read.
     */
    @JvmStatic
    fun takeResultStatus(): String = synchronized(lock) {
        val status = pendingStatus
        if (status != Wire.IMAGE_STATUS_NONE &&
            status != Wire.IMAGE_STATUS_PENDING &&
            status != Wire.IMAGE_STATUS_PICKED
        ) {
            pendingStatus = Wire.IMAGE_STATUS_NONE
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
        pendingStatus = Wire.IMAGE_STATUS_NONE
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

    private fun readBytes(resolver: ContentResolver, uri: Uri): ReadOutcome {
        return try {
            val stream = resolver.openInputStream(uri) ?: return ReadOutcome.Failed
            stream.use { input ->
                val out = ByteArrayOutputStream()
                val buffer = ByteArray(16 * 1024)
                var total = 0
                while (true) {
                    val read = input.read(buffer)
                    if (read < 0) break
                    if (read == 0) continue
                    total += read
                    if (total > MAX_PICK_BYTES) return ReadOutcome.TooLarge
                    out.write(buffer, 0, read)
                }
                ReadOutcome.Ok(out.toByteArray())
            }
        } catch (_: Exception) {
            ReadOutcome.Failed
        }
    }

    private fun displayName(resolver: ContentResolver, uri: Uri): String? {
        return try {
            resolver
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
