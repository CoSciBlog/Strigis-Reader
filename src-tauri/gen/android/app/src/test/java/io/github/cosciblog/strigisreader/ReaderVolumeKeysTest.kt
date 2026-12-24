package io.github.cosciblog.strigisreader

import android.view.KeyEvent
import org.junit.Assert.*
import org.junit.Test

class ReaderVolumeKeysTest {
    private val keys = ReaderVolumeKeys()
    private val presses = mutableListOf<Boolean>()
    private fun send(code: Int, action: Int, repeat: Int = 0, active: Boolean = true, touch: Boolean = false) =
        keys.dispatch(code, action, repeat, active, touch) { presses.add(it) }

    @Test fun oneTurnPerPressEvenIfReaderOpensAPanel() {
        val down = KeyEvent.KEYCODE_VOLUME_DOWN
        val up = KeyEvent.KEYCODE_VOLUME_UP
        assertTrue(send(down, KeyEvent.ACTION_DOWN))
        assertTrue(send(down, KeyEvent.ACTION_DOWN, repeat = 1))
        assertTrue(send(down, KeyEvent.ACTION_UP, active = false))
        assertTrue(send(up, KeyEvent.ACTION_DOWN))
        assertTrue(send(up, KeyEvent.ACTION_UP))
        assertEquals(listOf(false, true), presses)
    }

    @Test fun systemPressesStayWithAndroid() {
        val down = KeyEvent.KEYCODE_VOLUME_DOWN
        assertFalse(send(down, KeyEvent.ACTION_DOWN, active = false))
        assertFalse(send(down, KeyEvent.ACTION_DOWN, repeat = 1))
        assertFalse(send(down, KeyEvent.ACTION_UP))
        assertFalse(send(down, KeyEvent.ACTION_DOWN, touch = true))
        assertFalse(send(KeyEvent.KEYCODE_VOLUME_MUTE, KeyEvent.ACTION_DOWN))
        assertTrue(presses.isEmpty())
    }
}
