package io.github.cosciblog.strigisreader

import android.app.Activity
import android.content.pm.ActivityInfo
import android.os.BatteryManager
import android.os.Handler
import android.os.Looper
import android.speech.tts.TextToSpeech
import android.speech.tts.UtteranceProgressListener
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.webkit.WebView
import androidx.appcompat.app.AppCompatActivity
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin

@TauriPlugin
class ReadingPlugin(activity: Activity) : Plugin(activity) {
    private val host = activity as MainActivity
    private val main = Handler(Looper.getMainLooper())
    private var web: WebView? = null
    private var speech: TextToSpeech? = null
    private var pending: Invoke? = null
    private var sequence = 0
    private var originalOrientation: Int? = null
    private var originalAwake = false
    private var originalBars = 0
    private var originalBehavior = 0
    private val bars = WindowInsets.Type.systemBars()
    private val keep = WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON

    override fun load(webView: WebView) { web = webView }

    private fun resetScreen() {
        host.readerKey = null
        val orientation = originalOrientation ?: return
        val window = host.window
        if (!originalAwake) window.clearFlags(keep)
        window.insetsController?.apply {
            show(originalBars)
            systemBarsBehavior = originalBehavior
        }
        host.requestedOrientation = orientation
        originalOrientation = null
    }

    @Command
    fun screen(invoke: Invoke) {
        host.runOnUiThread {
            try {
                val args = invoke.getArgs()
                val options = args.getJSONObject("options")
                val window = host.window
                if (!args.getBoolean("active")) {
                    resetScreen()
                    stop()
                } else {
                    if (originalOrientation == null) {
                        originalOrientation = host.requestedOrientation
                        originalAwake = window.attributes.flags and keep != 0
                        originalBehavior = window.insetsController?.systemBarsBehavior ?: 0
                        val insets = window.decorView.rootWindowInsets
                        originalBars = 0
                        for (type in listOf(WindowInsets.Type.statusBars(), WindowInsets.Type.navigationBars())) {
                            if (insets?.isVisible(type) != false) originalBars = originalBars or type
                        }
                    }
                    val orientation = when (options.getString("orientation")) {
                        "portrait" -> ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT
                        "landscape" -> ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
                        else -> originalOrientation!!
                    }
                    if (host.requestedOrientation != orientation) host.requestedOrientation = orientation
                    if (options.getBoolean("awake") || originalAwake) window.addFlags(keep)
                    else window.clearFlags(keep)
                    window.insetsController?.apply {
                        if (options.getBoolean("full")) {
                            systemBarsBehavior = WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
                            hide(bars)
                        } else {
                            show(originalBars)
                            systemBarsBehavior = originalBehavior
                        }
                    }
                    host.readerKey = if (options.getBoolean("volume")) { up ->
                        val key = if (up) "volumeUp" else "volumeDown"
                        web?.evaluateJavascript("window.dispatchEvent(new Event('$key'))", null)
                    } else null
                }
                val level = host.getSystemService(BatteryManager::class.java)
                    .getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY)
                invoke.resolveObject(if (level in 0..100) mapOf("battery" to level) else emptyMap<String,Int>())
            } catch (_: Exception) {
                resetScreen()
                invoke.reject("device")
            }
        }
    }

    private fun localVoices() = speech?.voices.orEmpty().filter {
        !it.isNetworkConnectionRequired &&
            it.features?.contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED) != true
    }

    private fun finish(id: String?, ok: Boolean) {
        main.post {
            if (id == sequence.toString()) {
                val call = pending
                pending = null
                if (ok) call?.resolve() else call?.reject("speech")
            }
        }
    }

    private val listener = object : UtteranceProgressListener() {
        override fun onStart(id: String?) {}
        override fun onDone(id: String?) = finish(id, true)
        @Deprecated("Compatibility callback")
        override fun onError(id: String?) = finish(id, false)
        override fun onError(id: String?, code: Int) = finish(id, false)
        override fun onStop(id: String?, interrupted: Boolean) = finish(id, false)
    }

    private val waiting = mutableListOf<Invoke>()
    private fun list(call: Invoke) {
        try {
            call.resolveObject(localVoices().map {
                mapOf("id" to it.name, "name" to it.name, "language" to it.locale.toLanguageTag())
            })
        } catch (_: Exception) { call.reject("speech") }
    }

    @Command
    fun voices(invoke: Invoke) {
        host.runOnUiThread {
            if (waiting.isNotEmpty()) waiting.add(invoke)
            else if (speech != null) list(invoke)
            else {
                waiting.add(invoke)
                try {
                    speech = TextToSpeech(host.applicationContext) { status ->
                        main.post {
                            if (status == TextToSpeech.SUCCESS) speech?.setOnUtteranceProgressListener(listener)
                            else {
                                speech?.shutdown()
                                speech = null
                            }
                            waiting.forEach { list(it) }
                            waiting.clear()
                        }
                    }
                } catch (_: Exception) {
                    waiting.clear()
                    invoke.reject("speech")
                }
            }
        }
    }

    private fun stop() {
        sequence++
        pending?.reject("stopped")
        pending = null
        speech?.stop()
    }

    @Command
    fun silence(invoke: Invoke) {
        host.runOnUiThread { stop(); invoke.resolve() }
    }

    @Command
    fun speak(invoke: Invoke) {
        host.runOnUiThread {
            stop()
            try {
                val args = invoke.getArgs()
                val engine = requireNotNull(speech)
                val voice = localVoices().first { it.name == args.getString("voice") }
                require(engine.setVoice(voice) == TextToSpeech.SUCCESS && engine.voice == voice)
                require(engine.setPitch(args.getDouble("pitch").toFloat()) == TextToSpeech.SUCCESS)
                require(engine.setSpeechRate(args.getDouble("rate").toFloat()) == TextToSpeech.SUCCESS)
                pending = invoke
                require(engine.speak(args.getString("text"), TextToSpeech.QUEUE_FLUSH, null,
                    sequence.toString()) == TextToSpeech.SUCCESS)
            } catch (_: Exception) {
                pending = null
                invoke.reject("speech")
            }
        }
    }

    override fun onPause(activity: AppCompatActivity) {
        stop()
        resetScreen()
    }

    override fun onDestroy(activity: AppCompatActivity) {
        stop()
        resetScreen()
        speech?.shutdown()
        speech = null
        web = null
    }
}
