package io.github.cosciblog.strigisreader

import android.os.Bundle
import android.view.KeyEvent
import android.view.accessibility.AccessibilityManager
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  private val volumeKeys = ReaderVolumeKeys()
  private var readerView: WebView? = null
  var readerKeysEnabled = false
  val touchExploration: Boolean
    get() = getSystemService(AccessibilityManager::class.java).isTouchExplorationEnabled

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    readerView = webView
  }

  override fun onResume() {
    super.onResume()
    // A native dialog can pause the Activity without a document visibility change.
    readerView?.evaluateJavascript("window.dispatchEvent(new Event('readerResume'))", null)
  }

  override fun dispatchKeyEvent(event: KeyEvent): Boolean {
    val view = readerView ?: return super.dispatchKeyEvent(event)
    if (event.keyCode != KeyEvent.KEYCODE_VOLUME_UP && event.keyCode != KeyEvent.KEYCODE_VOLUME_DOWN)
      return super.dispatchKeyEvent(event)
    val handled = volumeKeys.dispatch(
      event.keyCode, event.action, event.repeatCount,
      readerKeysEnabled && hasWindowFocus() && view.isAttachedToWindow && event.hasNoModifiers(),
      touchExploration
    ) { up ->
      val key = if (up) "volumeUp" else "volumeDown"
      view.evaluateJavascript("window.dispatchEvent(new Event('$key'))", null)
    }
    return handled || super.dispatchKeyEvent(event)
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }
}
