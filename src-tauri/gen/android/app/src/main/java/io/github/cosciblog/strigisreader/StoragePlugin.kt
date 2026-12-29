package io.github.cosciblog.strigisreader

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin
import java.io.FileNotFoundException
import java.util.concurrent.Executors

@TauriPlugin(permissions = [
    Permission(alias = "lan", strings = ["android.permission.ACCESS_LOCAL_NETWORK"])
])
class StoragePlugin(private val activity: Activity) : Plugin(activity) {
    private val worker = Executors.newSingleThreadExecutor()
    private val resolver get() = activity.contentResolver
    private val installer = UpdateInstaller(activity)

    @Command
    fun installUpdate(invoke: Invoke) = startUpdate(invoke, true)

    @ActivityCallback
    fun installAccess(invoke: Invoke, @Suppress("UNUSED_PARAMETER") result: ActivityResult) {
        // Settings does not reliably return RESULT_OK. Inspect the grant itself.
        startUpdate(invoke, false)
    }

    private fun startUpdate(invoke: Invoke, requestAccess: Boolean) {
        worker.execute {
            try {
                if (!installer.compatible(invoke.getArgs().getString("version"))) {
                    invoke.resolveObject("incompatible")
                    return@execute
                }
                activity.runOnUiThread {
                    try {
                        when {
                            installer.allowed() -> {
                                installer.open()
                                invoke.resolveObject("opened")
                            }
                            requestAccess -> startActivityForResult(invoke, installer.permissionIntent(), "installAccess")
                            else -> invoke.resolveObject("denied")
                        }
                    } catch (_: Exception) {
                        invoke.reject("installer")
                    }
                }
            } catch (_: Exception) {
                invoke.reject("installer")
            }
        }
    }

    @Command
    fun localAccess(invoke: Invoke) {
        if (android.os.Build.VERSION.SDK_INT < 37) {
            invoke.resolveObject(true)
        } else {
            requestPermissionForAlias("lan", invoke, "lanResult")
        }
    }

    @PermissionCallback
    fun lanResult(invoke: Invoke) {
        invoke.resolveObject(activity.checkSelfPermission("android.permission.ACCESS_LOCAL_NETWORK") ==
            android.content.pm.PackageManager.PERMISSION_GRANTED)
    }

    @Command
    fun systemVersion(invoke: Invoke) {
        invoke.resolveObject(android.os.Build.VERSION.RELEASE)
    }

    @Command
    fun webviewVersion(invoke: Invoke) {
        invoke.resolveObject(android.webkit.WebView.getCurrentWebViewPackage()?.versionName ?: "")
    }

    @Command
    fun driveLogin(invoke: Invoke) {
        try {
            val url = invoke.getArgs().getString("url")
            require(url == "https://microsoft.com/devicelogin" ||
                url.startsWith("https://www.dropbox.com/oauth2/authorize?"))
            activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
            invoke.resolveObject(true)
        } catch (_: Exception) {
            invoke.reject("access")
        }
    }

    @Command
    fun projectLink(invoke: Invoke) {
        try {
            val url = invoke.getArgs().getString("url")
            val base = "https://github.com/CoSciBlog/Strigis-Reader"
            require(url in listOf(base, "$base/tree/HEAD/docs", "$base/issues", "$base/releases"))
            activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
            invoke.resolveObject(true)
        } catch (_: Exception) {
            invoke.reject("access")
        }
    }

    @Command
    fun vault(invoke: Invoke) {
        worker.execute {
            try {
                val args = invoke.getArgs()
                invoke.resolveObject(CloudPlatform.vault(args.getBoolean("seal"), args.getString("data")))
            } catch (_: Exception) {
                invoke.reject("vault")
            }
        }
    }

    @Command
    fun freeBytes(invoke: Invoke) {
        try {
            invoke.resolveObject(android.os.StatFs(invoke.getArgs().getString("path")).availableBytes)
        } catch (_: Exception) {
            invoke.reject("storage")
        }
    }

    @Command
    fun cloudNetwork(invoke: Invoke) {
        invoke.resolveObject(CloudPlatform.network(activity))
    }

    @Command
    fun cloudSchedule(invoke: Invoke) {
        try {
            val args = invoke.getArgs()
            invoke.resolveObject(CloudPlatform.schedule(activity, args.getString("path"), args.getString("id"),
                args.getInt("minutes"), args.getBoolean("wifi")))
        } catch (_: Exception) {
            invoke.reject("schedule")
        }
    }

    @Command
    fun shareCache(invoke: Invoke) {
        invoke.resolveObject(activity.cacheDir.absolutePath)
    }

    @Command
    fun shareStatistics(invoke: Invoke) {
        try {
            val name = invoke.getArgs().getString("name")
            require(Regex("strigis-[a-f0-9-]{36}[.]jpg").matches(name))
            val image = java.io.File(activity.cacheDir, "statistics-cards/$name")
            require(image.isFile)
            val uri = androidx.core.content.FileProvider.getUriForFile(
                activity, "${activity.packageName}.fileprovider", image
            )
            val send = Intent(Intent.ACTION_SEND).apply {
                type = "image/jpeg"
                putExtra(Intent.EXTRA_STREAM, uri)
                clipData = android.content.ClipData.newRawUri("Strigis Reader", uri)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            activity.startActivity(Intent.createChooser(send, null))
            invoke.resolveObject(true)
        } catch (_: Exception) {
            invoke.reject("share")
        }
    }

    @Command
    fun create(invoke: Invoke) {
        val args = invoke.getArgs()
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = when (args.getString("extension")) {
                "strigis" -> "application/octet-stream"
                "zip" -> "application/zip"
                "apk" -> "application/vnd.android.package-archive"
                "jpg" -> "image/jpeg"
                "csv" -> "text/csv"
                "json" -> "application/json"
                "log" -> "text/plain"
                else -> "text/markdown"
            }
            putExtra(Intent.EXTRA_TITLE, args.getString("name"))
        }
        startActivityForResult(invoke, intent, "created")
    }

    @ActivityCallback
    fun created(invoke: Invoke, result: ActivityResult) {
        val uri = result.data?.data
        if (result.resultCode != Activity.RESULT_OK || uri == null) {
            invoke.resolveObject(-1)
            return
        }
        worker.execute {
            try {
                require(uri.scheme == "content")
                val descriptor = resolver.openFileDescriptor(uri, "wt") ?: error("provider")
                invoke.resolveObject(descriptor.detachFd())
            } catch (_: Exception) {
                invoke.reject("permission")
            }
        }
    }

    @Command
    fun pick(invoke: Invoke) {
        val mode = invoke.getArgs().getString("mode")
        val intent = if (mode == "folder") {
            Intent(Intent.ACTION_OPEN_DOCUMENT_TREE)
        } else {
            Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                addCategory(Intent.CATEGORY_OPENABLE)
                type = "*/*"
                putExtra(Intent.EXTRA_ALLOW_MULTIPLE, mode == "files")
            }
        }
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
        startActivityForResult(invoke, intent, "picked")
    }

    @ActivityCallback
    fun picked(invoke: Invoke, result: ActivityResult) {
        val intent = result.data
        if (result.resultCode != Activity.RESULT_OK || intent == null) {
            invoke.resolveObject(emptyList<String>())
            return
        }
        try {
            val uris = mutableSetOf<Uri>()
            intent.data?.let { uris.add(it) }
            intent.clipData?.let { clip ->
                for (i in 0 until clip.itemCount) uris.add(clip.getItemAt(i).uri)
            }
            for (uri in uris) {
                require(uri.scheme == "content")
                if (invoke.getArgs().getString("mode") !in listOf("cover","backup")) {
                    resolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
            }
            invoke.resolveObject(uris.map { it.toString() })
        } catch (_: Exception) {
            invoke.reject("permission")
        }
    }

    @Command
    fun label(invoke: Invoke) {
        worker.execute {
            try {
                val uri = Uri.parse(invoke.getArgs().getString("uri"))
                val root = if (DocumentsContract.isDocumentUri(activity, uri)) uri
                    else DocumentsContract.buildDocumentUriUsingTree(uri, DocumentsContract.getTreeDocumentId(uri))
                resolver.query(root, arrayOf(Document.COLUMN_DISPLAY_NAME), null, null, null).use {
                    if (it != null && it.moveToFirst()) invoke.resolveObject(it.getString(0))
                    else invoke.reject("provider")
                }
            } catch (_: Exception) {
                invoke.reject("permission")
            }
        }
    }

    @Command
    fun entries(invoke: Invoke) {
        worker.execute {
            try {
                val args = invoke.getArgs()
                val uri = Uri.parse(args.getString("uri"))
                val directory = args.getBoolean("directory")
                val queryUri = if (directory) {
                    val id = if (DocumentsContract.isDocumentUri(activity, uri))
                        DocumentsContract.getDocumentId(uri) else DocumentsContract.getTreeDocumentId(uri)
                    DocumentsContract.buildChildDocumentsUriUsingTree(uri, id)
                } else uri
                val fields = arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME,
                    Document.COLUMN_MIME_TYPE, Document.COLUMN_SIZE, Document.COLUMN_LAST_MODIFIED)
                val entries = mutableListOf<Map<String, Any>>()
                val cursor = resolver.query(queryUri, fields, null, null, null) ?: error("provider")
                cursor.use {
                    while (it.moveToNext()) {
                        val child = if (directory) DocumentsContract.buildDocumentUriUsingTree(uri, it.getString(0)) else uri
                        entries.add(mapOf(
                            "locator" to child.toString(), "name" to (it.getString(1) ?: ""),
                            "directory" to (it.getString(2) == Document.MIME_TYPE_DIR),
                            "size" to (if (it.isNull(3)) -1L else it.getLong(3)),
                            "stamp" to (if (it.isNull(4)) 0L else it.getLong(4))
                        ))
                    }
                    if (it.extras.getBoolean(DocumentsContract.EXTRA_LOADING)) error("loading")
                }
                invoke.resolveObject(entries)
            } catch (_: FileNotFoundException) {
                if (invoke.getArgs().getBoolean("directory")) invoke.reject("provider")
                else invoke.resolveObject(emptyList<String>())
            } catch (_: Exception) {
                invoke.reject("permission")
            }
        }
    }

    @Command
    fun read(invoke: Invoke) {
        worker.execute {
            try {
                val uri = Uri.parse(invoke.getArgs().getString("uri"))
                require(uri.scheme == "content")
                val descriptor = resolver.openFileDescriptor(uri, "r") ?: error("provider")
                invoke.resolveObject(descriptor.detachFd())
            } catch (_: FileNotFoundException) {
                invoke.resolveObject(-1)
            } catch (_: Exception) {
                invoke.reject("permission")
            }
        }
    }
}
