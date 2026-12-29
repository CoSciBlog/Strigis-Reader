package io.github.cosciblog.strigisreader

import android.app.Activity
import android.content.Intent
import android.content.pm.PackageInfo
import android.content.pm.PackageManager
import android.net.Uri
import android.provider.Settings
import androidx.core.content.FileProvider
import java.io.File

internal data class UpdateIdentity(
    val name: String,
    val version: String?,
    val code: Long,
    val signers: Set<String>
) {
    fun accepts(candidate: UpdateIdentity, expected: String): Boolean =
        candidate.name == name && candidate.version == expected && expected.isNotBlank() &&
            candidate.code > code && signers.isNotEmpty() && candidate.signers == signers
}

private fun PackageInfo.identity() = UpdateIdentity(
    packageName, versionName, longVersionCode,
    signingInfo?.apkContentsSigners?.map { it.toCharsString() }?.toSet().orEmpty()
)

internal class UpdateInstaller(private val activity: Activity) {
    private val manager get() = activity.packageManager
    private val apk get() = File(activity.cacheDir, "strigis-update.apk")

    // Archive parsing and certificate collection run on the storage worker.
    @Suppress("DEPRECATION")
    fun compatible(version: String): Boolean {
        val flags = PackageManager.GET_SIGNING_CERTIFICATES
        val installed = manager.getPackageInfo(activity.packageName, flags)
        val candidate = manager.getPackageArchiveInfo(apk.absolutePath, flags) ?: return false
        return installed.identity().accepts(candidate.identity(), version)
    }

    fun allowed() = manager.canRequestPackageInstalls()

    fun permissionIntent() = Intent(
        Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.fromParts("package", activity.packageName, null)
    )

    fun open() {
        val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.fileprovider", apk)
        activity.startActivity(Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, "application/vnd.android.package-archive")
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        })
    }
}
