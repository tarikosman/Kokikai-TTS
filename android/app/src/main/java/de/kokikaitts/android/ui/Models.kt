package de.kokikaitts.android.ui

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
data class CatalogStatusDto(
    @SerialName("preferred_precision") val preferredPrecision: String = "q8",
    @SerialName("total_disk_bytes") val totalDiskBytes: Long = 0L,
    val voices: List<VoiceStatusDto> = emptyList(),
)

@Serializable
data class VoiceStatusDto(
    val id: String,
    @SerialName("display_name") val displayName: String,
    val engine: String = "kokoro",
    @SerialName("language_code") val languageCode: String,
    @SerialName("language_label") val languageLabel: String,
    @SerialName("android_locale") val androidLocale: String,
    val gender: String,
    @SerialName("model_pack") val modelPack: String,
    val installed: Boolean,
    @SerialName("is_default_for_locale") val isDefaultForLocale: Boolean,
    @SerialName("model_installed") val modelInstalled: Boolean,
    @SerialName("voice_size_bytes") val voiceSizeBytes: Long,
    @SerialName("model_size_bytes") val modelSizeBytes: Long,
    @SerialName("installed_size_bytes") val installedSizeBytes: Long,
)

@Serializable
data class InstalledVoiceDto(
    val id: String,
    @SerialName("display_name") val displayName: String,
    val engine: String = "kokoro",
    @SerialName("language_code") val languageCode: String,
    @SerialName("iso3_lang") val iso3Lang: String,
    @SerialName("iso3_country") val iso3Country: String,
    val variant: String = "",
    val gender: String,
    @SerialName("is_default") val isDefault: Boolean = false,
)

@Serializable
data class LanguageStatusDto(
    @SerialName("available_locales") val availableLocales: List<String> = emptyList(),
    @SerialName("unavailable_locales") val unavailableLocales: List<String> = emptyList(),
)

@Serializable
data class SynthesisResultDto(
    val ok: Boolean = false,
    val error: String? = null,
    @SerialName("voice_id") val voiceId: String? = null,
    @SerialName("ttfa_ms") val ttfaMs: Long = 0L,
    @SerialName("total_inference_ms") val totalInferenceMs: Long = 0L,
    @SerialName("audio_duration_ms") val audioDurationMs: Long = 0L,
    val rtf: Float = 0f,
    @SerialName("chunk_count") val chunkCount: Int = 0,
)

data class ActiveDownloadState(
    val voiceId: String,
    val stage: String,
    val bytesDownloaded: Long,
    val totalBytes: Long,
    val percent: Int,
)

@Serializable
data class CustomMappingDto(
    val source: String,
    val target: String,
    @SerialName("case_sensitive") val caseSensitive: Boolean = false,
)

data class MappingLanguageOption(
    val code: String,
    val label: String,
)

object MappingLanguages {
    val ALL: List<MappingLanguageOption> = listOf(
        MappingLanguageOption("de", "Deutsch"),
        MappingLanguageOption("en", "Englisch"),
        MappingLanguageOption("es", "Spanisch"),
        MappingLanguageOption("fr", "Französisch"),
        MappingLanguageOption("it", "Italienisch"),
        MappingLanguageOption("pt", "Portugiesisch"),
        MappingLanguageOption("hi", "Hindi"),
        MappingLanguageOption("ja", "Japanisch"),
        MappingLanguageOption("zh", "Chinesisch"),
    )

    fun labelFor(code: String): String {
        return ALL.firstOrNull { it.code == code }?.label ?: code.uppercase()
    }

    fun upsert(
        current: List<CustomMappingDto>,
        entry: CustomMappingDto,
    ): List<CustomMappingDto> {
        val idx = current.indexOfFirst {
            it.source == entry.source && it.caseSensitive == entry.caseSensitive
        }
        return if (idx >= 0) {
            current.toMutableList().apply { this[idx] = entry }
        } else {
            current + entry
        }
    }

    fun remove(
        current: List<CustomMappingDto>,
        entry: CustomMappingDto,
    ): List<CustomMappingDto> {
        return current.filterNot {
            it.source == entry.source &&
                it.target == entry.target &&
                it.caseSensitive == entry.caseSensitive
        }
    }
}

data class EngineOption(
    val id: String,
    val label: String,
)

object EngineCatalog {
    const val POCKET_TTS = "pocket_tts"
    const val KOKORO = "kokoro"
    const val DEFAULT_ENGINE = POCKET_TTS

    val ALL: List<EngineOption> = listOf(
        EngineOption(POCKET_TTS, "Kyutai Pocket TTS"),
        EngineOption(KOKORO, "Kokoro-82M"),
    )

    fun labelFor(engineId: String): String {
        return ALL.firstOrNull { it.id == engineId }?.label ?: engineId
    }
}

@Serializable
data class MultiVoiceConfigDto(
    val enabled: Map<String, Boolean> = emptyMap(),
    val sequences: Map<String, List<String>> = emptyMap(),
    val orphans: List<String> = emptyList(),
)

@Serializable
data class MultiVoiceSaveResultDto(
    val ok: Boolean = false,
    val error: String? = null,
)
