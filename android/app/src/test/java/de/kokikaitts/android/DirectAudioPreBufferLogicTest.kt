package de.kokikaitts.android

import de.kokikaitts.android.tts.PreBufferMath
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DirectAudioPreBufferLogicTest {

    @Test
    fun calculatesBufferedByteThresholdsAt24KhzPcm16Mono() {
        assertEquals(0L, PreBufferMath.maxBufferedBytesForSeconds(0))
        assertEquals(720_000L, PreBufferMath.maxBufferedBytesForSeconds(15))
    }

    @Test
    fun calculatesSilenceBufferSizeAndSpeedScaledPause() {
        assertEquals(480, PreBufferMath.silenceByteCountForMs(10))
        assertEquals(4_800, PreBufferMath.silenceByteCountForMs(100))
        assertEquals(0, PreBufferMath.silenceByteCountForMs(0))

        assertEquals(140, PreBufferMath.scaledPauseMs(140, 1.0f))
        assertEquals(70, PreBufferMath.scaledPauseMs(140, 2.0f))
        assertEquals(240, PreBufferMath.scaledPauseMs(140, 0.5f))
    }

    @Test
    fun appliesBackpressureBySentenceCountAndByteCap() {
        // With > threshold: 1 Satz allows 1 queued ahead, blocks when 2nd is queued ahead
        assertFalse(PreBufferMath.shouldBlockSubmission(1, 1, 10_000L, 720_000L))
        assertTrue(PreBufferMath.shouldBlockSubmission(2, 1, 10_000L, 720_000L))
        // 2 Sätze allows 2 queued ahead, blocks on 3rd
        assertFalse(PreBufferMath.shouldBlockSubmission(2, 2, 10_000L, 720_000L))
        assertTrue(PreBufferMath.shouldBlockSubmission(3, 2, 10_000L, 720_000L))
        // Byte safety cap blocks even below sentence limit
        assertTrue(PreBufferMath.shouldBlockSubmission(1, 5, 720_000L, 720_000L))
        // Off (0) never blocks
        assertFalse(PreBufferMath.shouldBlockSubmission(5, 0, 999_999L, 720_000L))
    }

    @Test
    fun calculatesLeadTrailSilenceAndDrainTimeout() {
        assertEquals(2_880, PreBufferMath.silenceByteCountForMs(PreBufferMath.LEADING_SILENCE_MS))
        assertEquals(5_760, PreBufferMath.silenceByteCountForMs(PreBufferMath.TRAILING_SILENCE_MS))
        assertEquals(24_000L, PreBufferMath.framesForPcm16MonoBytes(48_000L))
        assertEquals(0L, PreBufferMath.framesForPcm16MonoBytes(-10L))
        // 24_000 frames (1000 ms) + 600 ms safety margin = 1600 ms
        assertEquals(1_600L, PreBufferMath.drainTimeoutMs(24_000L))
        // Very short clip clamps to >= 300 ms
        assertEquals(600L, PreBufferMath.drainTimeoutMs(0L))
        // Very long clip caps at 4_000 ms
        assertEquals(4_000L, PreBufferMath.drainTimeoutMs(240_000L))
    }
}
