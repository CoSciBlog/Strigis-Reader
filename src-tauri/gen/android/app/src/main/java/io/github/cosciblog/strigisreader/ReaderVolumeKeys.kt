package io.github.cosciblog.strigisreader

import android.view.KeyEvent

/** Match repeats and releases to the owner of the initial press. */
internal class ReaderVolumeKeys {
    private val held = mutableSetOf<Int>()

    fun dispatch(
        code: Int, action: Int, repeat: Int,
        available: Boolean, touchExploration: Boolean,
        press: (Boolean) -> Unit
    ): Boolean {
        if (code != KeyEvent.KEYCODE_VOLUME_UP && code != KeyEvent.KEYCODE_VOLUME_DOWN) return false
        if (action == KeyEvent.ACTION_UP) return held.remove(code)
        if (action != KeyEvent.ACTION_DOWN) return false
        if (repeat > 0) return code in held
        held.remove(code)
        if (!available || touchExploration) return false
        held.add(code)
        press(code == KeyEvent.KEYCODE_VOLUME_UP)
        return true
    }
}
