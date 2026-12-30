package dev.amarkdown

import android.app.Activity
import android.content.ContentResolver
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import java.io.ByteArrayOutputStream
import java.io.FileOutputStream
import java.io.OutputStream

/**
 * Thin Android external-file bridge called from Rust over JNI (`dev/amarkdown/ExternalFileBridge`
 * static methods).
 *
 * Handles `ACTION_VIEW` / `ACTION_EDIT` intents from the system file manager. The chosen URI's
 * display name and bounded bytes are read on a background thread into a one-shot pending result;
 * Rust polls the status, validates/flushes its current document, then accepts the pending URI as
 * the active write-back target. `writeActive` performs a provider-controlled best-effort stream
 * replacement (best-effort truncate/write via `"wt"` with `"w"` fallback, non-atomic — distinct
 * from SafBridge's folder temp/backup swap). No storage permission or network is requested; all
 * failures return wire codes and never crash the app.
 */
object ExternalFileBridge {
    /** External read cap: 32 MiB, mirrored by Rust `MAX_ANDROID_INPUT_BYTES`. */
    private const val MAX_OPEN_BYTES = 32 * 1024 * 1024

    private const val MIME_MARKDOWN = "text/markdown"
    private const val MIME_X_MARKDOWN = "text/x-markdown"

    private val READ_WRITE_FLAGS =
        Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION

    private val lock = Any()

    @Volatile
    private var activityRef: Activity? = null

    @Volatile
    private var appContext: Context? = null

    private var pendingStatus: String = Wire.EXTERNAL_OPEN_STATUS_NONE
    private var pendingName: String? = null
    private var pendingBytes: ByteArray? = null
    private var pendingUri: Uri? = null
    private var activeUri: Uri? = null

    /** Monotonic request token so an older background read cannot overwrite a newer intent. */
    private var requestId = 0L

    private sealed class PrepareOutcome {
        class Ok(val name: String?, val bytes: ByteArray) : PrepareOutcome()
        object Unsupported : PrepareOutcome()
        object TooLarge : PrepareOutcome()
        object Failed : PrepareOutcome()
    }

    fun bind(activity: Activity) {
        activityRef = activity
        appContext = activity.applicationContext
    }

    fun unbind(activity: Activity) {
        if (activityRef === activity) {
            activityRef = null
        }
    }

    /**
     * Captures an `ACTION_VIEW` / `ACTION_EDIT` content:// or file:// Markdown URI. Returns `true`
     * when a read was started (latest pending result wins) and `false` for unrelated/invalid
     * intents. Best-effort persistable permission is requested when the intent grants it.
     */
    @JvmStatic
    fun handleIntent(activity: Activity, intent: Intent?): Boolean {
        if (intent == null) return false
        val action = intent.action
        if (action != Intent.ACTION_VIEW && action != Intent.ACTION_EDIT) return false
        if ((intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0) return false
        val uri = intent.data ?: return false
        val scheme = uri.scheme?.lowercase()
        if (scheme != "content" && scheme != "file") return false
        val grantFlags = intent.flags and READ_WRITE_FLAGS
        if (grantFlags != 0) {
            try {
                activity.contentResolver.takePersistableUriPermission(uri, grantFlags)
            } catch (_: SecurityException) {
            } catch (_: Exception) {
            }
        }
        val token: Long
        synchronized(lock) {
            requestId += 1
            token = requestId
            pendingStatus = Wire.EXTERNAL_OPEN_STATUS_PENDING
            pendingName = null
            pendingBytes = null
            pendingUri = uri
        }
        val resolver = activity.applicationContext.contentResolver
        val mime = try {
            intent.type ?: resolver.getType(uri)
        } catch (_: Exception) {
            null
        }
        Thread({
            val outcome = try {
                prepare(resolver, uri, mime)
            } catch (_: Exception) {
                PrepareOutcome.Failed
            }
            synchronized(lock) {
                if (requestId != token) return@synchronized
                when (outcome) {
                    is PrepareOutcome.Ok -> {
                        pendingStatus = Wire.EXTERNAL_OPEN_STATUS_PICKED
                        pendingName = outcome.name
                        pendingBytes = outcome.bytes
                        pendingUri = uri
                    }
                    PrepareOutcome.Unsupported -> {
                        clearPendingLocked()
                        pendingStatus = Wire.EXTERNAL_OPEN_STATUS_UNSUPPORTED
                    }
                    PrepareOutcome.TooLarge -> {
                        clearPendingLocked()
                        pendingStatus = Wire.EXTERNAL_OPEN_STATUS_TOO_LARGE
                    }
                    PrepareOutcome.Failed -> {
                        clearPendingLocked()
                        pendingStatus = Wire.EXTERNAL_OPEN_STATUS_READ_ERROR
                    }
                }
            }
        }, "amarkdown-external-read").start()
        return true
    }

    /**
     * One-shot pending-open status: "none", "pending", "picked", "read_error", "too_large" or
     * "unsupported". Picked bytes/name stay available until `takePendingOpenBytes`; terminal
     * error statuses clear after being read.
     */
    @JvmStatic
    fun takePendingOpenStatus(): String = synchronized(lock) {
        val status = pendingStatus
        if (status != Wire.EXTERNAL_OPEN_STATUS_NONE &&
            status != Wire.EXTERNAL_OPEN_STATUS_PENDING &&
            status != Wire.EXTERNAL_OPEN_STATUS_PICKED
        ) {
            clearPendingLocked()
        }
        status
    }

    /** Optional display name of the pending picked document (read before consuming bytes). */
    @JvmStatic
    fun takePendingOpenName(): String? = synchronized(lock) { pendingName }

    /**
     * Consumes the picked document bytes while keeping the pending URI available for
     * `acceptPendingOpen` / `discardPendingOpen`; returns null unless the status is "picked".
     */
    @JvmStatic
    fun takePendingOpenBytes(): ByteArray? = synchronized(lock) {
        if (pendingStatus != Wire.EXTERNAL_OPEN_STATUS_PICKED) return@synchronized null
        val bytes = pendingBytes
        pendingStatus = Wire.EXTERNAL_OPEN_STATUS_NONE
        pendingName = null
        pendingBytes = null
        if (bytes == null) {
            pendingUri = null
        }
        bytes
    }

    /** Activates the pending URI as the active write-back target. Returns "ok" or an error code. */
    @JvmStatic
    fun acceptPendingOpen(): String = synchronized(lock) {
        val uri = pendingUri ?: return@synchronized Wire.ERROR_UNWRITABLE
        pendingUri = null
        activeUri = uri
        Wire.RESULT_OK
    }

    /** Discards any pending result/URI without changing the active write-back target. */
    @JvmStatic
    fun discardPendingOpen(): String = synchronized(lock) {
        clearPendingLocked()
        Wire.RESULT_OK
    }

    /**
     * Writes [bytes] to the active external URI. Best-effort, non-atomic and provider-controlled:
     * tries `"wt"` then `"w"` via ContentResolver.openOutputStream, flushes, and fsyncs when the
     * stream is a FileOutputStream. Returns "ok", "revoked" (SecurityException) or "unwritable".
     */
    @JvmStatic
    fun writeActive(bytes: ByteArray): String {
        val uri = synchronized(lock) { activeUri } ?: return Wire.ERROR_UNWRITABLE
        val resolver = appContext?.contentResolver ?: return Wire.ERROR_UNWRITABLE
        return try {
            val stream = openOutput(resolver, uri) ?: return Wire.ERROR_UNWRITABLE
            stream.use { out ->
                out.write(bytes)
                out.flush()
                if (out is FileOutputStream) {
                    try {
                        out.fd.sync()
                    } catch (_: Exception) {
                    }
                }
            }
            Wire.RESULT_OK
        } catch (_: SecurityException) {
            Wire.ERROR_REVOKED
        } catch (_: Exception) {
            Wire.ERROR_UNWRITABLE
        }
    }

    /** Clears the active write-back URI when leaving the external document. */
    @JvmStatic
    fun clearActive(): String = synchronized(lock) {
        activeUri = null
        Wire.RESULT_OK
    }

    private fun clearPendingLocked() {
        pendingStatus = Wire.EXTERNAL_OPEN_STATUS_NONE
        pendingName = null
        pendingBytes = null
        pendingUri = null
    }

    private fun prepare(resolver: ContentResolver, uri: Uri, mime: String?): PrepareOutcome {
        val name = displayName(resolver, uri)
        if (!isMarkdown(name, mime)) return PrepareOutcome.Unsupported
        return when (val outcome = readBytes(resolver, uri)) {
            is ReadOutcome.Ok -> PrepareOutcome.Ok(name, outcome.bytes)
            ReadOutcome.TooLarge -> PrepareOutcome.TooLarge
            ReadOutcome.Failed -> PrepareOutcome.Failed
        }
    }

    private fun isMarkdown(name: String?, mime: String?): Boolean {
        val normalizedMime = mime?.substringBefore(';')?.trim()?.lowercase()
        if (normalizedMime == MIME_MARKDOWN || normalizedMime == MIME_X_MARKDOWN) return true
        val extension = name?.substringAfterLast('.', "")?.lowercase()
        return extension == "md" || extension == "markdown"
    }

    private fun openOutput(resolver: ContentResolver, uri: Uri): OutputStream? {
        try {
            return resolver.openOutputStream(uri, "wt")
        } catch (error: SecurityException) {
            throw error
        } catch (_: Exception) {
        }
        return resolver.openOutputStream(uri, "w")
    }

    private sealed class ReadOutcome {
        class Ok(val bytes: ByteArray) : ReadOutcome()
        object TooLarge : ReadOutcome()
        object Failed : ReadOutcome()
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
                    if (total > MAX_OPEN_BYTES) return ReadOutcome.TooLarge
                    out.write(buffer, 0, read)
                }
                ReadOutcome.Ok(out.toByteArray())
            }
        } catch (_: Exception) {
            ReadOutcome.Failed
        }
    }

    private fun displayName(resolver: ContentResolver, uri: Uri): String? {
        try {
            resolver
                .query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
                ?.use { cursor ->
                    if (!cursor.moveToFirst()) return@use null
                    val index = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (index < 0) null else cursor.getString(index)?.trim()?.takeIf { it.isNotEmpty() }
                }
                ?.let { return it }
        } catch (_: Exception) {
        }
        val segment = uri.lastPathSegment?.substringAfterLast('/')?.trim()
        return segment?.takeIf { it.isNotEmpty() && it.contains('.') }
    }
}
