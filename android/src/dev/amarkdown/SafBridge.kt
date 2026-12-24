package dev.amarkdown

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import org.json.JSONArray
import org.json.JSONObject
import java.io.FileNotFoundException

/**
 * Thin SAF bridge called from Rust over JNI (`dev/amarkdown/SafBridge` static methods).
 *
 * Holds the persisted tree URI and its persistable read/write permission in SharedPreferences,
 * lists directories through DocumentsContract and reads/writes file bytes through ContentResolver.
 * Errors are returned as short error codes; the Rust `SafProvider` maps them to displayable
 * errors. All calls happen on the UI thread inside Rune's Android host.
 */
object SafBridge {
    const val REQUEST_PICK_TREE = 0x5240

    private const val PREFS = "amarkdown"
    private const val KEY_TREE_URI = "tree_uri"

    private val READ_WRITE_FLAGS =
        Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION

    @Volatile
    private var activityRef: Activity? = null

    @Volatile
    private var appContext: Context? = null

    @Volatile
    private var lastErrorCode: String = "unreadable"

    fun bind(activity: Activity) {
        activityRef = activity
        appContext = activity.applicationContext
    }

    fun unbind(activity: Activity) {
        if (activityRef === activity) {
            activityRef = null
        }
    }

    /** "none" when no folder was chosen, "ready" when authorized and reachable, else "revoked". */
    @JvmStatic
    fun rootStatus(): String {
        val context = appContext ?: return "none"
        val uriString = prefs(context).getString(KEY_TREE_URI, null)
        if (uriString.isNullOrEmpty()) return "none"
        val uri = try {
            Uri.parse(uriString)
        } catch (_: Exception) {
            return "revoked"
        }
        return if (authorized(context, uri) && rootReachable(context, uri)) "ready" else "revoked"
    }

    /** Launches ACTION_OPEN_DOCUMENT_TREE. Returns "ok" when started, else an error code. */
    @Suppress("DEPRECATION")
    @JvmStatic
    fun pickFolder(): String {
        val activity = activityRef ?: return "unavailable"
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
            addFlags(READ_WRITE_FLAGS or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
        }
        return try {
            activity.startActivityForResult(intent, REQUEST_PICK_TREE)
            "ok"
        } catch (_: Exception) {
            "failed"
        }
    }

    /** Handles the folder picker result: persists the tree permission and URI. */
    @Suppress("DEPRECATION")
    fun onTreePicked(activity: Activity, resultCode: Int, data: Intent?) {
        if (resultCode != Activity.RESULT_OK) return
        val uri = data?.data ?: return
        if (!DocumentsContract.isTreeUri(uri)) return
        try {
            activity.contentResolver.takePersistableUriPermission(uri, READ_WRITE_FLAGS)
        } catch (_: SecurityException) {
            return
        }
        prefs(activity).edit().putString(KEY_TREE_URI, uri.toString()).apply()
    }

    /** Lists a directory under the tree as a UTF-8 JSON envelope. */
    @JvmStatic
    fun listDir(path: String): ByteArray {
        val segments = parseSegments(path) ?: return errorJson("invalid_name")
        val tree = currentTree() ?: return errorJson("revoked")
        return try {
            val resolved = resolve(tree, segments)
            if (resolved == null || !resolved.isDir) {
                return errorJson("not_found")
            }
            val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(
                tree.uri,
                resolved.docId,
            )
            val projection = arrayOf(
                DocumentsContract.Document.COLUMN_DOCUMENT_ID,
                DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                DocumentsContract.Document.COLUMN_MIME_TYPE,
                DocumentsContract.Document.COLUMN_SIZE,
                DocumentsContract.Document.COLUMN_LAST_MODIFIED,
            )
            val cursor = tree.ctx.contentResolver
                .query(childrenUri, projection, null, null, null)
                ?: return errorJson("unreadable")
            val entries = JSONArray()
            cursor.use { cursor ->
                val idCol = cursor.getColumnIndexOrThrow(
                    DocumentsContract.Document.COLUMN_DOCUMENT_ID
                )
                val nameCol = cursor.getColumnIndexOrThrow(
                    DocumentsContract.Document.COLUMN_DISPLAY_NAME
                )
                val mimeCol = cursor.getColumnIndexOrThrow(
                    DocumentsContract.Document.COLUMN_MIME_TYPE
                )
                val sizeCol = cursor.getColumnIndexOrThrow(
                    DocumentsContract.Document.COLUMN_SIZE
                )
                val modifiedCol = cursor.getColumnIndexOrThrow(
                    DocumentsContract.Document.COLUMN_LAST_MODIFIED
                )
                while (cursor.moveToNext()) {
                    if (cursor.getString(idCol) == null) continue
                    val name = cursor.getString(nameCol) ?: continue
                    val isDir =
                        cursor.getString(mimeCol) == DocumentsContract.Document.MIME_TYPE_DIR
                    val entry = JSONObject()
                    entry.put("name", name)
                    entry.put("is_dir", isDir)
                    if (isDir) {
                        entry.put("size", 0L)
                        entry.put("modified", JSONObject.NULL)
                    } else {
                        val size = if (cursor.isNull(sizeCol)) 0L else cursor.getLong(sizeCol)
                        entry.put("size", size.coerceAtLeast(0L))
                        val modified = if (cursor.isNull(modifiedCol)) {
                            null
                        } else {
                            (cursor.getLong(modifiedCol) / 1000L).coerceAtLeast(0L)
                        }
                        if (modified == null) {
                            entry.put("modified", JSONObject.NULL)
                        } else {
                            entry.put("modified", modified)
                        }
                    }
                    entries.put(entry)
                }
            }
            val envelope = JSONObject()
            envelope.put("ok", true)
            envelope.put("entries", entries)
            envelope.toString().toByteArray(Charsets.UTF_8)
        } catch (_: SecurityException) {
            errorJson("revoked")
        } catch (_: FileNotFoundException) {
            errorJson("not_found")
        } catch (_: Exception) {
            errorJson("unreadable")
        }
    }

    /** Reads a document's bytes; returns null on failure and records `lastError()`. */
    @JvmStatic
    fun readFile(path: String): ByteArray? {
        val segments = parseSegments(path)
        if (segments == null || segments.isEmpty()) {
            lastErrorCode = "invalid_name"
            return null
        }
        val tree = currentTree() ?: run {
            lastErrorCode = "revoked"
            return null
        }
        return try {
            val resolved = resolve(tree, segments)
            when {
                resolved == null -> {
                    lastErrorCode = "not_found"
                    null
                }
                resolved.isDir -> {
                    lastErrorCode = "unreadable"
                    null
                }
                else -> {
                    val docUri = DocumentsContract.buildDocumentUriUsingTree(
                        tree.uri,
                        resolved.docId,
                    )
                    val bytes = tree.ctx.contentResolver.openInputStream(docUri)?.use {
                        it.readBytes()
                    }
                    if (bytes == null) {
                        lastErrorCode = "unreadable"
                        null
                    } else {
                        lastErrorCode = "ok"
                        bytes
                    }
                }
            }
        } catch (_: SecurityException) {
            lastErrorCode = "revoked"
            null
        } catch (_: FileNotFoundException) {
            lastErrorCode = "not_found"
            null
        } catch (_: Exception) {
            lastErrorCode = "unreadable"
            null
        }
    }

    /** Overwrites an existing document's bytes. Returns "ok" or an error code. */
    @JvmStatic
    fun writeFile(path: String, bytes: ByteArray): String {
        val segments = parseSegments(path)
        if (segments == null || segments.isEmpty()) return "invalid_name"
        val tree = currentTree() ?: return "revoked"
        return try {
            val resolved = resolve(tree, segments)
            if (resolved == null) {
                "not_found"
            } else if (resolved.isDir) {
                "unreadable"
            } else {
                val docUri = DocumentsContract.buildDocumentUriUsingTree(tree.uri, resolved.docId)
                val stream = tree.ctx.contentResolver.openOutputStream(docUri, "wt")
                if (stream == null) {
                    "unwritable"
                } else {
                    stream.use { out ->
                        out.write(bytes)
                        out.flush()
                    }
                    "ok"
                }
            }
        } catch (_: SecurityException) {
            "revoked"
        } catch (_: FileNotFoundException) {
            "not_found"
        } catch (_: Exception) {
            "unwritable"
        }
    }

    /** Error code recorded by the last failed [readFile]. */
    @JvmStatic
    fun lastError(): String = lastErrorCode

    private data class Tree(val ctx: Context, val uri: Uri, val rootId: String)

    private data class Resolved(val docId: String, val isDir: Boolean)

    private fun prefs(context: Context) = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    private fun authorized(context: Context, uri: Uri): Boolean {
        if (!DocumentsContract.isTreeUri(uri)) return false
        val granted = context.contentResolver.persistedUriPermissions.any {
            it.uri == uri && it.isReadPermission && it.isWritePermission
        }
        return granted
    }

    private fun rootReachable(context: Context, uri: Uri): Boolean {
        return try {
            val rootId = DocumentsContract.getTreeDocumentId(uri)
            val rootUri = DocumentsContract.buildDocumentUriUsingTree(uri, rootId)
            context.contentResolver
                .query(
                    rootUri,
                    arrayOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID),
                    null,
                    null,
                    null,
                )
                ?.use { cursor -> cursor.moveToFirst() }
                ?: false
        } catch (_: Exception) {
            false
        }
    }

    private fun currentTree(): Tree? {
        val context = appContext ?: return null
        val uriString = prefs(context).getString(KEY_TREE_URI, null)
        if (uriString.isNullOrEmpty()) return null
        val uri = try {
            Uri.parse(uriString)
        } catch (_: Exception) {
            return null
        }
        if (!authorized(context, uri)) return null
        val rootId = try {
            DocumentsContract.getTreeDocumentId(uri)
        } catch (_: Exception) {
            return null
        }
        return Tree(context, uri, rootId)
    }

    /** Splits a root-relative `/`-separated path; rejects empty, `.` and `..` segments. */
    private fun parseSegments(path: String): List<String>? {
        if (path.isEmpty()) return emptyList()
        val parts = path.split('/')
        if (parts.any { it.isEmpty() || it == "." || it == ".." }) return null
        return parts
    }

    private fun findChild(
        tree: Tree,
        parentId: String,
        name: String,
    ): Resolved? {
        val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(tree.uri, parentId)
        val projection = arrayOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
        )
        tree.ctx.contentResolver
            .query(childrenUri, projection, null, null, null)
            ?.use { cursor ->
                val idCol = cursor.getColumnIndexOrThrow(
                    DocumentsContract.Document.COLUMN_DOCUMENT_ID
                )
                val nameCol = cursor.getColumnIndexOrThrow(
                    DocumentsContract.Document.COLUMN_DISPLAY_NAME
                )
                val mimeCol = cursor.getColumnIndexOrThrow(
                    DocumentsContract.Document.COLUMN_MIME_TYPE
                )
                while (cursor.moveToNext()) {
                    if (cursor.getString(nameCol) != name) continue
                    val docId = cursor.getString(idCol) ?: continue
                    val isDir =
                        cursor.getString(mimeCol) == DocumentsContract.Document.MIME_TYPE_DIR
                    return Resolved(docId, isDir)
                }
            }
        return null
    }

    private fun resolve(tree: Tree, segments: List<String>): Resolved? {
        var current = Resolved(tree.rootId, true)
        for (segment in segments) {
            if (!current.isDir) return null
            current = findChild(tree, current.docId, segment) ?: return null
        }
        return current
    }

    private fun errorJson(code: String): ByteArray =
        JSONObject().put("ok", false).put("error", code).toString().toByteArray(Charsets.UTF_8)
}
