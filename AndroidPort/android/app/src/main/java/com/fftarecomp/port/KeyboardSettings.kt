package com.fftarecomp.port

import android.view.KeyEvent
import android.view.Window
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.DialogWindowProvider

@Composable
fun KeyboardSettings(settings: GameSettings) {
    val revision = settings.keyboardRevision
    Text("Select an action, then press a key on a physical keyboard.", fontSize = 13.sp)
    PadAction.entries.forEach { action ->
        val key = remember(revision, action) { settings.keyboard.bindings.getValue(action) }
        OutlinedButton(onClick = { settings.keyboardCapture = action }, modifier = Modifier.fillMaxWidth()) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text(action.label)
                Text(KeyEvent.keyCodeToString(key).removePrefix("KEYCODE_"))
            }
        }
    }
    OutlinedButton(onClick = { settings.keyboard.reset(); settings.keyboardRevision++; settings.saveKeyboard() },
        modifier = Modifier.fillMaxWidth()) { Text("Restore default keyboard layout") }
    Text("Back, Escape, Home, Menu, Power and volume keys cannot be assigned. An occupied key swaps bindings.", fontSize = 12.sp)
    settings.keyboardCapture?.let { action ->
        Dialog(onDismissRequest = { settings.keyboardCapture = null },
            properties = DialogProperties(usePlatformDefaultWidth = false)) {
            CaptureKeyboardEvents(settings)
            Column(Modifier.widthIn(max = 500.dp).fillMaxWidth(0.92f)
                .background(Color(0xFFF6EBD0), RoundedCornerShape(18.dp))
                .border(1.dp, Color(0xFFB68B35), RoundedCornerShape(18.dp))
                .padding(18.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("Assign " + action.label, fontSize = 23.sp)
                Text("Press a key on your physical keyboard. Escape cancels.")
                OutlinedButton(onClick = { settings.keyboardCapture = null }, modifier = Modifier.fillMaxWidth()) {
                    Text("Cancel")
                }
            }
        }
    }
}

/** A dialog owns its own window, so capture must intercept that window's events. */
@Composable
private fun CaptureKeyboardEvents(settings: GameSettings) {
    val view = LocalView.current
    DisposableEffect(view, settings) {
        val window = generateSequence(view as android.view.View?) { it.parent as? android.view.View }
            .filterIsInstance<DialogWindowProvider>().firstOrNull()?.window
        val original = window?.callback
        val callback = if (original != null) object : Window.Callback by original {
            override fun dispatchKeyEvent(event: KeyEvent): Boolean {
                if (KeyboardBindings.recognizes(event.source, event.device?.sources ?: 0) &&
                    event.keyCode == KeyEvent.KEYCODE_ESCAPE) {
                    if (event.action == KeyEvent.ACTION_DOWN) settings.keyboardCapture = null
                    return true
                }
                if (KeyboardBindings.recognizes(event.source, event.device?.sources ?: 0) &&
                    KeyboardBindings.allowed(event.keyCode)) {
                    if (event.action == KeyEvent.ACTION_DOWN && event.repeatCount == 0)
                        settings.bindKeyboard(event.keyCode)
                    return true
                }
                return original.dispatchKeyEvent(event)
            }
        } else null
        if (callback != null) window?.callback = callback
        onDispose { if (window?.callback === callback && original != null) window.callback = original }
    }
}
