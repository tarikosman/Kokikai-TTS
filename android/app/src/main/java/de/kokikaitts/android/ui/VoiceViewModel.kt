package de.kokikaitts.android.ui

import android.app.Application
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import de.kokikaitts.android.DownloadProgressCallback
import de.kokikaitts.android.KokikaiApp
import de.kokikaitts.android.KokikaiNative
import de.kokikaitts.android.PcmStreamCallback
import de.kokikaitts.android.tts.PreBufferMath
import de.kokikaitts.android.tts.ServiceTelemetry
import de.kokikaitts.android.tts.TtsLocaleMapper
import de.kokikaitts.android.tts.TtsPrefs
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json

data class VoiceUiState(
    val isLoading: Boolean = true,
    val initialized: Boolean = false,
    val initError: String? = null,
    val preferredPrecision: String = "q8",
    val preBufferSentences: Int = 0,
    val totalDiskBytes: Long = 0L,
    val voices: List<VoiceStatusDto> = emptyList(),
    val selectedEngine: String = EngineCatalog.DEFAULT_ENGINE,
    val selectedLanguageCode: String = "ALL",
    val activeDownloads: Map<String, ActiveDownloadState> = emptyMap(),
    val playingVoiceId: String? = null,
    val previewStatsText: String? = null,
    val customPreviewText: String = "",
    val statusMessage: String? = null,
    val customMappings: Map<String, List<CustomMappingDto>> = emptyMap(),
    val selectedMappingLanguage: String = "en",
    val multiVoiceEnabled: Map<String, Boolean> = emptyMap(),
    val multiVoiceSequences: Map<String, List<String>> = emptyMap(),
    val orphanMultiVoiceVoices: List<String> = emptyList(),
    val expandedMultiVoiceVoiceId: String? = null,
)

class VoiceViewModel(application: Application) : AndroidViewModel(application) {

    private val json = Json { ignoreUnknownKeys = true }
    private val _uiState = MutableStateFlow(
        VoiceUiState(preBufferSentences = TtsPrefs.getPreBufferSentences(application)),
    )
    val uiState: StateFlow<VoiceUiState> = _uiState.asStateFlow()

    @Volatile
    private var activeAudioTrack: AudioTrack? = null

    init {
        retryInit()
    }

    fun retryInit() {
        _uiState.update { it.copy(isLoading = true, initError = null) }
        viewModelScope.launch(Dispatchers.IO) {
            val ok = KokikaiApp.ensureInitialized(getApplication())
            val warningOrErr = KokikaiApp.lastInitError
            _uiState.update {
                it.copy(
                    isLoading = false,
                    initialized = ok,
                    initError = if (ok) null else (warningOrErr ?: "Native TTS-Engine konnte nicht initialisiert werden."),
                    statusMessage = if (ok && !warningOrErr.isNullOrBlank()) warningOrErr else it.statusMessage,
                )
            }
            if (ok) {
                refreshCatalog()
            }
        }
    }

    fun refreshCatalog() {
        viewModelScope.launch(Dispatchers.IO) {
            if (!KokikaiApp.ensureInitialized(getApplication())) {
                _uiState.update {
                    it.copy(
                        isLoading = false,
                        initialized = false,
                        initError = KokikaiApp.lastInitError ?: "Native TTS-Engine nicht bereit.",
                    )
                }
                return@launch
            }
            val raw = KokikaiNative.nativeGetCatalogJson()
            val catalog = runCatching {
                json.decodeFromString<CatalogStatusDto>(raw)
            }.getOrNull() ?: return@launch

            _uiState.update {
                it.copy(
                    isLoading = false,
                    initialized = true,
                    initError = null,
                    preferredPrecision = catalog.preferredPrecision,
                    totalDiskBytes = catalog.totalDiskBytes,
                    voices = catalog.voices,
                    previewStatsText = it.previewStatsText ?: ServiceTelemetry.lastStats,
                )
            }
            loadCustomMappingsInternal()
            loadMultiVoiceConfigInternal()
        }
    }

    private fun loadCustomMappingsInternal() {
        val rawMappings = KokikaiNative.nativeGetCustomMappingsJson()
        val parsed = runCatching {
            json.decodeFromString<Map<String, List<CustomMappingDto>>>(rawMappings)
        }.getOrNull() ?: return
        _uiState.update { it.copy(customMappings = parsed) }
    }

    private fun loadMultiVoiceConfigInternal() {
        val raw = KokikaiNative.nativeGetMultiVoiceConfigJson()
        val parsed = runCatching {
            json.decodeFromString<MultiVoiceConfigDto>(raw)
        }.getOrNull() ?: return
        _uiState.update {
            it.copy(
                multiVoiceEnabled = parsed.enabled,
                multiVoiceSequences = parsed.sequences,
                orphanMultiVoiceVoices = parsed.orphans,
            )
        }
    }

    fun setMultiVoiceEnabled(engine: String, enabled: Boolean) {
        viewModelScope.launch(Dispatchers.IO) {
            if (!KokikaiApp.ensureInitialized(getApplication())) return@launch
            val ok = KokikaiNative.nativeSetMultiVoiceEnabled(engine, enabled)
            if (ok) {
                loadMultiVoiceConfigInternal()
            } else {
                _uiState.update {
                    it.copy(statusMessage = "Multi-Voice-Status konnte nicht gespeichert werden.")
                }
            }
        }
    }

    fun toggleMultiVoiceExpanded(voiceId: String) {
        _uiState.update { state ->
            state.copy(
                expandedMultiVoiceVoiceId = if (state.expandedMultiVoiceVoiceId == voiceId) {
                    null
                } else {
                    voiceId
                },
            )
        }
    }

    fun addMultiVoiceSequence(voiceId: String, sequence: String) {
        if (sequence.isEmpty()) return
        val current = _uiState.value.multiVoiceSequences[voiceId].orEmpty()
        if (current.contains(sequence)) return
        persistMultiVoiceSequences(voiceId, current + sequence)
    }

    fun deleteMultiVoiceSequence(voiceId: String, sequence: String) {
        val current = _uiState.value.multiVoiceSequences[voiceId].orEmpty()
        persistMultiVoiceSequences(voiceId, current.filterNot { it == sequence })
    }

    private fun persistMultiVoiceSequences(voiceId: String, updated: List<String>) {
        val engineId = _uiState.value.voices.firstOrNull { it.id == voiceId }?.engine
            ?: _uiState.value.selectedEngine
        val wasEnabled = _uiState.value.multiVoiceEnabled[engineId] == true
        viewModelScope.launch(Dispatchers.IO) {
            if (!KokikaiApp.ensureInitialized(getApplication())) {
                _uiState.update { it.copy(statusMessage = "TTS-Engine ist noch nicht bereit.") }
                return@launch
            }
            val payload = json.encodeToString(updated)
            val rawResult = KokikaiNative.nativeSetMultiVoiceSequences(voiceId, payload)
            val result = runCatching {
                json.decodeFromString<MultiVoiceSaveResultDto>(rawResult)
            }.getOrNull()
            if (result?.ok == true) {
                loadMultiVoiceConfigInternal()
                val nowEnabled = _uiState.value.multiVoiceEnabled[engineId] == true
                if (!wasEnabled && nowEnabled) {
                    _uiState.update {
                        it.copy(
                            statusMessage = "Multi-Voice für ${EngineCatalog.labelFor(engineId)} automatisch aktiviert.",
                        )
                    }
                }
            } else {
                _uiState.update {
                    it.copy(
                        statusMessage = result?.error
                            ?: "Aktivierungssequenz konnte nicht gespeichert werden.",
                    )
                }
            }
        }
    }

    fun clearOrphanMultiVoiceSequences() {
        viewModelScope.launch(Dispatchers.IO) {
            if (!KokikaiApp.ensureInitialized(getApplication())) return@launch
            val cleared = KokikaiNative.nativeClearOrphanMultiVoiceSequences()
            loadMultiVoiceConfigInternal()
            if (cleared > 0) {
                _uiState.update {
                    it.copy(
                        statusMessage = if (cleared == 1) {
                            "1 verwaiste Multi-Voice-Konfiguration gelöscht."
                        } else {
                            "$cleared verwaiste Multi-Voice-Konfigurationen gelöscht."
                        },
                    )
                }
            }
        }
    }

    fun selectMappingLanguage(langCode: String) {
        _uiState.update { it.copy(selectedMappingLanguage = langCode) }
    }

    fun addOrUpdateMapping(
        langCode: String,
        source: String,
        target: String,
        caseSensitive: Boolean,
    ) {
        if (source.isEmpty()) return
        val current = _uiState.value.customMappings[langCode].orEmpty()
        val entry = CustomMappingDto(
            source = source,
            target = target,
            caseSensitive = caseSensitive,
        )
        val updated = MappingLanguages.upsert(current, entry)
        persistMappingsForLanguage(langCode, updated)
    }

    fun deleteMapping(langCode: String, mapping: CustomMappingDto) {
        val current = _uiState.value.customMappings[langCode].orEmpty()
        val updated = MappingLanguages.remove(current, mapping)
        persistMappingsForLanguage(langCode, updated)
    }

    private fun persistMappingsForLanguage(langCode: String, updated: List<CustomMappingDto>) {
        viewModelScope.launch(Dispatchers.IO) {
            if (!KokikaiApp.ensureInitialized(getApplication())) {
                _uiState.update {
                    it.copy(statusMessage = "TTS-Engine ist noch nicht bereit.")
                }
                return@launch
            }
            val payload = json.encodeToString(updated)
            val ok = KokikaiNative.nativeSetCustomMappingsForLang(langCode, payload)
            if (ok) {
                loadCustomMappingsInternal()
            } else {
                _uiState.update {
                    it.copy(statusMessage = "Mapping konnte nicht gespeichert werden.")
                }
            }
        }
    }

    fun selectEngineFilter(engine: String) {
        _uiState.update {
            it.copy(
                selectedEngine = engine,
                selectedLanguageCode = "ALL",
                expandedMultiVoiceVoiceId = null,
            )
        }
    }

    fun selectLanguageFilter(languageCode: String) {
        _uiState.update { it.copy(selectedLanguageCode = languageCode) }
    }

    fun updateCustomPreviewText(text: String) {
        _uiState.update { it.copy(customPreviewText = text) }
    }

    fun clearStatusMessage() {
        _uiState.update { it.copy(statusMessage = null) }
    }

    fun setPreferredPrecision(precision: String) {
        viewModelScope.launch(Dispatchers.IO) {
            KokikaiNative.nativeSetPreferredPrecision(precision)
            refreshCatalog()
        }
    }

    fun setPreBufferSentences(sentences: Int) {
        TtsPrefs.setPreBufferSentences(getApplication(), sentences)
        val sanitized = TtsPrefs.getPreBufferSentences(getApplication())
        _uiState.update {
            it.copy(
                preBufferSentences = sanitized,
                statusMessage = if (sanitized == 0) {
                    "Hörbuch-Puffer deaktiviert (Standard-Streaming)."
                } else {
                    val label = if (sanitized == 1) "1 Satz" else "$sanitized Sätze"
                    "Hörbuch-Puffer auf $label im Voraus gesetzt (lückenlos für Moon+ Reader)."
                },
            )
        }
    }

    fun downloadVoice(voiceId: String) {
        if (_uiState.value.activeDownloads.containsKey(voiceId)) return

        _uiState.update { state ->
            state.copy(
                activeDownloads = state.activeDownloads + (
                    voiceId to ActiveDownloadState(
                        voiceId = voiceId,
                        stage = "starting",
                        bytesDownloaded = 0L,
                        totalBytes = 0L,
                        percent = 0,
                    )
                ),
            )
        }

        viewModelScope.launch(Dispatchers.IO) {
            val precision = _uiState.value.preferredPrecision
            val ok = KokikaiNative.nativeDownloadVoice(
                voiceId = voiceId,
                precision = precision,
                callback = DownloadProgressCallback { id, stage, downloaded, total, percent ->
                    _uiState.update { state ->
                        val updated = ActiveDownloadState(id, stage, downloaded, total, percent)
                        state.copy(activeDownloads = state.activeDownloads + (id to updated))
                    }
                },
            )

            _uiState.update { state ->
                state.copy(
                    activeDownloads = state.activeDownloads - voiceId,
                    statusMessage = if (ok) {
                        "Stimme '$voiceId' heruntergeladen und in Android TTS aktiviert."
                    } else {
                        "Download für '$voiceId' abgebrochen oder fehlgeschlagen."
                    },
                )
            }
            refreshCatalog()
        }
    }

    fun cancelDownload(voiceId: String) {
        KokikaiNative.nativeCancelDownload(voiceId)
    }

    fun deleteVoice(voiceId: String) {
        if (_uiState.value.playingVoiceId == voiceId) {
            stopPreview()
        }
        if (_uiState.value.expandedMultiVoiceVoiceId == voiceId) {
            _uiState.update { it.copy(expandedMultiVoiceVoiceId = null) }
        }
        viewModelScope.launch(Dispatchers.IO) {
            KokikaiNative.nativeDeleteVoice(voiceId)
            refreshCatalog()
        }
    }

    fun setDefaultVoice(voice: VoiceStatusDto) {
        viewModelScope.launch(Dispatchers.IO) {
            KokikaiNative.nativeSetDefaultVoice(voice.androidLocale, voice.id)
            refreshCatalog()
        }
    }

    fun previewVoice(voice: VoiceStatusDto) {
        if (_uiState.value.playingVoiceId == voice.id) {
            stopPreview()
            return
        }
        stopPreview()

        val custom = _uiState.value.customPreviewText.trim()
        val langParts = voice.languageCode.split("-")
        val text = if (custom.isNotEmpty()) {
            custom
        } else {
            TtsLocaleMapper.sampleTextForLanguage(
                langParts.getOrNull(0),
                langParts.getOrNull(1),
            )
        }

        _uiState.update {
            it.copy(playingVoiceId = voice.id, previewStatsText = "Synthetisiere…")
        }

        viewModelScope.launch(Dispatchers.IO) {
            val minBuf = AudioTrack.getMinBufferSize(
                24_000,
                AudioFormat.CHANNEL_OUT_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
            ).coerceAtLeast(8192)

            val track = AudioTrack.Builder()
                .setAudioAttributes(
                    AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                        .build(),
                )
                .setAudioFormat(
                    AudioFormat.Builder()
                        .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                        .setSampleRate(24_000)
                        .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                        .build(),
                )
                .setBufferSizeInBytes(minBuf * 2)
                .setTransferMode(AudioTrack.MODE_STREAM)
                .build()

            activeAudioTrack = track
            track.play()

            var totalBytesWritten = 0L
            val leadSilence = ByteArray(PreBufferMath.silenceByteCountForMs(PreBufferMath.LEADING_SILENCE_MS))
            if (leadSilence.isNotEmpty()) {
                val leadWritten = track.write(leadSilence, 0, leadSilence.size, AudioTrack.WRITE_BLOCKING)
                if (leadWritten > 0) {
                    totalBytesWritten += leadWritten
                }
            }

            val resultJson = KokikaiNative.nativeSynthesizeStream(
                text = text,
                voiceId = voice.id,
                lang = langParts.getOrNull(0).orEmpty(),
                country = langParts.getOrNull(1).orEmpty(),
                speed = 1.0f,
                callback = PcmStreamCallback { chunk ->
                    if (activeAudioTrack !== track) {
                        false
                    } else {
                        val written = track.write(chunk, 0, chunk.size, AudioTrack.WRITE_BLOCKING)
                        if (written > 0) {
                            totalBytesWritten += written
                        }
                        written >= 0
                    }
                },
            )

            runCatching {
                if (activeAudioTrack === track && totalBytesWritten > 0L) {
                    val trailSilence = ByteArray(PreBufferMath.silenceByteCountForMs(PreBufferMath.TRAILING_SILENCE_MS))
                    if (trailSilence.isNotEmpty()) {
                        val trailWritten = track.write(trailSilence, 0, trailSilence.size, AudioTrack.WRITE_BLOCKING)
                        if (trailWritten > 0) {
                            totalBytesWritten += trailWritten
                        }
                    }
                    track.stop()
                    val targetFrames = PreBufferMath.framesForPcm16MonoBytes(totalBytesWritten)
                    val deadlineMs = System.currentTimeMillis() + PreBufferMath.drainTimeoutMs(targetFrames)
                    while (activeAudioTrack === track && System.currentTimeMillis() < deadlineMs) {
                        val playedFrames = track.playbackHeadPosition.toLong() and 0xFFFF_FFFFL
                        if (playedFrames >= targetFrames) break
                        Thread.sleep(15)
                    }
                }
                track.release()
            }
            if (activeAudioTrack === track) {
                activeAudioTrack = null
            }

            val result = runCatching {
                json.decodeFromString<SynthesisResultDto>(resultJson)
            }.getOrNull()

            _uiState.update { state ->
                state.copy(
                    playingVoiceId = if (state.playingVoiceId == voice.id) null else state.playingVoiceId,
                    previewStatsText = if (result?.ok == true) {
                        TtsLocaleMapper.formatPreviewStats(result.ttfaMs, result.rtf)
                    } else {
                        result?.error
                    },
                )
            }
        }
    }

    fun stopPreview() {
        KokikaiNative.nativeStopSynthesis()
        val track = activeAudioTrack
        activeAudioTrack = null
        if (track != null) {
            runCatching {
                track.pause()
                track.flush()
                track.release()
            }
        }
        _uiState.update { it.copy(playingVoiceId = null) }
    }

    override fun onCleared() {
        stopPreview()
        super.onCleared()
    }
}
