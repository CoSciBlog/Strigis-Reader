package io.github.cosciblog.strigisreader

import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.os.PersistableBundle
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executors
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

internal object CloudPlatform {
    private const val alias = "strigis.cloud.v1"

    @Synchronized
    fun vault(seal: Boolean, data: String): String {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        val key = store.getKey(alias, null) as? SecretKey ?: run {
            require(seal)
            val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
            generator.init(KeyGenParameterSpec.Builder(alias,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256).build())
            generator.generateKey()
        }
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        if (seal) {
            cipher.init(Cipher.ENCRYPT_MODE, key)
            require(cipher.iv.size == 12)
            return Base64.encodeToString(cipher.iv + cipher.doFinal(data.toByteArray()), Base64.NO_WRAP)
        }
        val bytes = Base64.decode(data, Base64.NO_WRAP)
        require(bytes.size >= 28)
        cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(128, bytes, 0, 12))
        return String(cipher.doFinal(bytes, 12, bytes.size - 12), Charsets.UTF_8)
    }

    fun network(context: Context): String {
        val mgr = context.getSystemService(ConnectivityManager::class.java)
        val caps = mgr.getNetworkCapabilities(mgr.activeNetwork) ?: return "offline"
        return when {
            caps.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR) -> "mobile"
            caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) -> "wifi"
            caps.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET) -> "wired"
            else -> "mobile"
        }
    }

    fun schedule(context: Context, path: String, id: String, minutes: Int, wifi: Boolean): Boolean {
        val scheduler = context.getSystemService(JobScheduler::class.java)
        val jobId = id.hashCode() and Int.MAX_VALUE
        val existing = scheduler.getPendingJob(jobId)
        if (existing != null && existing.extras.getString("id") != id) return false
        if (minutes == 0) {
            scheduler.cancel(jobId)
            return true
        }
        if (existing != null && existing.intervalMillis == minutes * 60_000L &&
            existing.extras.getString("path") == path && existing.extras.getBoolean("wifi") == wifi) return true
        val extras = PersistableBundle().apply {
            putString("id", id)
            putString("path", path)
            putBoolean("wifi", wifi)
        }
        val job = JobInfo.Builder(jobId, ComponentName(context, CloudJob::class.java))
            .setPeriodic(minutes * 60_000L)
            .setRequiredNetworkType(if (wifi) JobInfo.NETWORK_TYPE_UNMETERED else JobInfo.NETWORK_TYPE_ANY)
            .setExtras(extras)
            .build()
        return scheduler.schedule(job) == JobScheduler.RESULT_SUCCESS
    }
}

class CloudJob : JobService() {
    private val worker = Executors.newSingleThreadExecutor()
    private val running = ConcurrentHashMap.newKeySet<Int>()
    @Volatile private var active: Int? = null
    private external fun doSync(path: String, id: String, network: String): Boolean
    private external fun stopSync()

    @Suppress("unused")
    fun unlock(blob: String): String = runCatching { CloudPlatform.vault(false, blob) }.getOrDefault("")

    override fun onStartJob(params: JobParameters): Boolean {
        val id = params.extras.getString("id") ?: return false
        val path = params.extras.getString("path") ?: return false
        running.add(params.jobId)
        worker.execute {
            if (running.contains(params.jobId)) {
                active = params.jobId
                val retry = runCatching {
                    System.loadLibrary("strigis_reader_lib")
                    doSync(path, id, CloudPlatform.network(this))
                }.getOrDefault(true)
                active = null
                if (running.remove(params.jobId)) jobFinished(params, retry)
            }
        }
        return true
    }

    override fun onStopJob(params: JobParameters): Boolean {
        if (running.remove(params.jobId) && active == params.jobId) runCatching { stopSync() }
        return true
    }

    override fun onDestroy() {
        worker.shutdown()
        super.onDestroy()
    }
}
