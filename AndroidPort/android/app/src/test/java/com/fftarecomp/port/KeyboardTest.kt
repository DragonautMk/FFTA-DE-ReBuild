package com.fftarecomp.port

import android.view.InputDevice
import android.view.KeyEvent
import org.junit.Assert.*
import org.junit.Test

class KeyboardTest {
    @Test fun defaultsPreserveExistingKeysAndCoverAllActions() {
        val keys = KeyboardBindings()
        assertEquals(PadAction.entries.toSet(), keys.bindings.keys)
        assertEquals(KeyEvent.KEYCODE_Z, keys.bindings[PadAction.A])
        assertEquals(KeyEvent.KEYCODE_X, keys.bindings[PadAction.B])
        assertEquals(KeyEvent.KEYCODE_TAB, keys.bindings[PadAction.SELECT])
        assertEquals(KeyEvent.KEYCODE_ENTER, keys.bindings[PadAction.START])
        assertEquals(KeyEvent.KEYCODE_DPAD_RIGHT, keys.bindings[PadAction.RIGHT])
        assertEquals(KeyEvent.KEYCODE_MINUS, keys.bindings[PadAction.ZOOM_OUT])
        assertEquals(KeyEvent.KEYCODE_EQUALS, keys.bindings[PadAction.ZOOM_IN])
        assertEquals(keys.bindings.size, keys.bindings.values.toSet().size)
    }
    @Test fun occupiedKeysSwapAndRestoredSettingsRetainMapping() {
        val keys = KeyboardBindings()
        assertTrue(keys.assign(PadAction.A, KeyEvent.KEYCODE_X))
        assertEquals(KeyEvent.KEYCODE_X, keys.bindings[PadAction.A])
        assertEquals(KeyEvent.KEYCODE_Z, keys.bindings[PadAction.B])
        val restored = KeyboardBindings(keys.bindings.toMap())
        assertEquals(keys.bindings, restored.bindings)
        restored.reset()
        assertEquals(KeyboardBindings.defaults, restored.bindings)
    }
    @Test fun reservedOrCorruptBindingsAreRejected() {
        val keys = KeyboardBindings()
        assertFalse(keys.assign(PadAction.A, KeyEvent.KEYCODE_BACK))
        assertFalse(keys.assign(PadAction.A, KeyEvent.KEYCODE_ESCAPE))
        assertFalse(keys.assign(PadAction.A, KeyEvent.KEYCODE_VOLUME_UP))
        assertEquals(KeyboardBindings.defaults, keys.bindings)
        assertEquals(KeyboardBindings.defaults,
            KeyboardBindings(mapOf(PadAction.A to KeyEvent.KEYCODE_X)).bindings)
        assertEquals(KeyboardBindings.defaults,
            KeyboardBindings(mapOf(PadAction.A to KeyEvent.KEYCODE_UNKNOWN)).bindings)
    }
    @Test fun repeatsAndMultipleDevicesOnlyEmitRealTransitions() {
        val keys = KeyboardBindings()
        assertEquals(listOf(PadAction.A to true), keys.update(1, KeyEvent.KEYCODE_Z, true))
        assertTrue(keys.update(1, KeyEvent.KEYCODE_Z, true).isEmpty())
        assertTrue(keys.update(2, KeyEvent.KEYCODE_Z, true).isEmpty())
        assertTrue(keys.update(1, KeyEvent.KEYCODE_Z, false).isEmpty())
        assertEquals(listOf(PadAction.A to false), keys.update(2, KeyEvent.KEYCODE_Z, false))
        keys.update(1, KeyEvent.KEYCODE_Z, true)
        keys.clear()
        assertTrue(keys.update(1, KeyEvent.KEYCODE_Z, false).isEmpty())
    }
    @Test fun keyboardDoesNotClaimControllerEvents() {
        assertTrue(KeyboardBindings.recognizes(InputDevice.SOURCE_KEYBOARD, 0))
        assertFalse(KeyboardBindings.recognizes(InputDevice.SOURCE_GAMEPAD, 0))
        assertFalse(KeyboardBindings.recognizes(InputDevice.SOURCE_KEYBOARD, InputDevice.SOURCE_GAMEPAD))
        assertFalse(KeyboardBindings.recognizes(InputDevice.SOURCE_TOUCHSCREEN, 0))
    }
}
