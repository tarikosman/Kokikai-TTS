package de.kokikaitts.android.tts

import android.media.AudioFormat
import android.os.Process
import android.speech.tts.SynthesisCallback
import android.speech.tts.SynthesisRequest
import android.speech.tts.TextToSpeech
import android.speech.tts.TextToSpeechService
import android.speech.tts.Voice
import android.util.Log
import de.kokikaitts.android.KokikaiApp
import de.kokikaitts.android.KokikaiNative
import de.kokikaitts.android.PcmStreamCallback
import de.kokikaitts.android.ui.InstalledVoiceDto
import de.kokikaitts.android.ui.SynthesisResultDto
import kotlinx.serialization.json.Json

class KokikaiTtsService : TextToSpeechService() {

    private val json = Json { ignoreUnknownKeys = true }
    private val preBufferPlayer by lazy { DirectAudioPreBufferPlayer() }

    @Volatile
    private var stopRequested = false

    @Volatile
    private var currentLanguage: Array<String> = arrayOf("eng", "USA", "")

    override fun onCreate() {
        super.onCreate()
        KokikaiApp.ensureInitialized(this)
    }

    override fun onDestroy() {
        preBufferPlayer.release()
        super.onDestroy()
    }

    override fun onIsLanguageAvailable(lang: String?, country: String?, variant: String?): Int {
        if (!KokikaiApp.ensureInitialized(this)) {
            return TextToSpeech.LANG_NOT_SUPPORTED
        }
        return KokikaiNative.nativeIsLanguageAvailable(
            lang.orEmpty(),
            country.orEmpty(),
            variant.orEmpty(),
        )
    }

    override fun onGetLanguage(): Array<String> {
        return currentLanguage
    }

    override fun onLoadLanguage(lang: String?, country: String?, variant: String?): Int {
        if (!KokikaiApp.ensureInitialized(this)) {
            return TextToSpeech.LANG_NOT_SUPPORTED
        }
        val res = KokikaiNative.nativeLoadLanguage(
            lang.orEmpty(),
            country.orEmpty(),
            variant.orEmpty(),
        )
        if (res >= 0) {
            currentLanguage = arrayOf(lang.orEmpty(), country.orEmpty(), variant.orEmpty())
        }
        return res
    }

    override fun onGetVoices(): List<Voice> {
        if (!KokikaiApp.ensureInitialized(this)) {
            return emptyList()
        }
        val raw = KokikaiNative.nativeGetInstalledVoicesJson()
        val voices = runCatching {
            json.decodeFromString<List<InstalledVoiceDto>>(raw)
        }.getOrElse {
            Log.e(TAG, "Failed to parse installed voices JSON", it)
            emptyList()
        }

        return voices.map { v ->
            val locale = TtsLocaleMapper.localeFromIso3(v.iso3Lang, v.iso3Country)
            val features = setOf(v.gender, "local", "neural")
            Voice(
                v.id,
                locale,
                Voice.QUALITY_VERY_HIGH,
                Voice.LATENCY_NORMAL,
                false,
                features,
            )
        }
    }

    override fun onIsValidVoiceName(voiceName: String?): Int {
        if (voiceName.isNullOrBlank() || !KokikaiApp.ensureInitialized(this)) {
            return TextToSpeech.ERROR
        }
        val installed = onGetVoices().any { it.name == voiceName }
        return if (installed) TextToSpeech.SUCCESS else TextToSpeech.ERROR
    }

    override fun onLoadVoice(voiceName: String?): Int {
        if (voiceName.isNullOrBlank() || !KokikaiApp.ensureInitialized(this)) {
            return TextToSpeech.ERROR
        }
        return if (KokikaiNative.nativeLoadVoice(voiceName)) {
            val installed = parseInstalledVoices()
            val loaded = installed.firstOrNull {
                it.id.equals(voiceName, ignoreCase = true) ||
                    it.variant.equals(voiceName, ignoreCase = true)
            }
            if (loaded != null) {
                currentLanguage = arrayOf(loaded.iso3Lang, loaded.iso3Country, loaded.variant)
            }
            TextToSpeech.SUCCESS
        } else {
            TextToSpeech.ERROR
        }
    }

    override fun onGetDefaultVoiceNameFor(lang: String?, country: String?, variant: String?): String? {
        if (!KokikaiApp.ensureInitialized(this)) {
            return null
        }
        val voices = parseInstalledVoices()
        if (voices.isEmpty()) return null

        val targetLocale = TtsLocaleMapper.localeFromIso3(lang.orEmpty(), country.orEmpty())
        val reqVariant = variant?.trim().orEmpty()
        if (reqVariant.isNotEmpty()) {
            val langVariantMatch = voices.firstOrNull {
                val l = TtsLocaleMapper.localeFromIso3(it.iso3Lang, it.iso3Country)
                l.language == targetLocale.language &&
                    (it.id.equals(reqVariant, ignoreCase = true) ||
                        it.variant.equals(reqVariant, ignoreCase = true))
            }
            if (langVariantMatch != null) return langVariantMatch.id

            val anyVariantMatch = voices.firstOrNull {
                it.id.equals(reqVariant, ignoreCase = true) ||
                    it.variant.equals(reqVariant, ignoreCase = true)
            }
            if (anyVariantMatch != null) return anyVariantMatch.id
        }

        val exactDefault = voices.firstOrNull {
            val l = TtsLocaleMapper.localeFromIso3(it.iso3Lang, it.iso3Country)
            it.isDefault && l.language == targetLocale.language && l.country == targetLocale.country
        }
        if (exactDefault != null) return exactDefault.id

        val langMatch = voices.firstOrNull {
            val l = TtsLocaleMapper.localeFromIso3(it.iso3Lang, it.iso3Country)
            l.language == targetLocale.language
        }
        return langMatch?.id
    }

    private fun parseInstalledVoices(): List<InstalledVoiceDto> {
        val raw = KokikaiNative.nativeGetInstalledVoicesJson()
        return runCatching {
            json.decodeFromString<List<InstalledVoiceDto>>(raw)
        }.getOrElse { emptyList() }
    }

    override fun onStop() {
        stopRequested = true
        KokikaiNative.nativeStopSynthesis()
        preBufferPlayer.stopAndFlush()
    }

    override fun onSynthesizeText(request: SynthesisRequest?, callback: SynthesisCallback?) {
        if (request == null || callback == null) return
        stopRequested = false

        if (!KokikaiApp.ensureInitialized(this)) {
            callback.error()
            return
        }

        val text = request.charSequenceText?.toString().orEmpty()
        if (text.isBlank()) {
            callback.start(SAMPLE_RATE, AudioFormat.ENCODING_PCM_16BIT, 1)
            callback.done()
            return
        }

        try {
            Process.setThreadPriority(Process.THREAD_PRIORITY_AUDIO)
        } catch (_: Throwable) {
        }

        val speed = (request.speechRate / 100.0f).coerceIn(0.5f, 2.0f)
        val preBufferSentences = TtsPrefs.getPreBufferSentences(this)
        val isFileSynthesis = callback.javaClass.simpleName.contains("File", ignoreCase = true)

        if (preBufferSentences > 0 && !isFileSynthesis) {
            synthesizeWithPreBuffer(request, callback, text, speed, preBufferSentences)
            return
        }

        synthesizeDirectToCallback(request, callback, text, speed)
    }

    private fun synthesizeDirectToCallback(
        request: SynthesisRequest,
        callback: SynthesisCallback,
        text: String,
        speed: Float,
    ) {
        val started = callback.start(SAMPLE_RATE, AudioFormat.ENCODING_PCM_16BIT, 1)
        if (started != TextToSpeech.SUCCESS) {
            callback.error()
            return
        }

        val effectiveVoiceId = TtsLocaleMapper.resolveRequestVoiceId(request.voiceName, request.variant)
        val resultJson = KokikaiNative.nativeSynthesizeStream(
            text = text,
            voiceId = effectiveVoiceId,
            lang = request.language.orEmpty(),
            country = request.country.orEmpty(),
            speed = speed,
            callback = PcmStreamCallback { chunk ->
                if (stopRequested) {
                    false
                } else {
                    callback.audioAvailable(chunk, 0, chunk.size) == TextToSpeech.SUCCESS
                }
            },
        )

        finishSynthesisCallback(callback, resultJson)
    }

    private fun synthesizeWithPreBuffer(
        request: SynthesisRequest,
        callback: SynthesisCallback,
        text: String,
        speed: Float,
        preBufferSentences: Int,
    ) {
        val gen = preBufferPlayer.currentGeneration()
        val pauseMs = PreBufferMath.scaledPauseMs(TtsPrefs.getSentencePauseMs(this), speed)
        val maxBytes = PreBufferMath.maxBufferedBytesForSeconds(TtsPrefs.MAX_BUFFERED_AUDIO_SECONDS)

        val effectiveVoiceId = TtsLocaleMapper.resolveRequestVoiceId(request.voiceName, request.variant)
        val submitted = preBufferPlayer.submitSentence(
            job = SynthesisJob(
                text = text,
                voiceId = effectiveVoiceId,
                lang = request.language.orEmpty(),
                country = request.country.orEmpty(),
                speed = speed,
                pauseMs = pauseMs,
                generation = gen,
            ),
            maxBufferedSentences = preBufferSentences,
            maxBufferedBytes = maxBytes,
            isCancelled = { stopRequested },
        )

        if (callback.start(SAMPLE_RATE, AudioFormat.ENCODING_PCM_16BIT, 1) == TextToSpeech.SUCCESS) {
            callback.done()
        } else if (!submitted && !stopRequested) {
            callback.error()
        }
    }

    private fun finishSynthesisCallback(callback: SynthesisCallback, resultJson: String) {
        val result = runCatching {
            json.decodeFromString<SynthesisResultDto>(resultJson)
        }.getOrNull()

        if (result?.ok == true) {
            ServiceTelemetry.record(result.voiceId, result.ttfaMs, result.rtf, "Direkt")
            Log.i(
                TAG,
                "Synthesized voice=${result.voiceId} chunks=${result.chunkCount} ttfa=${result.ttfaMs}ms rtf=${result.rtf}",
            )
            callback.done()
        } else if (stopRequested || result?.error?.contains("cancelled", ignoreCase = true) == true) {
            callback.done()
        } else {
            Log.e(TAG, "Synthesis error: ${result?.error ?: resultJson}")
            callback.error()
        }
    }

    companion object {
        private const val TAG = "KokikaiTtsService"
        private const val SAMPLE_RATE = PreBufferMath.SAMPLE_RATE
    }
}
