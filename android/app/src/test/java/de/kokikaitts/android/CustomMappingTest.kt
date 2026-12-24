package de.kokikaitts.android

import de.kokikaitts.android.ui.CustomMappingDto
import de.kokikaitts.android.ui.EngineCatalog
import de.kokikaitts.android.ui.MappingLanguages
import de.kokikaitts.android.ui.MultiVoiceConfigDto
import de.kokikaitts.android.ui.MultiVoiceSaveResultDto
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class CustomMappingTest {

    private val json = Json { ignoreUnknownKeys = true }

    @Test
    fun serializesAndDeserializesCustomMappingDto() {
        val list = listOf(
            CustomMappingDto(source = "Exp", target = "Experience", caseSensitive = false),
            CustomMappingDto(source = "[", target = "System: ", caseSensitive = false),
            CustomMappingDto(source = "EXP", target = "Experience", caseSensitive = true),
        )
        val encoded = json.encodeToString(list)
        assertTrue(encoded.contains("\"case_sensitive\":true"))
        val decoded = json.decodeFromString<List<CustomMappingDto>>(encoded)
        assertEquals(list, decoded)
    }

    @Test
    fun upsertReplacesMatchingSourceAndCaseSensitivity() {
        val initial = listOf(
            CustomMappingDto("Exp", "XP", false),
            CustomMappingDto("Exp", "Exact", true),
        )
        val updated = MappingLanguages.upsert(initial, CustomMappingDto("Exp", "Experience", false))
        assertEquals(2, updated.size)
        assertEquals("Experience", updated[0].target)
        assertEquals("Exact", updated[1].target)
    }

    @Test
    fun removeDeletesOnlyMatchingEntry() {
        val a = CustomMappingDto("[", "System: ", false)
        val b = CustomMappingDto("]", "", false)
        val after = MappingLanguages.remove(listOf(a, b), a)
        assertEquals(listOf(b), after)
    }

    @Test
    fun languageListHasNoGlobalEntry() {
        assertTrue(MappingLanguages.ALL.none { it.code == "global" })
        assertEquals("Englisch", MappingLanguages.labelFor("en"))
        assertEquals("Deutsch", MappingLanguages.labelFor("de"))
    }

    @Test
    fun engineCatalogHasNoAllOptionAndDefaultsToPocket() {
        assertTrue(EngineCatalog.ALL.none { it.id == "ALL" })
        assertEquals(EngineCatalog.POCKET_TTS, EngineCatalog.DEFAULT_ENGINE)
        assertEquals("Kyutai Pocket TTS", EngineCatalog.labelFor("pocket_tts"))
        assertEquals("Kokoro-82M", EngineCatalog.labelFor("kokoro"))
    }

    @Test
    fun deserializesMultiVoiceConfigAndSaveResult() {
        val raw = """
            {
              "enabled": {"pocket_tts": true, "kokoro": false},
              "sequences": {"pk_en_charles": ["["], "pk_en_anna": ["]"]},
              "orphans": ["pk_en_alba"]
            }
        """.trimIndent()
        val cfg = json.decodeFromString<MultiVoiceConfigDto>(raw)
        assertEquals(true, cfg.enabled["pocket_tts"])
        assertEquals(listOf("["), cfg.sequences["pk_en_charles"])
        assertEquals(listOf("pk_en_alba"), cfg.orphans)

        val err = json.decodeFromString<MultiVoiceSaveResultDto>(
            """{"ok":false,"error":"Konflikt"}""",
        )
        assertEquals(false, err.ok)
        assertEquals("Konflikt", err.error)
    }
}
