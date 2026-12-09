package de.kokikaitts.android

import de.kokikaitts.android.tts.TtsLocaleMapper
import de.kokikaitts.android.ui.InstalledVoiceDto
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class TtsLocaleMapperTest {

    @Test
    fun mapsIso3ToJavaLocales() {
        val de = TtsLocaleMapper.localeFromIso3("deu", "DEU")
        assertEquals("de", de.language)
        assertEquals("DE", de.country)

        val enGb = TtsLocaleMapper.localeFromIso3("eng", "GBR")
        assertEquals("en", enGb.language)
        assertEquals("GB", enGb.country)

        val zh = TtsLocaleMapper.localeFromIso3("zho", "CHN")
        assertEquals("zh", zh.language)
        assertEquals("CN", zh.country)
    }

    @Test
    fun providesLocalizedSamplesForAllLanguages() {
        val de = TtsLocaleMapper.sampleTextForLanguage("deu", "DEU")
        assertTrue(de.contains("Kokikai"))
        assertTrue(de.contains("Sprachausgabe"))

        val fr = TtsLocaleMapper.sampleTextForLanguage("fra", "FRA")
        assertTrue(fr.contains("Bonjour"))

        val ja = TtsLocaleMapper.sampleTextForLanguage("jpn", "JPN")
        assertTrue(ja.contains("こんにちは"))
    }

    @Test
    fun formatsBytesAndStatsCleanly() {
        assertEquals("512 KB", TtsLocaleMapper.formatBytes(512L * 1024L))
        assertEquals("88.0 MB", TtsLocaleMapper.formatBytes(88L * 1024L * 1024L))
        assertEquals("TTFA 140 ms • RTF 0.24x", TtsLocaleMapper.formatPreviewStats(140L, 0.24f))
    }

    @Test
    fun deserializesVariantAndPrioritizesVoiceNameOverVariant() {
        val raw = """
            [{
              "id": "pk_de_juergen",
              "display_name": "Jürgen (Pocket DE)",
              "engine": "pocket_tts",
              "language_code": "de-DE",
              "iso3_lang": "deu",
              "iso3_country": "DEU",
              "variant": "JuergenPocket",
              "gender": "male",
              "is_default": true
            }]
        """.trimIndent()
        val parsed = Json { ignoreUnknownKeys = true }.decodeFromString<List<InstalledVoiceDto>>(raw)
        assertEquals(1, parsed.size)
        assertEquals("JuergenPocket", parsed[0].variant)

        assertEquals("df_anna", TtsLocaleMapper.resolveRequestVoiceId("df_anna", "JuergenPocket"))
        assertEquals("JuergenPocket", TtsLocaleMapper.resolveRequestVoiceId("", "JuergenPocket"))
        assertEquals("JuergenPocket", TtsLocaleMapper.resolveRequestVoiceId(null, "JuergenPocket"))
        assertEquals("", TtsLocaleMapper.resolveRequestVoiceId(null, "  "))
    }
}
