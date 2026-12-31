package dev.amarkdown

import android.app.Activity
import android.content.ContentResolver
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.FileNotFoundException
import java.io.FileOutputStream
import java.io.InputStream
import java.util.UUID

/**
 * Thin SAF bridge called from Rust over JNI (`dev/amarkdown/SafBridge` static methods).
 *
 * Holds the persisted tree URI and its persistable read/write permission in SharedPreferences,
 * lists directories through DocumentsContract and reads/writes file bytes through ContentResolver.
 * Errors are returned as short wire codes (`Wire`); the Rust `SafProvider` maps them to
 * displayable errors. All calls happen on the UI thread inside Rune's Android host.
 *
 * The doc-id cache and reachability probe are invalidated on app foreground, tree pick, and every
 * SAF error (including early validation/missing/unwritable mutation returns); `listDir` starts
 * from a fresh cache so disappeared children cannot leave stale path resolutions behind.
 * Mutations verify the provider's resulting display name; provider auto-renames (for example
 * `name (1)`) are cleaned up/restored and reported as `already_exists`, never `ok`.
 *
 * Writes are a best-effort non-truncating replacement: create a sibling temp document, write +
 * flush + fd.sync, rename the target to a hidden backup, rename the temp document to the target
 * name, verify the final display name, then delete the backup (restoring the backup if the swap
 * fails). Providers lacking create/rename/delete support fail safely without ever opening the
 * target with "wt". Cleanup deletes are best-effort because SAF has no atomic transaction.
 */
object SafBridge {
    const val REQUEST_PICK_TREE = 0x5240
    const val REQUEST_THEME_OPEN = 0x5242
    const val REQUEST_THEME_SAVE = 0x5243

    private const val PREFS = "amarkdown"
    private const val KEY_TREE_URI = "tree_uri"
    private const val KEY_ROOTS = "roots_json"
    private const val KEY_ACTIVE_ROOT = "active_root_uri"
    private const val KEY_ROOTS_REVISION = "roots_revision"

    /** Read cap for `readFile`: 32 MiB, mirrored by Rust `MAX_ANDROID_INPUT_BYTES`. */
    private const val MAX_READ_BYTES = 32 * 1024 * 1024

    /** Theme file cap: 64 KiB, mirrored by Rust `theme_file::MAX_THEME_FILE_BYTES`. */
    private const val MAX_THEME_FILE_BYTES = 64 * 1024

    private const val MIME_MARKDOWN = "text/markdown"
    private const val MIME_JSON = "application/json"

    private val READ_WRITE_FLAGS =
        Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION

    @Volatile
    private var activityRef: Activity? = null

    @Volatile
    private var appContext: Context? = null

    @Volatile
    private var lastErrorCode: String = Wire.ERROR_UNREADABLE

    @Volatile
    private var pickErrorCode: String = Wire.PICK_ERROR_NONE

    /** Theme file open/save one-shot state (UI thread; guard with [themeLock]). */
    private val themeLock = Any()
    private var themeOpenToken = 0L
    private var themeOpenStatus: String = Wire.THEME_FILE_STATUS_NONE
    private var themeOpenBytes: ByteArray? = null
    private var themeSaveToken = 0L
    private var themeSaveStatus: String = Wire.THEME_FILE_STATUS_NONE
    private var themeSaveBytes: ByteArray? = null

    /** Last reachability probe result, invalidated on foreground resume, pick and errors. */
    private var reachability: Reachability? = null

    /** Cached doc-id resolutions populated by listings and child queries (UI thread only). */
    private val childCache = HashMap<String, Resolved>()

    private data class Reachability(val treeUri: String, val reachable: Boolean)

    private data class StoredRoot(val uri: String, val name: String)

    private data class RootState(val roots: List<StoredRoot>, val activeUri: String?)

    private sealed class ThemeFileRead {
        class Ok(val bytes: ByteArray) : ThemeFileRead()
        object TooLarge : ThemeFileRead()
        object Failed : ThemeFileRead()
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
     * Called from the Activity when the app returns to the foreground: invalidates both the
     * reachability probe and the cached doc-id resolutions so the next lifecycle folder sync and
     * listings re-check the tree against the system.
     */
    fun onAppForeground() {
        reachability = null
        invalidateCache()
    }

    /** "none" when no folder was chosen, "ready" when authorized and reachable, else "revoked". */
    @JvmStatic
    fun rootStatus(): String {
        val context = appContext ?: return Wire.SAF_STATUS_NONE
        val uriString = loadRoots(context).activeUri ?: return Wire.SAF_STATUS_NONE
        val uri = try {
            Uri.parse(uriString)
        } catch (_: Exception) {
            return Wire.SAF_STATUS_REVOKED
        }
        if (!authorized(context, uri)) {
            reachability = null
            return Wire.SAF_STATUS_REVOKED
        }
        val cached = reachability
        val reachable = if (cached != null && cached.treeUri == uriString) {
            cached.reachable
        } else {
            val probe = rootReachable(context, uri)
            reachability = Reachability(uriString, probe)
            probe
        }
        return if (reachable) Wire.SAF_STATUS_READY else Wire.SAF_STATUS_REVOKED
    }

    /** Persisted roots and active marker as a UTF-8 JSON envelope. */
    @JvmStatic
    fun rootsJson(): String {
        val context = appContext ?: return errorJsonString(Wire.ERROR_UNREADABLE)
        return try {
            val state = loadRoots(context)
            val array = JSONArray()
            for (root in state.roots) {
                array.put(
                    JSONObject()
                        .put("uri", root.uri)
                        .put("name", root.name)
                        .put("active", root.uri == state.activeUri),
                )
            }
            val envelope = JSONObject()
            envelope.put("ok", true)
            envelope.put("active", state.activeUri ?: JSONObject.NULL)
            envelope.put("roots", array)
            envelope.toString()
        } catch (_: Exception) {
            errorJsonString(Wire.ERROR_UNREADABLE)
        }
    }

    /** Decimal revision/signature of the persisted root list and active selection. */
    @JvmStatic
    fun rootsRevision(): String {
        val context = appContext ?: return "0"
        return prefs(context).getLong(KEY_ROOTS_REVISION, 0L).toString()
    }

    /** Selects a persisted root as active. Returns "ok" or an error code. */
    @JvmStatic
    fun selectRoot(uri: String): String {
        val context = appContext ?: return Wire.ERROR_UNREADABLE
        val state = loadRoots(context)
        if (state.roots.none { it.uri == uri }) return Wire.ERROR_NOT_FOUND
        saveRoots(context, RootState(state.roots, uri), bumpRevision = true)
        return Wire.RESULT_OK
    }

    /**
     * Removes a persisted root authorization and releases its persistable URI permission when
     * possible. Files are never deleted. Removing the active root switches to another remaining
     * root or clears the active selection when none remain. Returns "ok" or an error code.
     */
    @JvmStatic
    fun removeRoot(uri: String): String {
        val context = appContext ?: return Wire.ERROR_UNREADABLE
        val state = loadRoots(context)
        if (state.roots.none { it.uri == uri }) return Wire.ERROR_NOT_FOUND
        try {
            context.contentResolver.releasePersistableUriPermission(Uri.parse(uri), READ_WRITE_FLAGS)
        } catch (_: Exception) {
            // Permission may already be gone or the provider may reject these flags; removal still proceeds.
        }
        val remaining = state.roots.filter { it.uri != uri }
        val nextActive = if (state.activeUri == uri) {
            remaining.firstOrNull()?.uri
        } else {
            state.activeUri?.takeIf { active -> remaining.any { it.uri == active } }
                ?: remaining.firstOrNull()?.uri
        }
        saveRoots(context, RootState(remaining, nextActive), bumpRevision = true)
        return Wire.RESULT_OK
    }

    /** Launches ACTION_OPEN_DOCUMENT_TREE. Returns "ok" when started, else an error code. */
    @Suppress("DEPRECATION")
    @JvmStatic
    fun pickFolder(): String {
        pickErrorCode = Wire.PICK_ERROR_NONE
        val activity = activityRef ?: return Wire.PICK_UNAVAILABLE
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
            addFlags(READ_WRITE_FLAGS or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
        }
        return try {
            activity.startActivityForResult(intent, REQUEST_PICK_TREE)
            Wire.PICK_OK
        } catch (_: Exception) {
            pickErrorCode = Wire.PICK_ERROR_FAILED
            Wire.PICK_FAILED
        }
    }

    /** Handles the folder picker result: persists the tree permission and URI. */
    @Suppress("DEPRECATION")
    fun onTreePicked(activity: Activity, resultCode: Int, data: Intent?) {
        if (resultCode != Activity.RESULT_OK) return
        val uri = data?.data
        if (uri == null || !DocumentsContract.isTreeUri(uri)) {
            pickErrorCode = Wire.PICK_ERROR_FAILED
            return
        }
        try {
            activity.contentResolver.takePersistableUriPermission(uri, READ_WRITE_FLAGS)
        } catch (_: SecurityException) {
            pickErrorCode = Wire.PICK_ERROR_PERMISSION_DENIED
            reachability = null
            invalidateCache()
            return
        } catch (_: Exception) {
            pickErrorCode = Wire.PICK_ERROR_FAILED
            reachability = null
            invalidateCache()
            return
        }
        val state = loadRoots(activity)
        val uriText = uri.toString()
        val name = resolveRootName(activity, uriText)
        val roots = state.roots.toMutableList()
        val existing = roots.indexOfFirst { it.uri == uriText }
        if (existing >= 0) {
            roots[existing] = StoredRoot(uriText, name)
        } else {
            roots.add(StoredRoot(uriText, name))
        }
        saveRoots(activity, RootState(roots, uriText), bumpRevision = true)
        pickErrorCode = Wire.PICK_ERROR_NONE
    }

    /**
     * One-shot folder-picker failure code: "none" when none is pending, otherwise a wire error.
     * Consumed so the gate shows the error once per failed pick.
     */
    @JvmStatic
    fun takePickError(): String {
        val code = pickErrorCode
        pickErrorCode = Wire.PICK_ERROR_NONE
        return code
    }

    /** Lists a directory under the tree as a UTF-8 JSON envelope. */
    @JvmStatic
    fun listDir(path: String): ByteArray {
        val segments = parseSegments(path) ?: return errorJsonResult(Wire.ERROR_INVALID_NAME)
        val tree = currentTree() ?: return errorJsonResult(Wire.ERROR_REVOKED)
        // Start every listing from a fresh cache so paths that disappeared from the provider are
        // not left behind as stale doc-id resolutions.
        invalidateCache()
        return try {
            val resolved = resolve(tree, segments)
            if (resolved == null || !resolved.isDir) {
                return errorJsonResult(Wire.ERROR_NOT_FOUND)
            }
            val children = queryChildren(tree, resolved.docId)
                ?: return errorJsonResult(Wire.ERROR_UNREADABLE)
            val entries = JSONArray()
            val dirPath = segments.joinToString("/")
            for (child in children) {
                cachePut(tree, childPath(dirPath, child.name), child.toResolved())
                val entry = JSONObject()
                entry.put("name", child.name)
                entry.put("is_dir", child.isDir)
                if (child.isDir) {
                    entry.put("size", 0L)
                    entry.put("modified", JSONObject.NULL)
                } else {
                    entry.put("size", child.size.coerceAtLeast(0L))
                    val modified = child.modified
                    if (modified == null) {
                        entry.put("modified", JSONObject.NULL)
                    } else {
                        entry.put("modified", modified)
                    }
                }
                entries.put(entry)
            }
            val envelope = JSONObject()
            envelope.put("ok", true)
            envelope.put("entries", entries)
            reachability = Reachability(tree.uri.toString(), true)
            envelope.toString().toByteArray(Charsets.UTF_8)
        } catch (_: SecurityException) {
            errorJsonAfterError(Wire.ERROR_REVOKED)
        } catch (_: FileNotFoundException) {
            errorJsonAfterError(Wire.ERROR_NOT_FOUND)
        } catch (_: Exception) {
            errorJsonAfterError(Wire.ERROR_UNREADABLE)
        }
    }

    /** Reads a document's bytes; returns null on failure and records `lastError()`. */
    @JvmStatic
    fun readFile(path: String): ByteArray? {
        val segments = parseSegments(path)
        if (segments == null || segments.isEmpty()) {
            return failRead(Wire.ERROR_INVALID_NAME)
        }
        val tree = currentTree() ?: return failRead(Wire.ERROR_REVOKED)
        return try {
            val resolved = resolve(tree, segments)
            when {
                resolved == null -> failRead(Wire.ERROR_NOT_FOUND)
                resolved.isDir -> failRead(Wire.ERROR_UNREADABLE)
                else -> {
                    val docUri = DocumentsContract.buildDocumentUriUsingTree(
                        tree.uri,
                        resolved.docId,
                    )
                    val input = tree.ctx.contentResolver.openInputStream(docUri)
                    if (input == null) {
                        failRead(Wire.ERROR_UNREADABLE)
                    } else {
                        val result = input.use { readBounded(it) }
                        when (result) {
                            is StreamRead.Ok -> {
                                lastErrorCode = Wire.RESULT_OK
                                reachability = Reachability(tree.uri.toString(), true)
                                result.bytes
                            }
                            StreamRead.TooLarge -> failRead(Wire.ERROR_TOO_LARGE)
                        }
                    }
                }
            }
        } catch (_: SecurityException) {
            failRead(Wire.ERROR_REVOKED)
        } catch (_: FileNotFoundException) {
            failRead(Wire.ERROR_NOT_FOUND)
        } catch (_: Exception) {
            failRead(Wire.ERROR_UNREADABLE)
        }
    }

    /**
     * Best-effort non-truncating replacement of an existing document's bytes. Returns "ok" or an
     * error code. Providers that cannot create/rename/delete documents fail with "unwritable"
     * while leaving the original document untouched.
     */
    @JvmStatic
    fun writeFile(path: String, bytes: ByteArray): String {
        val segments = parseSegments(path)
        if (segments == null || segments.isEmpty()) return errorResult(Wire.ERROR_INVALID_NAME)
        val tree = currentTree() ?: return errorResult(Wire.ERROR_REVOKED)
        val resolver = tree.ctx.contentResolver
        // Fresh cache so prechecks reflect live provider children, never stale resolved paths.
        invalidateCache()
        return try {
            val parent = resolve(tree, segments.dropLast(1))
                ?: return errorResult(Wire.ERROR_NOT_FOUND)
            if (!parent.isDir) return errorResult(Wire.ERROR_NOT_FOUND)
            val target = resolve(tree, segments) ?: return errorResult(Wire.ERROR_NOT_FOUND)
            if (target.isDir) return errorResult(Wire.ERROR_UNREADABLE)

            val targetName = segments.last()
            val mime = target.mime?.takeIf { it.isNotBlank() } ?: "application/octet-stream"
            val parentDocUri =
                DocumentsContract.buildDocumentUriUsingTree(tree.uri, parent.docId)
            val nonce = UUID.randomUUID().toString().take(8)
            val tempName = ".amarkdown-tmp-$targetName-$nonce"
            val tempUri = try {
                DocumentsContract.createDocument(resolver, parentDocUri, mime, tempName)
            } catch (_: Exception) {
                null
            } ?: return errorResult(Wire.ERROR_UNWRITABLE)

            if (!writeAndSync(resolver, tempUri, bytes)) {
                deleteDocument(resolver, tempUri)
                return errorResult(Wire.ERROR_UNWRITABLE)
            }

            val targetUri =
                DocumentsContract.buildDocumentUriUsingTree(tree.uri, target.docId)
            val backupName = ".amarkdown-bak-$targetName-$nonce"
            val backupUri = try {
                DocumentsContract.renameDocument(resolver, targetUri, backupName)
            } catch (_: Exception) {
                null
            }
            if (backupUri == null) {
                deleteDocument(resolver, tempUri)
                return errorResult(Wire.ERROR_UNWRITABLE)
            }

            val finalUri = try {
                DocumentsContract.renameDocument(resolver, tempUri, targetName)
            } catch (_: Exception) {
                null
            }
            if (finalUri == null) {
                // Swap failed: restore the original document and clean up the temp copy.
                try {
                    DocumentsContract.renameDocument(resolver, backupUri, targetName)
                } catch (_: Exception) {
                    // Best effort; cache invalidation below forces re-resolution.
                }
                deleteDocument(resolver, tempUri)
                return errorResult(Wire.ERROR_UNWRITABLE)
            }

            val finalDisplayName = documentDisplayName(resolver, finalUri)
            if (finalDisplayName != targetName) {
                // A provider auto-rename (or a newly appeared conflict) means we cannot claim the
                // target was replaced; remove our copy and restore the backed-up original.
                deleteDocument(resolver, finalUri)
                try {
                    DocumentsContract.renameDocument(resolver, backupUri, targetName)
                } catch (_: Exception) {
                    // Best effort; cache invalidation forces re-resolution.
                }
                return errorResult(Wire.ERROR_ALREADY_EXISTS)
            }

            deleteDocument(resolver, backupUri)
            val finalDocId = try {
                DocumentsContract.getDocumentId(finalUri)
            } catch (_: Exception) {
                null
            }
            invalidateCache()
            if (finalDocId != null) {
                cachePut(
                    tree,
                    segments.joinToString("/"),
                    Resolved(finalDocId, false, mime, targetName),
                )
            }
            reachability = Reachability(tree.uri.toString(), true)
            Wire.RESULT_OK
        } catch (_: SecurityException) {
            errorResult(Wire.ERROR_REVOKED)
        } catch (_: FileNotFoundException) {
            errorResult(Wire.ERROR_NOT_FOUND)
        } catch (_: Exception) {
            errorResult(Wire.ERROR_UNWRITABLE)
        }
    }

    /** Exclusively creates a new markdown document and writes its bytes. Returns "ok" or an error code. */
    @JvmStatic
    fun createFile(path: String, bytes: ByteArray): String {
        val segments = parseSegments(path)
        if (segments == null || segments.isEmpty()) return errorResult(Wire.ERROR_INVALID_NAME)
        val tree = currentTree() ?: return errorResult(Wire.ERROR_REVOKED)
        val resolver = tree.ctx.contentResolver
        // Fresh cache so prechecks reflect live provider children, never stale resolved paths.
        invalidateCache()
        return try {
            val parent = resolve(tree, segments.dropLast(1))
                ?: return errorResult(Wire.ERROR_NOT_FOUND)
            if (!parent.isDir) return errorResult(Wire.ERROR_NOT_FOUND)
            if (resolve(tree, segments) != null) return errorResult(Wire.ERROR_ALREADY_EXISTS)
            val parentDocUri =
                DocumentsContract.buildDocumentUriUsingTree(tree.uri, parent.docId)
            val name = segments.last()
            val created = DocumentsContract.createDocument(resolver, parentDocUri, MIME_MARKDOWN, name)
                ?: return errorResult(Wire.ERROR_UNWRITABLE)
            val actualName = documentDisplayName(resolver, created)
            if (actualName != name) {
                deleteDocument(resolver, created)
                return errorResult(Wire.ERROR_ALREADY_EXISTS)
            }
            if (!writeAndSync(resolver, created, bytes)) {
                deleteDocument(resolver, created)
                return errorResult(Wire.ERROR_UNWRITABLE)
            }
            val docId = try {
                DocumentsContract.getDocumentId(created)
            } catch (_: Exception) {
                null
            }
            invalidateCache()
            if (docId != null) {
                cachePut(tree, segments.joinToString("/"), Resolved(docId, false, MIME_MARKDOWN, name))
            }
            reachability = Reachability(tree.uri.toString(), true)
            Wire.RESULT_OK
        } catch (_: SecurityException) {
            errorResult(Wire.ERROR_REVOKED)
        } catch (_: FileNotFoundException) {
            errorResult(Wire.ERROR_NOT_FOUND)
        } catch (_: Exception) {
            errorResult(Wire.ERROR_UNWRITABLE)
        }
    }

    /** Exclusively creates a new directory. Returns "ok" or an error code. */
    @JvmStatic
    fun createDir(path: String): String {
        val segments = parseSegments(path)
        if (segments == null || segments.isEmpty()) return errorResult(Wire.ERROR_INVALID_NAME)
        val tree = currentTree() ?: return errorResult(Wire.ERROR_REVOKED)
        val resolver = tree.ctx.contentResolver
        // Fresh cache so prechecks reflect live provider children, never stale resolved paths.
        invalidateCache()
        return try {
            val parent = resolve(tree, segments.dropLast(1))
                ?: return errorResult(Wire.ERROR_NOT_FOUND)
            if (!parent.isDir) return errorResult(Wire.ERROR_NOT_FOUND)
            if (resolve(tree, segments) != null) return errorResult(Wire.ERROR_ALREADY_EXISTS)
            val parentDocUri =
                DocumentsContract.buildDocumentUriUsingTree(tree.uri, parent.docId)
            val name = segments.last()
            val created = DocumentsContract.createDocument(
                resolver,
                parentDocUri,
                DocumentsContract.Document.MIME_TYPE_DIR,
                name,
            ) ?: return errorResult(Wire.ERROR_UNWRITABLE)
            val actualName = documentDisplayName(resolver, created)
            if (actualName != name) {
                deleteDocument(resolver, created)
                return errorResult(Wire.ERROR_ALREADY_EXISTS)
            }
            val docId = try {
                DocumentsContract.getDocumentId(created)
            } catch (_: Exception) {
                null
            }
            invalidateCache()
            if (docId != null) {
                cachePut(
                    tree,
                    segments.joinToString("/"),
                    Resolved(docId, true, DocumentsContract.Document.MIME_TYPE_DIR, name),
                )
            }
            reachability = Reachability(tree.uri.toString(), true)
            Wire.RESULT_OK
        } catch (_: SecurityException) {
            errorResult(Wire.ERROR_REVOKED)
        } catch (_: FileNotFoundException) {
            errorResult(Wire.ERROR_NOT_FOUND)
        } catch (_: Exception) {
            errorResult(Wire.ERROR_UNWRITABLE)
        }
    }

    /**
     * Renames a document or directory within the same tree parent without overwriting an
     * existing destination. Only same-parent renames are supported (the app never moves items);
     * a cross-parent request returns `invalid_name`. Returns "ok" or an error code.
     */
    @JvmStatic
    fun rename(from: String, to: String): String {
        val fromSegments = parseSegments(from)
        val toSegments = parseSegments(to)
        if (fromSegments == null || fromSegments.isEmpty() ||
            toSegments == null || toSegments.isEmpty()
        ) {
            return errorResult(Wire.ERROR_INVALID_NAME)
        }
        val tree = currentTree() ?: return errorResult(Wire.ERROR_REVOKED)
        val resolver = tree.ctx.contentResolver
        // Fresh cache so prechecks reflect live provider children, never stale resolved paths.
        invalidateCache()
        return try {
            val source = resolve(tree, fromSegments) ?: return errorResult(Wire.ERROR_NOT_FOUND)
            if (from == to) return Wire.RESULT_OK
            if (resolve(tree, toSegments) != null) {
                return errorResult(Wire.ERROR_ALREADY_EXISTS)
            }
            val sourceParent = resolve(tree, fromSegments.dropLast(1))
                ?: return errorResult(Wire.ERROR_NOT_FOUND)
            val destParent = resolve(tree, toSegments.dropLast(1))
                ?: return errorResult(Wire.ERROR_NOT_FOUND)
            if (!sourceParent.isDir || !destParent.isDir) {
                return errorResult(Wire.ERROR_NOT_FOUND)
            }
            if (sourceParent.docId != destParent.docId) {
                return errorResult(Wire.ERROR_INVALID_NAME)
            }
            val sourceUri =
                DocumentsContract.buildDocumentUriUsingTree(tree.uri, source.docId)
            val newName = toSegments.last()
            val renamed = DocumentsContract.renameDocument(resolver, sourceUri, newName)
                ?: return errorResult(Wire.ERROR_UNWRITABLE)
            val actualName = documentDisplayName(resolver, renamed)
            if (actualName != newName) {
                // The provider auto-renamed (for example to "name (1)"): try to restore the old
                // display name and report a conflict instead of claiming success.
                try {
                    DocumentsContract.renameDocument(resolver, renamed, fromSegments.last())
                } catch (_: Exception) {
                    // Best effort; cache invalidation below forces re-resolution.
                }
                return errorResult(Wire.ERROR_ALREADY_EXISTS)
            }
            val newDocId = try {
                DocumentsContract.getDocumentId(renamed)
            } catch (_: Exception) {
                null
            }
            invalidateCache()
            if (newDocId != null) {
                cachePut(
                    tree,
                    toSegments.joinToString("/"),
                    Resolved(newDocId, source.isDir, source.mime, newName),
                )
            }
            reachability = Reachability(tree.uri.toString(), true)
            Wire.RESULT_OK
        } catch (_: SecurityException) {
            errorResult(Wire.ERROR_REVOKED)
        } catch (_: FileNotFoundException) {
            errorResult(Wire.ERROR_NOT_FOUND)
        } catch (_: Exception) {
            errorResult(Wire.ERROR_UNWRITABLE)
        }
    }

    /**
     * Deletes a document, or a directory after recursively deleting its children. Returns "ok"
     * or an error code; a failure while deleting any child stops and is reported honestly rather
     * than claiming partial success. Deletion is not transactional, so children deleted before a
     * later failure stay deleted.
     */
    @JvmStatic
    fun delete(path: String): String {
        val segments = parseSegments(path)
        if (segments == null || segments.isEmpty()) return errorResult(Wire.ERROR_INVALID_NAME)
        val tree = currentTree() ?: return errorResult(Wire.ERROR_REVOKED)
        val resolver = tree.ctx.contentResolver
        // Fresh cache so prechecks reflect live provider children, never stale resolved paths.
        invalidateCache()
        return try {
            val target = resolve(tree, segments) ?: return errorResult(Wire.ERROR_NOT_FOUND)
            val failure = deleteRecursive(tree, resolver, target)
            if (failure != null) {
                return errorResult(failure)
            }
            invalidateCache()
            reachability = Reachability(tree.uri.toString(), true)
            Wire.RESULT_OK
        } catch (_: SecurityException) {
            errorResult(Wire.ERROR_REVOKED)
        } catch (_: FileNotFoundException) {
            errorResult(Wire.ERROR_NOT_FOUND)
        } catch (_: Exception) {
            errorResult(Wire.ERROR_UNWRITABLE)
        }
    }

    /** Error code recorded by the last failed [readFile]. */
    @JvmStatic
    fun lastError(): String = lastErrorCode

    private data class Tree(val ctx: Context, val uri: Uri, val rootId: String)

    private data class Resolved(
        val docId: String,
        val isDir: Boolean,
        val mime: String?,
        val displayName: String?,
    )

    private data class Child(
        val docId: String,
        val name: String,
        val isDir: Boolean,
        val mime: String?,
        val size: Long,
        val modified: Long?,
    ) {
        fun toResolved(): Resolved = Resolved(docId, isDir, mime, name)
    }

    private sealed class StreamRead {
        class Ok(val bytes: ByteArray) : StreamRead()
        object TooLarge : StreamRead()
    }

    private fun prefs(context: Context) = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    private fun loadRoots(context: Context): RootState {
        val store = prefs(context)
        if (!store.contains(KEY_ROOTS)) {
            val legacy = store.getString(KEY_TREE_URI, null)
            if (!legacy.isNullOrEmpty()) {
                val migrated = RootState(
                    listOf(StoredRoot(legacy, resolveRootName(context, legacy))),
                    legacy,
                )
                persistRoots(context, migrated)
                store.edit().remove(KEY_TREE_URI).commit()
                return migrated
            }
            return RootState(emptyList(), null)
        }
        val roots = ArrayList<StoredRoot>()
        try {
            val array = JSONArray(store.getString(KEY_ROOTS, "[]") ?: "[]")
            for (index in 0 until array.length()) {
                val item = array.optJSONObject(index) ?: continue
                val uri = item.optString("uri", "").trim()
                if (uri.isEmpty() || roots.any { it.uri == uri }) continue
                val name = item.optString("name", "").trim().ifEmpty { fallbackRootName(uri) }
                roots.add(StoredRoot(uri, name))
            }
        } catch (_: Exception) {
            // Malformed persisted roots: fall back to an empty list rather than crashing.
        }
        val storedActive = store.getString(KEY_ACTIVE_ROOT, null)
        val active = if (storedActive != null && roots.any { it.uri == storedActive }) {
            storedActive
        } else {
            roots.firstOrNull()?.uri
        }
        return RootState(roots, active)
    }

    private fun persistRoots(context: Context, state: RootState) {
        val array = JSONArray()
        for (root in state.roots) {
            array.put(JSONObject().put("uri", root.uri).put("name", root.name))
        }
        val editor = prefs(context).edit()
            .putString(KEY_ROOTS, array.toString())
            .remove(KEY_TREE_URI)
        val active = state.activeUri
        if (active == null) {
            editor.remove(KEY_ACTIVE_ROOT)
        } else {
            editor.putString(KEY_ACTIVE_ROOT, active)
        }
        editor.commit()
    }

    private fun saveRoots(context: Context, state: RootState, bumpRevision: Boolean) {
        persistRoots(context, state)
        if (bumpRevision) {
            val store = prefs(context)
            val next = store.getLong(KEY_ROOTS_REVISION, 0L) + 1L
            store.edit().putLong(KEY_ROOTS_REVISION, next).commit()
        }
        reachability = null
        invalidateCache()
    }

    private fun resolveRootName(context: Context, uriString: String): String {
        return try {
            val uri = Uri.parse(uriString)
            if (!DocumentsContract.isTreeUri(uri)) return fallbackRootName(uriString)
            val rootId = DocumentsContract.getTreeDocumentId(uri)
            val docUri = DocumentsContract.buildDocumentUriUsingTree(uri, rootId)
            documentDisplayName(context.contentResolver, docUri)
                ?.trim()
                ?.takeIf { it.isNotEmpty() }
                ?: fallbackRootName(uriString)
        } catch (_: Exception) {
            fallbackRootName(uriString)
        }
    }

    private fun fallbackRootName(uriString: String): String {
        return try {
            val uri = Uri.parse(uriString)
            val docId = DocumentsContract.getTreeDocumentId(uri)
            val tail = docId.substringAfterLast(':').substringAfterLast('/')
            val decoded = Uri.decode(tail).trim()
            if (decoded.isNotEmpty()) decoded else uriString
        } catch (_: Exception) {
            uriString
        }
    }

    private fun authorized(context: Context, uri: Uri): Boolean {
        if (!DocumentsContract.isTreeUri(uri)) return false
        return context.contentResolver.persistedUriPermissions.any {
            it.uri == uri && it.isReadPermission && it.isWritePermission
        }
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
        val uriString = loadRoots(context).activeUri ?: return null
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

    /**
     * Shared child-listing query helper used by `listDir` and `findChild`. Optional columns
     * (size / last-modified, and even mime) are read via `getColumnIndex` with safe defaults so
     * providers that omit them do not fail the whole listing.
     */
    private fun queryChildren(tree: Tree, parentId: String): List<Child>? {
        val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(tree.uri, parentId)
        val projection = arrayOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
            DocumentsContract.Document.COLUMN_SIZE,
            DocumentsContract.Document.COLUMN_LAST_MODIFIED,
        )
        val cursor = tree.ctx.contentResolver
            .query(childrenUri, projection, null, null, null)
            ?: return null
        return cursor.use { cursor ->
            val idCol = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_DOCUMENT_ID)
            val nameCol = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
            val mimeCol = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_MIME_TYPE)
            val sizeCol = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_SIZE)
            val modifiedCol =
                cursor.getColumnIndex(DocumentsContract.Document.COLUMN_LAST_MODIFIED)
            val children = ArrayList<Child>()
            while (cursor.moveToNext()) {
                val docId = if (idCol >= 0 && !cursor.isNull(idCol)) {
                    cursor.getString(idCol)
                } else {
                    null
                }
                val name = if (nameCol >= 0 && !cursor.isNull(nameCol)) {
                    cursor.getString(nameCol)
                } else {
                    null
                }
                if (docId == null || name == null) continue
                val mime = if (mimeCol >= 0 && !cursor.isNull(mimeCol)) {
                    cursor.getString(mimeCol)
                } else {
                    null
                }
                val isDir = mime == DocumentsContract.Document.MIME_TYPE_DIR
                val size = if (!isDir && sizeCol >= 0 && !cursor.isNull(sizeCol)) {
                    cursor.getLong(sizeCol).coerceAtLeast(0L)
                } else {
                    0L
                }
                val modified = if (!isDir && modifiedCol >= 0 && !cursor.isNull(modifiedCol)) {
                    (cursor.getLong(modifiedCol) / 1000L).coerceAtLeast(0L)
                } else {
                    null
                }
                children.add(Child(docId, name, isDir, mime, size, modified))
            }
            children
        }
    }

    private fun findChild(
        tree: Tree,
        parentPath: String,
        parentId: String,
        name: String,
    ): Resolved? {
        val children = queryChildren(tree, parentId) ?: return null
        var match: Resolved? = null
        for (child in children) {
            val resolved = child.toResolved()
            cachePut(tree, childPath(parentPath, child.name), resolved)
            if (child.name == name) match = resolved
        }
        return match
    }

    private fun resolve(tree: Tree, segments: List<String>): Resolved? {
        var current = Resolved(tree.rootId, true, null, null)
        var path = ""
        for (segment in segments) {
            if (!current.isDir) return null
            val nextPath = childPath(path, segment)
            val cached = cacheGet(tree, nextPath)
            current = if (cached != null) {
                cached
            } else {
                findChild(tree, path, current.docId, segment) ?: return null
            }
            path = nextPath
        }
        return current
    }

    private fun childPath(parent: String, name: String): String =
        if (parent.isEmpty()) name else "$parent/$name"

    private fun cacheKey(tree: Tree, path: String): String = "${tree.uri}|$path"

    private fun cacheGet(tree: Tree, path: String): Resolved? =
        childCache[cacheKey(tree, path)]

    private fun cachePut(tree: Tree, path: String, resolved: Resolved) {
        if (childCache.size > 4096) childCache.clear()
        childCache[cacheKey(tree, path)] = resolved
    }

    private fun invalidateCache() {
        childCache.clear()
    }

    private fun invalidateAfterError() {
        invalidateCache()
        reachability = null
    }

    private fun errorResult(code: String): String {
        invalidateAfterError()
        return code
    }

    private fun errorJsonResult(code: String): ByteArray {
        invalidateAfterError()
        return errorJson(code)
    }

    private fun errorJsonAfterError(code: String): ByteArray {
        invalidateAfterError()
        return errorJson(code)
    }

    private fun failRead(code: String): ByteArray? {
        invalidateAfterError()
        lastErrorCode = code
        return null
    }

    /** Queries a document's actual display name, or null when the provider cannot report it. */
    private fun documentDisplayName(resolver: ContentResolver, uri: Uri): String? {
        return try {
            resolver.query(
                uri,
                arrayOf(DocumentsContract.Document.COLUMN_DISPLAY_NAME),
                null,
                null,
                null,
            )?.use { cursor ->
                if (!cursor.moveToFirst()) return@use null
                val col = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
                if (col < 0 || cursor.isNull(col)) null else cursor.getString(col)
            }
        } catch (_: Exception) {
            null
        }
    }

    private fun readBounded(stream: InputStream): StreamRead {
        val out = ByteArrayOutputStream()
        val buffer = ByteArray(64 * 1024)
        var total = 0
        while (true) {
            val read = stream.read(buffer)
            if (read < 0) break
            if (read == 0) continue
            total += read
            if (total > MAX_READ_BYTES) return StreamRead.TooLarge
            out.write(buffer, 0, read)
        }
        return StreamRead.Ok(out.toByteArray())
    }

    /**
     * Writes a newly created SAF document without truncating pre-existing content: opens "rw",
     * refuses a non-empty descriptor (statSize > 0), then writes from the start and flushes/syncs.
     * Only fresh temp/create documents are passed here; callers clean up their own new document on
     * failure while existing documents remain untouched.
     */
    private fun writeAndSync(
        resolver: ContentResolver,
        uri: Uri,
        bytes: ByteArray,
    ): Boolean {
        val pfd = try {
            resolver.openFileDescriptor(uri, "rw")
        } catch (_: Exception) {
            null
        } ?: return false
        return try {
            if (pfd.statSize > 0L) {
                false
            } else {
                FileOutputStream(pfd.fileDescriptor).use { out ->
                    out.write(bytes)
                    out.flush()
                    out.fd.sync()
                }
                true
            }
        } catch (_: Exception) {
            false
        } finally {
            try {
                pfd.close()
            } catch (_: Exception) {
                // Already closed with the stream; ignore.
            }
        }
    }

    /** Best-effort cleanup delete; returns whether the provider actually deleted the document. */
    private fun deleteDocument(resolver: ContentResolver, uri: Uri): Boolean {
        return try {
            DocumentsContract.deleteDocument(resolver, uri)
        } catch (_: Exception) {
            false
        }
    }

    private fun deleteRecursiveDocument(resolver: ContentResolver, uri: Uri): String? {
        return try {
            if (DocumentsContract.deleteDocument(resolver, uri)) null else Wire.ERROR_UNWRITABLE
        } catch (error: SecurityException) {
            throw error
        } catch (error: FileNotFoundException) {
            throw error
        } catch (_: Exception) {
            Wire.ERROR_UNWRITABLE
        }
    }

    private fun deleteRecursive(
        tree: Tree,
        resolver: ContentResolver,
        target: Resolved,
    ): String? {
        if (target.isDir) {
            val children = queryChildren(tree, target.docId) ?: return Wire.ERROR_UNREADABLE
            for (child in children) {
                val failure = deleteRecursive(tree, resolver, child.toResolved())
                if (failure != null) return failure
            }
        }
        val uri = DocumentsContract.buildDocumentUriUsingTree(tree.uri, target.docId)
        return deleteRecursiveDocument(resolver, uri)
    }

    // ------------------------------------------------------------------------------------
    // Theme JSON import/export (ticket 07): ACTION_OPEN_DOCUMENT / ACTION_CREATE_DOCUMENT.
    // No storage permissions are requested; single-document URI grants only.
    // ------------------------------------------------------------------------------------

    /** Launches ACTION_OPEN_DOCUMENT for a theme JSON file. */
    @Suppress("DEPRECATION")
    @JvmStatic
    fun openThemeFile(): String {
        val activity = activityRef ?: return Wire.THEME_FILE_PICK_UNAVAILABLE
        synchronized(themeLock) {
            themeOpenToken += 1
            themeOpenStatus = Wire.THEME_FILE_STATUS_NONE
            themeOpenBytes = null
        }
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = MIME_JSON
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        return try {
            activity.startActivityForResult(intent, REQUEST_THEME_OPEN)
            synchronized(themeLock) {
                themeOpenStatus = Wire.THEME_FILE_STATUS_PENDING
            }
            Wire.THEME_FILE_PICK_OK
        } catch (_: Exception) {
            synchronized(themeLock) {
                themeOpenStatus = Wire.THEME_FILE_STATUS_NONE
                themeOpenBytes = null
            }
            Wire.THEME_FILE_PICK_FAILED
        }
    }

    /** Handles the ACTION_OPEN_DOCUMENT result: reads bytes bounded to 64 KiB. */
    fun onThemeFileOpened(activity: Activity, resultCode: Int, data: Intent?) {
        val token = synchronized(themeLock) { themeOpenToken }
        val uri = data?.data
        if (resultCode != Activity.RESULT_OK || uri == null) {
            synchronized(themeLock) {
                if (themeOpenToken == token) {
                    themeOpenStatus = Wire.THEME_FILE_STATUS_CANCELLED
                    themeOpenBytes = null
                }
            }
            return
        }
        val outcome = readThemeFile(activity.applicationContext.contentResolver, uri)
        synchronized(themeLock) {
            if (themeOpenToken != token) return
            when (outcome) {
                is ThemeFileRead.Ok -> {
                    themeOpenStatus = Wire.THEME_FILE_STATUS_PICKED
                    themeOpenBytes = outcome.bytes
                }
                ThemeFileRead.TooLarge -> {
                    themeOpenStatus = Wire.THEME_FILE_STATUS_TOO_LARGE
                    themeOpenBytes = null
                }
                ThemeFileRead.Failed -> {
                    themeOpenStatus = Wire.THEME_FILE_STATUS_READ_ERROR
                    themeOpenBytes = null
                }
            }
        }
    }

    /** One-shot status of the open flow; picked bytes stay until takeThemeOpenBytes. */
    @JvmStatic
    fun takeThemeOpenStatus(): String = synchronized(themeLock) {
        val status = themeOpenStatus
        if (status != Wire.THEME_FILE_STATUS_NONE &&
            status != Wire.THEME_FILE_STATUS_PENDING &&
            status != Wire.THEME_FILE_STATUS_PICKED
        ) {
            themeOpenStatus = Wire.THEME_FILE_STATUS_NONE
            themeOpenBytes = null
        }
        status
    }

    /** Consumes the picked theme file bytes and resets the one-shot open result. */
    @JvmStatic
    fun takeThemeOpenBytes(): ByteArray? = synchronized(themeLock) {
        val bytes = themeOpenBytes
        themeOpenStatus = Wire.THEME_FILE_STATUS_NONE
        themeOpenBytes = null
        bytes
    }

    /** Launches ACTION_CREATE_DOCUMENT with a suggested filename and pending theme bytes. */
    @Suppress("DEPRECATION")
    @JvmStatic
    fun saveThemeFile(suggestedName: String, bytes: ByteArray): String {
        val activity = activityRef ?: return Wire.THEME_FILE_PICK_UNAVAILABLE
        synchronized(themeLock) {
            themeSaveToken += 1
            themeSaveBytes = bytes.copyOf()
            themeSaveStatus = Wire.THEME_FILE_STATUS_NONE
        }
        val title = suggestedName.ifBlank { "amarkdown-theme.json" }
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = MIME_JSON
            putExtra(Intent.EXTRA_TITLE, title)
            addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
        }
        return try {
            activity.startActivityForResult(intent, REQUEST_THEME_SAVE)
            synchronized(themeLock) {
                themeSaveStatus = Wire.THEME_FILE_STATUS_PENDING
            }
            Wire.THEME_FILE_PICK_OK
        } catch (_: Exception) {
            synchronized(themeLock) {
                themeSaveStatus = Wire.THEME_FILE_STATUS_NONE
                themeSaveBytes = null
            }
            Wire.THEME_FILE_PICK_FAILED
        }
    }

    /** Handles the ACTION_CREATE_DOCUMENT result: writes bytes and gives one-shot status. */
    fun onThemeFileSaved(activity: Activity, resultCode: Int, data: Intent?) {
        val token = synchronized(themeLock) { themeSaveToken }
        val uri = data?.data
        if (resultCode != Activity.RESULT_OK || uri == null) {
            synchronized(themeLock) {
                if (themeSaveToken == token) {
                    themeSaveStatus = Wire.THEME_FILE_STATUS_CANCELLED
                    themeSaveBytes = null
                }
            }
            return
        }
        val bytes = synchronized(themeLock) {
            if (themeSaveToken != token) return
            themeSaveBytes
        }
        if (bytes == null) {
            synchronized(themeLock) {
                if (themeSaveToken == token) {
                    themeSaveStatus = Wire.THEME_FILE_STATUS_WRITE_ERROR
                }
            }
            return
        }
        val resolver = activity.applicationContext.contentResolver
        val written = writeAndSync(resolver, uri, bytes)
        if (!written) {
            // Best-effort cleanup of the freshly-created partial document; existing files and
            // documents outside this create-document URI are never touched.
            deleteDocument(resolver, uri)
        }
        synchronized(themeLock) {
            if (themeSaveToken != token) return
            themeSaveBytes = null
            themeSaveStatus = if (written) {
                Wire.THEME_FILE_STATUS_SAVED
            } else {
                Wire.THEME_FILE_STATUS_WRITE_ERROR
            }
        }
    }

    /** One-shot status of the save flow; terminal statuses clear after being read. */
    @JvmStatic
    fun takeThemeSaveStatus(): String = synchronized(themeLock) {
        val status = themeSaveStatus
        if (status != Wire.THEME_FILE_STATUS_NONE &&
            status != Wire.THEME_FILE_STATUS_PENDING
        ) {
            themeSaveBytes = null
            themeSaveStatus = Wire.THEME_FILE_STATUS_NONE
        }
        status
    }

    private fun readThemeFile(resolver: ContentResolver, uri: Uri): ThemeFileRead {
        return try {
            val input = resolver.openInputStream(uri) ?: return ThemeFileRead.Failed
            input.use { stream ->
                val out = ByteArrayOutputStream()
                val buffer = ByteArray(8 * 1024)
                var total = 0
                while (true) {
                    val read = stream.read(buffer)
                    if (read < 0) break
                    if (read == 0) continue
                    total += read
                    if (total > MAX_THEME_FILE_BYTES) return ThemeFileRead.TooLarge
                    out.write(buffer, 0, read)
                }
                ThemeFileRead.Ok(out.toByteArray())
            }
        } catch (_: Exception) {
            ThemeFileRead.Failed
        }
    }

    private fun errorJsonString(code: String): String =
        JSONObject().put("ok", false).put("error", code).toString()

    private fun errorJson(code: String): ByteArray =
        errorJsonString(code).toByteArray(Charsets.UTF_8)
}
