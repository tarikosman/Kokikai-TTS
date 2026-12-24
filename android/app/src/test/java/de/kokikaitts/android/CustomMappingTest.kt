package de.kokikaitts.android

import de.kokikaitts.android.ui.CustomMappingDto
import de.kokikaitts.android.ui.MappingLanguages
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
}
