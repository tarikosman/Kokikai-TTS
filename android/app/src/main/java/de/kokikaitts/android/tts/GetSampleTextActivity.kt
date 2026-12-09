package de.kokikaitts.android.tts

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.speech.tts.TextToSpeech

class GetSampleTextActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val lang = intent?.getStringExtra("language")
        val country = intent?.getStringExtra("country")
        val sampleText = TtsLocaleMapper.sampleTextForLanguage(lang, country)

        val result = Intent().apply {
            putExtra(TextToSpeech.Engine.EXTRA_SAMPLE_TEXT, sampleText)
        }
        setResult(TextToSpeech.LANG_AVAILABLE, result)
        finish()
    }
}
