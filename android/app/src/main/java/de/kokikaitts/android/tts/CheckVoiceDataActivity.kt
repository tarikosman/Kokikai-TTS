package de.kokikaitts.android.tts

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.speech.tts.TextToSpeech
import de.kokikaitts.android.KokikaiApp
import de.kokikaitts.android.KokikaiNative
import de.kokikaitts.android.ui.LanguageStatusDto
import kotlinx.serialization.json.Json

class CheckVoiceDataActivity : Activity() {

    private val json = Json { ignoreUnknownKeys = true }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        KokikaiApp.ensureInitialized(this)
        val status = runCatching {
            json.decodeFromString<LanguageStatusDto>(KokikaiNative.nativeGetLanguageStatusJson())
        }.getOrElse { LanguageStatusDto() }

        val result = Intent().apply {
            putStringArrayListExtra(
                TextToSpeech.Engine.EXTRA_AVAILABLE_VOICES,
                ArrayList(status.availableLocales),
            )
            putStringArrayListExtra(
                TextToSpeech.Engine.EXTRA_UNAVAILABLE_VOICES,
                ArrayList(status.unavailableLocales),
            )
        }

        setResult(TextToSpeech.Engine.CHECK_VOICE_DATA_PASS, result)
        finish()
    }
}
