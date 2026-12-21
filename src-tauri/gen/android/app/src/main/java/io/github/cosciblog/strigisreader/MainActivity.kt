package io.github.cosciblog.strigisreader

import android.os.Bundle
import android.view.KeyEvent
import android.view.accessibility.AccessibilityManager
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  var readerKey: ((Boolean) -> Unit)? = null

  override fun dispatchKeyEvent(event: KeyEvent): Boolean {
    val handler = readerKey
    val up = event.keyCode == KeyEvent.KEYCODE_VOLUME_UP
    if (handler != null && (up || event.keyCode == KeyEvent.KEYCODE_VOLUME_DOWN) &&
      hasWindowFocus() && event.hasNoModifiers() &&
      !getSystemService(AccessibilityManager::class.java).isEnabled) {
      if (event.action == KeyEvent.ACTION_DOWN && event.repeatCount == 0) handler(up)
      return true
    }
    return super.dispatchKeyEvent(event)
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }
}
