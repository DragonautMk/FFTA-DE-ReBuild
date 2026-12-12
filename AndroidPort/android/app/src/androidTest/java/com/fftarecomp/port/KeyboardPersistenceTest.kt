package com.fftarecomp.port

import android.content.Context
import android.content.ContextWrapper
import android.view.KeyEvent
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.*
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class KeyboardPersistenceTest {
    @Test fun bindingsSurviveSettingsRecreation() {
        val base = InstrumentationRegistry.getInstrumentation().targetContext
        val context = object : ContextWrapper(base) {
            override fun getSharedPreferences(name: String, mode: Int) =
                super.getSharedPreferences("keyboard-test-" + name, mode)
        }
        val prefs = context.getSharedPreferences("video_audio_input", Context.MODE_PRIVATE)
        prefs.edit().clear().commit()
        try {
            val first = GameSettings(context)
            first.keyboardCapture = PadAction.A
            first.bindKeyboard(KeyEvent.KEYCODE_X)
            val second = GameSettings(context)
            assertEquals(KeyEvent.KEYCODE_X, second.keyboard.bindings[PadAction.A])
            assertEquals(KeyEvent.KEYCODE_Z, second.keyboard.bindings[PadAction.B])
        } finally { prefs.edit().clear().commit() }
    }
}
