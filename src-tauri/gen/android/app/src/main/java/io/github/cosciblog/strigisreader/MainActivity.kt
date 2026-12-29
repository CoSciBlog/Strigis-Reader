package io.github.cosciblog.strigisreader

import android.graphics.Insets
import android.os.Bundle
import android.view.KeyEvent
import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.accessibility.AccessibilityManager
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  private val volumeKeys = ReaderVolumeKeys()
  private var readerView: WebView? = null
  private var originalBarsBehavior: Int? = null
  private var menuInsets = false
  private var lastMenuInsets: Insets? = null
  private val bars = WindowInsets.Type.statusBars() or WindowInsets.Type.navigationBars()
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

  // The window lives longer than a reader session, including native pickers.
  fun applyFullscreen(enabled: Boolean, reserveMenus: Boolean) {
    val controller = window.insetsController ?: error("No window insets controller")
    if (menuInsets != reserveMenus) {
      menuInsets = reserveMenus
      lastMenuInsets = null
      findViewById<View>(android.R.id.content).requestApplyInsets()
    }
    if (enabled) {
      if (originalBarsBehavior == null) originalBarsBehavior = controller.systemBarsBehavior
      controller.systemBarsBehavior = WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
      controller.hide(bars)
    } else {
      originalBarsBehavior?.let { controller.systemBarsBehavior = it }
      if (originalBarsBehavior != null || menuInsets) controller.show(bars)
      originalBarsBehavior = null
    }
  }

  override fun onWindowFocusChanged(hasFocus: Boolean) {
    super.onWindowFocusChanged(hasFocus)
    if (hasFocus) {
      if (originalBarsBehavior != null) window.insetsController?.hide(bars)
      else if (menuInsets) window.insetsController?.show(bars)
    }
  }

  // Keep the WebView at the same size during menu toggles. Only the reader
  // controls need the extra space beyond the cutout already handled natively.
  private fun publishMenuInsets(insets: WindowInsets, cutout: Insets) {
    val webView = readerView ?: return
    val safe = insets.getInsetsIgnoringVisibility(bars or WindowInsets.Type.displayCutout())
    val extra = Insets.subtract(safe, cutout)
    if (extra == lastMenuInsets) return
    lastMenuInsets = extra
    webView.evaluateJavascript("""
      (() => {
        const style = document.documentElement.style;
        const edges = {top:${extra.top}, right:${extra.right}, bottom:${extra.bottom}, left:${extra.left}};
        for (const [edge, pixels] of Object.entries(edges))
          style.setProperty('--android-' + edge, pixels / window.devicePixelRatio + 'px');
      })()
    """.trimIndent(), null)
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
    // Older WebViews expose the cutout but not the three-button bar to CSS.
    // Pass only the remaining insets on to the WebView, including the keyboard.
    val content = findViewById<View>(android.R.id.content)
    content.setOnApplyWindowInsetsListener { view, insets ->
      val safe = insets.getInsets(bars or WindowInsets.Type.displayCutout())
      val padding = if (menuInsets) {
        val cutout = insets.getInsets(WindowInsets.Type.displayCutout())
        publishMenuInsets(insets, cutout)
        cutout
      } else safe
      view.setPadding(padding.left, padding.top, padding.right, padding.bottom)
      insets.inset(safe.left, safe.top, safe.right, safe.bottom)
    }
    content.requestApplyInsets()
  }
}
