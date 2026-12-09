package de.kokikaitts.android.tts

import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import android.os.Process
import android.util.Log
import de.kokikaitts.android.KokikaiNative
import de.kokikaitts.android.PcmStreamCallback
import de.kokikaitts.android.ui.SynthesisResultDto
import kotlinx.serialization.json.Json
import java.io.ByteArrayOutputStream
import java.util.ArrayDeque
import java.util.concurrent.TimeUnit
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.withLock

object PreBufferMath {
    const val SAMPLE_RATE = 24_000
    const val BYTES_PER_SAMPLE = 2
    const val BYTES_PER_SECOND = SAMPLE_RATE * BYTES_PER_SAMPLE // 48,000 bytes/sec
    const val LEADING_SILENCE_MS = 60
    const val TRAILING_SILENCE_MS = 120

    fun maxBufferedBytesForSeconds(seconds: Int): Long {
        return seconds.coerceAtLeast(0).toLong() * BYTES_PER_SECOND
    }

    fun framesForPcm16MonoBytes(bytes: Long): Long {
        return bytes.coerceAtLeast(0L) / BYTES_PER_SAMPLE
    }

    fun drainTimeoutMs(totalFrames: Long): Long {
        return (((totalFrames.coerceAtLeast(0L) * 1000L) / SAMPLE_RATE) + 600L).coerceIn(300L, 4_000L)
    }

    fun silenceByteCountForMs(durationMs: Int): Int {
        if (durationMs <= 0) return 0
        val samples = (SAMPLE_RATE * durationMs.toLong()) / 1000L
        return (samples * BYTES_PER_SAMPLE).toInt()
    }

    fun scaledPauseMs(basePauseMs: Int, speed: Float): Int {
        val clampedSpeed = speed.coerceIn(0.5f, 2.0f)
        return (basePauseMs / clampedSpeed).toInt().coerceIn(40, 240)
    }

    fun shouldBlockSubmission(
        queuedOrSynthesizingAhead: Int,
        maxBufferedSentences: Int,
        queuedAudioBytes: Long,
        maxBufferedBytes: Long,
    ): Boolean {
        if (maxBufferedSentences <= 0) return false
        return queuedOrSynthesizingAhead > maxBufferedSentences ||
            (maxBufferedBytes > 0L && queuedAudioBytes >= maxBufferedBytes)
    }
}

data class SynthesisJob(
    val text: String,
    val voiceId: String,
    val lang: String,
    val country: String,
    val speed: Float,
    val pauseMs: Int,
    val generation: Long,
)

private data class AudioUtterance(
    val pcm: ByteArray,
    val pauseMs: Int,
    val generation: Long,
)

/**
 * True two-stage asynchronous sentence-level pre-buffer player:
 * - Stage 1 (`TtsSynthWorker`): synthesizes each complete sentence intact into memory so
 *   playback never suffers mid-sentence underruns.
 * - Stage 2 (`TtsPreBufferAudio`): drains completed sentences continuously into a single
 *   `AudioTrack` with natural inter-sentence pauses.
 *
 * `submitSentence()` returns immediately while fewer than `maxBufferedSentences` are queued ahead,
 * letting e-book readers (e.g., Moon+ Reader+) supply subsequent sentences ahead of playback.
 */
class DirectAudioPreBufferPlayer {

    private val json = Json { ignoreUnknownKeys = true }
    private val lock = ReentrantLock()
    private val textAvailable = lock.newCondition()
    private val audioAvailable = lock.newCondition()
    private val slotAvailable = lock.newCondition()

    private val textQueue = ArrayDeque<SynthesisJob>()
    private val audioQueue = ArrayDeque<AudioUtterance>()
    private var inFlightSynthesis = false
    private var queuedAudioBytes: Long = 0L
    private var generation: Long = 0L
    private var released = false

    @Volatile
    private var activeTrack: AudioTrack? = null

    private val synthWorker = Thread(::runSynthLoop, "TtsSynthWorker").apply {
        isDaemon = true
        start()
    }

    private val audioWorker = Thread(::runPlaybackLoop, "TtsPreBufferAudio").apply {
        isDaemon = true
        start()
    }

    fun currentGeneration(): Long = lock.withLock { generation }

    fun bufferedBytes(): Long = lock.withLock { queuedAudioBytes }

    fun submitSentence(
        job: SynthesisJob,
        maxBufferedSentences: Int,
        maxBufferedBytes: Long,
        isCancelled: () -> Boolean,
    ): Boolean {
        lock.withLock {
            if (released || generation != job.generation || isCancelled()) {
                return false
            }
            textQueue.addLast(job)
            textAvailable.signalAll()

            while (!released &&
                generation == job.generation &&
                !isCancelled() &&
                PreBufferMath.shouldBlockSubmission(
                    queuedOrSynthesizingAhead = textQueue.size + (if (inFlightSynthesis) 1 else 0) + audioQueue.size,
                    maxBufferedSentences = maxBufferedSentences,
                    queuedAudioBytes = queuedAudioBytes,
                    maxBufferedBytes = maxBufferedBytes,
                )
            ) {
                slotAvailable.await(50, TimeUnit.MILLISECONDS)
            }

            return !released && generation == job.generation && !isCancelled()
        }
    }

    fun stopAndFlush() {
        lock.withLock {
            generation++
            textQueue.clear()
            audioQueue.clear()
            queuedAudioBytes = 0L
            textAvailable.signalAll()
            audioAvailable.signalAll()
            slotAvailable.signalAll()
        }
        KokikaiNative.nativeStopSynthesis()
        val track = activeTrack
        if (track != null) {
            runCatching {
                track.pause()
                track.flush()
            }
        }
    }

    fun release() {
        lock.withLock {
            released = true
            generation++
            textQueue.clear()
            audioQueue.clear()
            queuedAudioBytes = 0L
            textAvailable.signalAll()
            audioAvailable.signalAll()
            slotAvailable.signalAll()
        }
        KokikaiNative.nativeStopSynthesis()
        runCatching { synthWorker.join(500) }
        runCatching { audioWorker.join(500) }
        releaseTrack()
    }

    private fun runSynthLoop() {
        runCatching { Process.setThreadPriority(Process.THREAD_PRIORITY_MORE_FAVORABLE) }

        while (true) {
            val job: SynthesisJob? = lock.withLock {
                while (textQueue.isEmpty() && !released) {
                    textAvailable.await()
                }
                if (released) {
                    null
                } else {
                    inFlightSynthesis = true
                    textQueue.removeFirst()
                }
            }

            if (job == null) break

            val pcmOut = ByteArrayOutputStream(64 * 1024)
            var synthOk = false

            if (lock.withLock { !released && generation == job.generation }) {
                val resultJson = KokikaiNative.nativeSynthesizeStream(
                    text = job.text,
                    voiceId = job.voiceId,
                    lang = job.lang,
                    country = job.country,
                    speed = job.speed,
                    callback = PcmStreamCallback { chunk ->
                        val stillValid = lock.withLock { !released && generation == job.generation }
                        if (!stillValid) {
                            false
                        } else {
                            pcmOut.write(chunk)
                            true
                        }
                    },
                )

                val result = runCatching {
                    json.decodeFromString<SynthesisResultDto>(resultJson)
                }.getOrNull()

                if (result?.ok == true) {
                    synthOk = true
                    ServiceTelemetry.record(result.voiceId, result.ttfaMs, result.rtf, "Puffer")
                    Log.i(
                        TAG,
                        "AsyncSynth voice=${result.voiceId} ttfa=${result.ttfaMs}ms rtf=${result.rtf} bytes=${pcmOut.size()}",
                    )
                } else if (result?.error?.contains("cancelled", ignoreCase = true) != true) {
                    Log.e(TAG, "AsyncSynth error: ${result?.error ?: resultJson}")
                }
            }

            lock.withLock {
                inFlightSynthesis = false
                if (synthOk && !released && generation == job.generation && pcmOut.size() > 0) {
                    val bytes = pcmOut.toByteArray()
                    audioQueue.addLast(AudioUtterance(bytes, job.pauseMs, job.generation))
                    queuedAudioBytes += bytes.size
                    audioAvailable.signalAll()
                }
                slotAvailable.signalAll()
            }
        }
    }

    private fun runPlaybackLoop() {
        runCatching { Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_AUDIO) }

        while (true) {
            val utterance: AudioUtterance? = lock.withLock {
                while (audioQueue.isEmpty() && !released) {
                    val signalled = audioAvailable.await(3000, TimeUnit.MILLISECONDS)
                    if (!signalled && audioQueue.isEmpty() && !released) {
                        releaseTrack()
                    }
                }
                if (released) {
                    null
                } else {
                    val next = audioQueue.removeFirst()
                    queuedAudioBytes = (queuedAudioBytes - next.pcm.size).coerceAtLeast(0L)
                    slotAvailable.signalAll()
                    next
                }
            }

            if (utterance == null) break
            if (lock.withLock { generation != utterance.generation }) continue

            val track = getOrCreateTrack() ?: continue
            if (!writePcmInFrames(track, utterance.pcm, utterance.generation)) {
                continue
            }

            val silenceBytes = PreBufferMath.silenceByteCountForMs(utterance.pauseMs)
            if (silenceBytes > 0) {
                writePcmInFrames(track, ByteArray(silenceBytes), utterance.generation)
            }
        }

        releaseTrack()
    }

    private fun writePcmInFrames(
        track: AudioTrack,
        pcm: ByteArray,
        expectedGeneration: Long,
    ): Boolean {
        var offset = 0
        while (offset < pcm.size) {
            val stillValid = lock.withLock { !released && generation == expectedGeneration }
            if (!stillValid) return false
            val toWrite = minOf(4096, pcm.size - offset)
            val written = track.write(pcm, offset, toWrite, AudioTrack.WRITE_BLOCKING)
            if (written <= 0) return false
            offset += written
        }
        return true
    }

    private fun getOrCreateTrack(): AudioTrack? {
        activeTrack?.let { existing ->
            if (existing.state == AudioTrack.STATE_INITIALIZED) {
                if (existing.playState != AudioTrack.PLAYSTATE_PLAYING) {
                    runCatching { existing.play() }
                }
                return existing
            }
            releaseTrack()
        }

        return runCatching {
            val minBuf = AudioTrack.getMinBufferSize(
                PreBufferMath.SAMPLE_RATE,
                AudioFormat.CHANNEL_OUT_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
            ).coerceAtLeast(8192)

            AudioTrack.Builder()
                .setAudioAttributes(
                    AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                        .build(),
                )
                .setAudioFormat(
                    AudioFormat.Builder()
                        .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                        .setSampleRate(PreBufferMath.SAMPLE_RATE)
                        .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                        .build(),
                )
                .setBufferSizeInBytes((minBuf * 2).coerceAtLeast(16384))
                .setTransferMode(AudioTrack.MODE_STREAM)
                .build()
                .also {
                    it.play()
                    val leadBytes = ByteArray(PreBufferMath.silenceByteCountForMs(PreBufferMath.LEADING_SILENCE_MS))
                    if (leadBytes.isNotEmpty()) {
                        it.write(leadBytes, 0, leadBytes.size, AudioTrack.WRITE_BLOCKING)
                    }
                    activeTrack = it
                }
        }.getOrNull()
    }

    private fun releaseTrack() {
        val track = activeTrack
        activeTrack = null
        if (track != null) {
            runCatching {
                track.pause()
                track.flush()
                track.release()
            }
        }
    }

    companion object {
        private const val TAG = "DirectPreBuffer"
    }
}
