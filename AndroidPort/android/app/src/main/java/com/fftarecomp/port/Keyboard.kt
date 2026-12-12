package com.fftarecomp.port

import android.view.InputDevice
import android.view.KeyEvent

/** Keyboard bindings are independent of controller bindings and Android system keys. */
class KeyboardBindings(saved: Map<PadAction, Int> = emptyMap()) {
    companion object {
        val defaults = mapOf(
            PadAction.A to KeyEvent.KEYCODE_Z, PadAction.B to KeyEvent.KEYCODE_X,
            PadAction.L to KeyEvent.KEYCODE_A, PadAction.R to KeyEvent.KEYCODE_S,
            PadAction.START to KeyEvent.KEYCODE_ENTER, PadAction.SELECT to KeyEvent.KEYCODE_TAB,
            PadAction.UP to KeyEvent.KEYCODE_DPAD_UP, PadAction.DOWN to KeyEvent.KEYCODE_DPAD_DOWN,
            PadAction.LEFT to KeyEvent.KEYCODE_DPAD_LEFT, PadAction.RIGHT to KeyEvent.KEYCODE_DPAD_RIGHT,
            PadAction.ZOOM_IN to KeyEvent.KEYCODE_EQUALS, PadAction.ZOOM_OUT to KeyEvent.KEYCODE_MINUS,
            PadAction.FAST to KeyEvent.KEYCODE_F, PadAction.TOGGLE_FAST to KeyEvent.KEYCODE_T,
            PadAction.PAUSE to KeyEvent.KEYCODE_P
        )
        fun allowed(key: Int): Boolean = key > KeyEvent.KEYCODE_UNKNOWN && key <= 0xffff &&
            key !in setOf(KeyEvent.KEYCODE_BACK, KeyEvent.KEYCODE_HOME, KeyEvent.KEYCODE_MENU,
                KeyEvent.KEYCODE_POWER, KeyEvent.KEYCODE_VOLUME_UP, KeyEvent.KEYCODE_VOLUME_DOWN,
                KeyEvent.KEYCODE_VOLUME_MUTE, KeyEvent.KEYCODE_ESCAPE)
        fun recognizes(eventSources: Int, deviceSources: Int): Boolean =
            !ControllerInput.recognizes(eventSources, deviceSources) &&
                ((eventSources or deviceSources) and InputDevice.SOURCE_KEYBOARD) == InputDevice.SOURCE_KEYBOARD
    }

    val bindings: MutableMap<PadAction, Int>
    private val held = mutableSetOf<Pair<Int, Int>>()
    private var previous = emptySet<PadAction>()

    init {
        val candidate = defaults + saved
        bindings = (if (candidate.values.all(::allowed) && candidate.values.toSet().size == candidate.size)
            candidate else defaults).toMutableMap()
    }

    fun assign(action: PadAction, key: Int): Boolean {
        if (!allowed(key)) return false
        val old = bindings.getValue(action)
        bindings.entries.firstOrNull { it.key != action && it.value == key }?.let { bindings[it.key] = old }
        bindings[action] = key
        clear()
        return true
    }
    fun reset() { bindings.clear(); bindings.putAll(defaults); clear() }
    fun clear() { held.clear(); previous = emptySet() }
    fun update(device: Int, key: Int, down: Boolean): List<Pair<PadAction, Boolean>> {
        if (down) held.add(device to key) else held.remove(device to key)
        val current = bindings.filterValues { code -> held.any { it.second == code } }.keys.toSet()
        val changes = PadAction.entries.filter { (it in current) != (it in previous) }
            .map { it to (it in current) }
        previous = current
        return changes
    }
}
