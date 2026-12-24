package de.kokikaitts.android

fun interface PcmStreamCallback {
    fun onAudioChunk(pcmBytes: ByteArray): Boolean
}

fun interface DownloadProgressCallback {
    fun onProgress(
        voiceId: String,
        stage: String,
        bytesDownloaded: Long,
        totalBytes: Long,
        percent: Int,
    )
}

object KokikaiNative {
    init {
        // Preload native libraries from APK (required when useLegacyPackaging = false)
        System.loadLibrary("onnxruntime")
        System.loadLibrary("espeak-ng")
        System.loadLibrary("kokikai_tts")
    }

    external fun nativeInit(
        filesDir: String,
        nativeLibDir: String,
        espeakDataDir: String,
    ): Boolean

    external fun nativeGetLastInitError(): String

    external fun nativeGetCatalogJson(): String

    external fun nativeGetInstalledVoicesJson(): String

    external fun nativeGetLanguageStatusJson(): String

    external fun nativeIsLanguageAvailable(
        lang: String,
        country: String,
        variant: String,
    ): Int

    external fun nativeLoadLanguage(
        lang: String,
        country: String,
        variant: String,
    ): Int

    external fun nativeLoadVoice(voiceId: String): Boolean

    external fun nativeSynthesizeStream(
        text: String,
        voiceId: String,
        lang: String,
        country: String,
        speed: Float,
        callback: PcmStreamCallback,
    ): String

    external fun nativeStopSynthesis()

    external fun nativeDownloadVoice(
        voiceId: String,
        precision: String,
        callback: DownloadProgressCallback,
    ): Boolean

    external fun nativeCancelDownload(voiceId: String)

    external fun nativeDeleteVoice(voiceId: String): Boolean

    external fun nativeSetDefaultVoice(locale: String, voiceId: String): Boolean

    external fun nativeSetPreferredPrecision(precision: String): Boolean

    external fun nativeGetCustomMappingsJson(): String

    external fun nativeSetCustomMappingsForLang(
        langCode: String,
        mappingsJson: String,
    ): Boolean

    external fun nativeGetMultiVoiceConfigJson(): String

    external fun nativeSetMultiVoiceEnabled(
        engine: String,
        enabled: Boolean,
    ): Boolean

    external fun nativeSetMultiVoiceSequences(
        voiceId: String,
        sequencesJson: String,
    ): String

    external fun nativeClearOrphanMultiVoiceSequences(): Int
}
