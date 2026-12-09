package de.kokikaitts.android.tts

import android.content.Context
import java.util.Locale

object ServiceTelemetry {
    @Volatile
    var lastStats: String? = null
        private set

    fun record(
        voiceId: String?,
        ttfaMs: Long,
        rtf: Float,
        mode: String,
    ) {
        val voice = voiceId ?: "?"
        lastStats = String.format(
            Locale.US,
            "%s • %s • TTFA %d ms • RTF %.2fx",
            voice,
            mode,
            ttfaMs,
            rtf,
        )
    }
}

object TtsPrefs {
    private const val PREFS_NAME = "kokikai_tts_prefs"
    private const val KEY_PRE_BUFFER_SENTENCES = "pre_buffer_sentences"
    private const val KEY_SENTENCE_PAUSE_MS = "sentence_pause_ms"

    val VALID_BUFFER_SENTENCES = listOf(0, 1, 2, 3, 5)
    const val DEFAULT_PRE_BUFFER_SENTENCES = 0
    const val DEFAULT_SENTENCE_PAUSE_MS = 140
    const val MAX_BUFFERED_AUDIO_SECONDS = 20

    fun getPreBufferSentences(context: Context): Int {
        val prefs = context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val value = prefs.getInt(KEY_PRE_BUFFER_SENTENCES, DEFAULT_PRE_BUFFER_SENTENCES)
        return if (value in VALID_BUFFER_SENTENCES) value else DEFAULT_PRE_BUFFER_SENTENCES
    }

    fun setPreBufferSentences(context: Context, sentences: Int) {
        val sanitized = if (sentences in VALID_BUFFER_SENTENCES) sentences else DEFAULT_PRE_BUFFER_SENTENCES
        context.applicationContext
            .getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .edit()
            .putInt(KEY_PRE_BUFFER_SENTENCES, sanitized)
            .apply()
    }

    fun getSentencePauseMs(context: Context): Int {
        val prefs = context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        return prefs.getInt(KEY_SENTENCE_PAUSE_MS, DEFAULT_SENTENCE_PAUSE_MS).coerceIn(40, 250)
    }
}
