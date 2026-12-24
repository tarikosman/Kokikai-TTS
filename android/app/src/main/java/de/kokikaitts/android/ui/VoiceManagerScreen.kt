package de.kokikaitts.android.ui

import android.content.Intent
import android.net.Uri
import android.provider.Settings
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Download
import androidx.compose.material.icons.filled.Groups
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Star
import androidx.compose.material.icons.filled.Stop
import androidx.compose.material.icons.filled.Tune
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material.icons.outlined.StarBorder
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.ExposedDropdownMenuDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MenuAnchorType
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.PrimaryTabRow
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import de.kokikaitts.android.tts.TtsLocaleMapper
import de.kokikaitts.android.tts.TtsPrefs

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun VoiceManagerScreen(viewModel: VoiceViewModel) {
    val state by viewModel.uiState.collectAsStateWithLifecycle()
    val context = LocalContext.current
    val snackbarHostState = remember { SnackbarHostState() }
    var showPrecisionDialog by remember { mutableStateOf(false) }
    var selectedTab by remember { mutableStateOf(0) }

    LaunchedEffect(state.statusMessage) {
        val msg = state.statusMessage
        if (msg != null) {
            snackbarHostState.showSnackbar(msg)
            viewModel.clearStatusMessage()
        }
    }

    val engineOptions = remember(state.voices) {
        EngineCatalog.ALL.map { option ->
            val count = state.voices.count { it.engine == option.id }
            option.id to "${option.label} ($count)"
        }
    }

    val selectedEngineLabel = remember(engineOptions, state.selectedEngine) {
        engineOptions.firstOrNull { it.first == state.selectedEngine }?.second
            ?: EngineCatalog.labelFor(state.selectedEngine)
    }

    val engineFilteredVoices = remember(state.voices, state.selectedEngine) {
        state.voices.filter { it.engine == state.selectedEngine }
    }

    val languageFilters = remember(engineFilteredVoices) {
        val distinct = engineFilteredVoices
            .distinctBy { it.languageCode }
            .map { it.languageCode to it.languageLabel }
        listOf("ALL" to "Alle (${engineFilteredVoices.size})") + distinct
    }

    val filteredVoices = remember(engineFilteredVoices, state.selectedLanguageCode) {
        if (state.selectedLanguageCode == "ALL") {
            engineFilteredVoices
        } else {
            engineFilteredVoices.filter { it.languageCode == state.selectedLanguageCode }
        }
    }

    val installedCount = remember(state.voices) { state.voices.count { it.installed } }

    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Column {
                        Text("Kokikai TTS", maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(
                            text = "$installedCount Stimmen aktiv • ${TtsLocaleMapper.formatBytes(state.totalDiskBytes)} belegt",
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                },
                actions = {
                    IconButton(onClick = { showPrecisionDialog = true }) {
                        Icon(
                            imageVector = Icons.Default.Tune,
                            contentDescription = "Modellqualität wählen",
                        )
                    }
                    IconButton(
                        onClick = {
                            runCatching {
                                context.startActivity(Intent("com.android.settings.TTS_SETTINGS"))
                            }
                        },
                    ) {
                        Icon(
                            imageVector = Icons.Default.Settings,
                            contentDescription = "Android TTS-Einstellungen öffnen",
                        )
                    }
                },
            )
        },
        snackbarHost = { SnackbarHost(snackbarHostState) },
    ) { innerPadding ->
        val totalMappings = remember(state.customMappings) {
            state.customMappings.values.sumOf { it.size }
        }
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding),
        ) {
            EngineSelectorBar(
                selectedEngineLabel = selectedEngineLabel,
                engineOptions = engineOptions,
                onSelectEngine = viewModel::selectEngineFilter,
            )

            PrimaryTabRow(selectedTabIndex = selectedTab) {
                Tab(
                    selected = selectedTab == 0,
                    onClick = { selectedTab = 0 },
                    text = { Text("Stimmen") },
                )
                Tab(
                    selected = selectedTab == 1,
                    onClick = { selectedTab = 1 },
                    text = {
                        Text(if (totalMappings > 0) "Mappings ($totalMappings)" else "Mappings")
                    },
                )
            }

            if (selectedTab == 1) {
                MappingsTabContent(
                    selectedLanguage = state.selectedMappingLanguage,
                    allMappings = state.customMappings,
                    onSelectLanguage = viewModel::selectMappingLanguage,
                    onAddMapping = viewModel::addOrUpdateMapping,
                    onDeleteMapping = viewModel::deleteMapping,
                )
            } else {
                LazyColumn(
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(horizontal = 16.dp, vertical = 12.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
            item {
                EngineSetupCard(
                    preBufferSentences = state.preBufferSentences,
                    previewStats = state.previewStatsText,
                    customPreviewText = state.customPreviewText,
                    onSelectPreBuffer = viewModel::setPreBufferSentences,
                    onCustomPreviewChange = viewModel::updateCustomPreviewText,
                    onOpenBatterySettings = {
                        runCatching {
                            val appSettingsIntent = Intent(
                                Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                                Uri.parse("package:${context.packageName}"),
                            )
                            context.startActivity(appSettingsIntent)
                        }
                    },
                )
            }

            item {
                MultiVoiceEngineToggleCard(
                    engineLabel = EngineCatalog.labelFor(state.selectedEngine),
                    enabled = state.multiVoiceEnabled[state.selectedEngine] == true,
                    onToggle = { enabled ->
                        viewModel.setMultiVoiceEnabled(state.selectedEngine, enabled)
                    },
                )
            }

            if (state.orphanMultiVoiceVoices.isNotEmpty()) {
                item {
                    OrphanMultiVoiceWarningCard(
                        orphanVoiceIds = state.orphanMultiVoiceVoices,
                        onClearOrphans = viewModel::clearOrphanMultiVoiceSequences,
                    )
                }
            }

            item {
                LazyRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    items(languageFilters, key = { it.first }) { (code, label) ->
                        FilterChip(
                            selected = state.selectedLanguageCode == code,
                            onClick = { viewModel.selectLanguageFilter(code) },
                            label = { Text(label) },
                        )
                    }
                }
            }

            item {
                Text(
                    text = "Stimmen online herunterladen (${filteredVoices.size})",
                    style = MaterialTheme.typography.titleSmall,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }

            if (state.isLoading) {
                item {
                    Card(modifier = Modifier.fillMaxWidth()) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(16.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            CircularProgressIndicator(modifier = Modifier.size(24.dp), strokeWidth = 2.5.dp)
                            Text("Initialisiere TTS-Engine & Stimmenkatalog…")
                        }
                    }
                }
            } else if (state.initError != null || state.voices.isEmpty()) {
                item {
                    Card(
                        modifier = Modifier.fillMaxWidth(),
                        colors = CardDefaults.cardColors(
                            containerColor = MaterialTheme.colorScheme.errorContainer,
                        ),
                    ) {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(16.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Text(
                                text = "Stimmenkatalog konnte nicht geladen werden",
                                style = MaterialTheme.typography.titleSmall,
                                fontWeight = FontWeight.SemiBold,
                                color = MaterialTheme.colorScheme.onErrorContainer,
                            )
                            Text(
                                text = state.initError ?: "Keine Stimmen im Katalog gefunden.",
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onErrorContainer,
                            )
                            Button(onClick = { viewModel.retryInit() }) {
                                Text("Erneut versuchen")
                            }
                        }
                    }
                }
            } else {
                val multiVoiceActiveForEngine = state.multiVoiceEnabled[state.selectedEngine] == true
                items(filteredVoices, key = { it.id }) { voice ->
                    VoiceCard(
                        voice = voice,
                        download = state.activeDownloads[voice.id],
                        isPlaying = state.playingVoiceId == voice.id,
                        multiVoiceActiveForEngine = multiVoiceActiveForEngine,
                        multiVoiceSequences = state.multiVoiceSequences[voice.id].orEmpty(),
                        isMultiVoiceExpanded = state.expandedMultiVoiceVoiceId == voice.id,
                        onDownload = { viewModel.downloadVoice(voice.id) },
                        onCancelDownload = { viewModel.cancelDownload(voice.id) },
                        onPreview = { viewModel.previewVoice(voice) },
                        onSetDefault = { viewModel.setDefaultVoice(voice) },
                        onDelete = { viewModel.deleteVoice(voice.id) },
                        onToggleMultiVoice = { viewModel.toggleMultiVoiceExpanded(voice.id) },
                        onAddSequence = { seq -> viewModel.addMultiVoiceSequence(voice.id, seq) },
                        onDeleteSequence = { seq -> viewModel.deleteMultiVoiceSequence(voice.id, seq) },
                    )
                }
            }
                }
            }
        }
    }

    if (showPrecisionDialog) {
        PrecisionDialog(
            currentPrecision = state.preferredPrecision,
            onSelect = { prec ->
                viewModel.setPreferredPrecision(prec)
                showPrecisionDialog = false
            },
            onDismiss = { showPrecisionDialog = false },
        )
    }
}

@Composable
private fun EngineSetupCard(
    preBufferSentences: Int,
    previewStats: String?,
    customPreviewText: String,
    onSelectPreBuffer: (Int) -> Unit,
    onCustomPreviewChange: (String) -> Unit,
    onOpenBatterySettings: () -> Unit,
) {
    Card(
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.secondaryContainer.copy(alpha = 0.55f),
        ),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(
                    text = "Hörbuch-Puffer (Pre-Buffering für Moon+ Reader & E-Books)",
                    style = MaterialTheme.typography.labelLarge,
                    fontWeight = FontWeight.Medium,
                )
                Text(
                    text = "Synthetisiert ganze Sätze asynchron im Voraus für lückenloses Vorlesen. Empfohlen: 2 Sätze (mit Q8/INT8-Stimme).",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                LazyRow(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    items(TtsPrefs.VALID_BUFFER_SENTENCES, key = { it }) { count ->
                        val chipLabel = when (count) {
                            0 -> "Aus"
                            1 -> "1 Satz"
                            else -> "$count Sätze"
                        }
                        FilterChip(
                            selected = preBufferSentences == count,
                            onClick = { onSelectPreBuffer(count) },
                            label = { Text(chipLabel) },
                        )
                    }
                }
                OutlinedButton(
                    onClick = onOpenBatterySettings,
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                ) {
                    Text("Akku-Optimierung deaktivieren (App-Info)")
                }
            }

            OutlinedTextField(
                value = customPreviewText,
                onValueChange = onCustomPreviewChange,
                modifier = Modifier.fillMaxWidth(),
                label = { Text("Optionaler Testtext (auch mehrzeilig für Gapless-Test)") },
                maxLines = 3,
            )

            if (!previewStats.isNullOrBlank()) {
                Surface(
                    shape = MaterialTheme.shapes.small,
                    color = MaterialTheme.colorScheme.surface,
                ) {
                    Text(
                        text = previewStats,
                        style = MaterialTheme.typography.labelMedium,
                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                    )
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun EngineSelectorBar(
    selectedEngineLabel: String,
    engineOptions: List<Pair<String, String>>,
    onSelectEngine: (String) -> Unit,
) {
    var expanded by remember { mutableStateOf(false) }

    ExposedDropdownMenuBox(
        expanded = expanded,
        onExpandedChange = { expanded = it },
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp, vertical = 8.dp),
    ) {
        OutlinedTextField(
            value = selectedEngineLabel,
            onValueChange = {},
            readOnly = true,
            label = { Text("TTS-Engine") },
            trailingIcon = {
                ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded)
            },
            singleLine = true,
            modifier = Modifier
                .menuAnchor(MenuAnchorType.PrimaryNotEditable)
                .fillMaxWidth(),
        )
        ExposedDropdownMenu(
            expanded = expanded,
            onDismissRequest = { expanded = false },
        ) {
            engineOptions.forEach { (engineId, label) ->
                DropdownMenuItem(
                    text = { Text(label) },
                    onClick = {
                        onSelectEngine(engineId)
                        expanded = false
                    },
                )
            }
        }
    }
}

@Composable
private fun MultiVoiceEngineToggleCard(
    engineLabel: String,
    enabled: Boolean,
    onToggle: (Boolean) -> Unit,
) {
    Card(
        modifier = Modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.45f),
        ),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Icon(
                imageVector = Icons.Default.Groups,
                contentDescription = null,
                tint = if (enabled) {
                    MaterialTheme.colorScheme.primary
                } else {
                    MaterialTheme.colorScheme.onSurfaceVariant
                },
            )
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = "Multi-Voice ($engineLabel)",
                    style = MaterialTheme.typography.labelLarge,
                    fontWeight = FontWeight.Medium,
                )
                Text(
                    text = if (enabled) {
                        "Aktiv – Stimmen wechseln bei ihren Aktivierungssequenzen."
                    } else {
                        "Deaktiviert – Aktivierungssequenzen bleiben gespeichert, werden aber nicht angewendet."
                    },
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            Switch(
                checked = enabled,
                onCheckedChange = onToggle,
            )
        }
    }
}

@Composable
private fun OrphanMultiVoiceWarningCard(
    orphanVoiceIds: List<String>,
    onClearOrphans: () -> Unit,
) {
    Card(
        modifier = Modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.errorContainer.copy(alpha = 0.85f),
        ),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Icon(
                    imageVector = Icons.Default.Warning,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.onErrorContainer,
                )
                Text(
                    text = "Multi-Voice-Konfiguration für nicht vorhandene Stimmen",
                    style = MaterialTheme.typography.labelLarge,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onErrorContainer,
                )
            }
            Text(
                text = "Folgende Stimmen sind nicht installiert und werden ignoriert: ${orphanVoiceIds.joinToString(", ")}",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onErrorContainer,
            )
            OutlinedButton(
                onClick = onClearOrphans,
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
            ) {
                Text("Konfigurationen für fehlende Stimmen löschen")
            }
        }
    }
}

@Composable
private fun VoiceCard(
    voice: VoiceStatusDto,
    download: ActiveDownloadState?,
    isPlaying: Boolean,
    multiVoiceActiveForEngine: Boolean,
    multiVoiceSequences: List<String>,
    isMultiVoiceExpanded: Boolean,
    onDownload: () -> Unit,
    onCancelDownload: () -> Unit,
    onPreview: () -> Unit,
    onSetDefault: () -> Unit,
    onDelete: () -> Unit,
    onToggleMultiVoice: () -> Unit,
    onAddSequence: (String) -> Unit,
    onDeleteSequence: (String) -> Unit,
) {
    val totalDownloadBytes = if (voice.modelInstalled) {
        voice.voiceSizeBytes
    } else {
        voice.modelSizeBytes + voice.voiceSizeBytes
    }
    var newSequenceInput by remember(voice.id) { mutableStateOf("") }

    Card(
        modifier = Modifier.fillMaxWidth(),
        elevation = CardDefaults.cardElevation(defaultElevation = 1.dp),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = voice.displayName,
                        style = MaterialTheme.typography.titleMedium,
                        fontWeight = FontWeight.SemiBold,
                    )
                    val genderLabel = if (voice.gender == "female") "Weiblich" else "Männlich"
                    Text(
                        text = "${voice.languageLabel} • $genderLabel • ${voice.id}",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Text(
                        text = voice.modelPack,
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }

                if (download != null) {
                    IconButton(onClick = onCancelDownload) {
                        Icon(
                            imageVector = Icons.Default.Close,
                            contentDescription = "Download abbrechen",
                        )
                    }
                } else if (!voice.installed) {
                    FilledTonalButton(
                        onClick = onDownload,
                        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                    ) {
                        Icon(
                            imageVector = Icons.Default.Download,
                            contentDescription = "Stimme herunterladen",
                            modifier = Modifier.size(18.dp),
                        )
                        Spacer(modifier = Modifier.width(6.dp))
                        Text("Laden • ${TtsLocaleMapper.formatBytes(totalDownloadBytes)}")
                    }
                }
            }

            if (download == null && voice.installed) {
                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.5f))
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        IconButton(onClick = onPreview) {
                            Icon(
                                imageVector = if (isPlaying) Icons.Default.Stop else Icons.Default.PlayArrow,
                                contentDescription = if (isPlaying) "Wiedergabe stoppen" else "Stimme testen",
                                tint = MaterialTheme.colorScheme.primary,
                            )
                        }
                        IconButton(onClick = onSetDefault) {
                            Icon(
                                imageVector = if (voice.isDefaultForLocale) {
                                    Icons.Default.Star
                                } else {
                                    Icons.Outlined.StarBorder
                                },
                                contentDescription = "Als Standardsprache wählen",
                                tint = if (voice.isDefaultForLocale) {
                                    MaterialTheme.colorScheme.primary
                                } else {
                                    MaterialTheme.colorScheme.onSurfaceVariant
                                },
                            )
                        }
                        IconButton(onClick = onToggleMultiVoice) {
                            Icon(
                                imageVector = Icons.Default.Groups,
                                contentDescription = "Multi-Voice Aktivierungssequenzen",
                                tint = if (isMultiVoiceExpanded || multiVoiceSequences.isNotEmpty()) {
                                    MaterialTheme.colorScheme.primary
                                } else {
                                    MaterialTheme.colorScheme.onSurfaceVariant
                                },
                            )
                        }
                        if (multiVoiceSequences.isNotEmpty()) {
                            Surface(
                                shape = MaterialTheme.shapes.extraSmall,
                                color = if (multiVoiceActiveForEngine) {
                                    MaterialTheme.colorScheme.primaryContainer
                                } else {
                                    MaterialTheme.colorScheme.surfaceVariant
                                },
                            ) {
                                Text(
                                    text = "${multiVoiceSequences.size}",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = if (multiVoiceActiveForEngine) {
                                        MaterialTheme.colorScheme.onPrimaryContainer
                                    } else {
                                        MaterialTheme.colorScheme.onSurfaceVariant
                                    },
                                    modifier = Modifier.padding(horizontal = 6.dp, vertical = 2.dp),
                                )
                            }
                        }
                    }

                    IconButton(onClick = onDelete) {
                        Icon(
                            imageVector = Icons.Default.Delete,
                            contentDescription = "Stimme löschen",
                        )
                    }
                }

                if (isMultiVoiceExpanded) {
                    Surface(
                        shape = MaterialTheme.shapes.small,
                        color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.35f),
                    ) {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(10.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Text(
                                text = "Aktivierungssequenzen",
                                style = MaterialTheme.typography.labelLarge,
                                fontWeight = FontWeight.SemiBold,
                            )
                            Text(
                                text = if (multiVoiceActiveForEngine) {
                                    "Wechselt ab dem Auftreten einer Sequenz auf diese Stimme (vor Custom Mappings)."
                                } else {
                                    "Multi-Voice ist für diese Engine deaktiviert – Sequenzen werden gespeichert, aber aktuell nicht angewendet."
                                },
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )

                            if (multiVoiceSequences.isEmpty()) {
                                Text(
                                    text = "Keine Sequenzen hinterlegt (z. B. [ oder ]).",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            } else {
                                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                    multiVoiceSequences.forEach { seq ->
                                        Surface(
                                            shape = MaterialTheme.shapes.extraSmall,
                                            color = MaterialTheme.colorScheme.surface,
                                        ) {
                                            Row(
                                                modifier = Modifier
                                                    .fillMaxWidth()
                                                    .padding(start = 10.dp, end = 4.dp, top = 2.dp, bottom = 2.dp),
                                                verticalAlignment = Alignment.CenterVertically,
                                            ) {
                                                Text(
                                                    text = seq,
                                                    style = MaterialTheme.typography.bodyMedium.copy(
                                                        fontFamily = FontFamily.Monospace,
                                                        fontWeight = FontWeight.Medium,
                                                    ),
                                                    modifier = Modifier.weight(1f),
                                                )
                                                IconButton(
                                                    onClick = { onDeleteSequence(seq) },
                                                    modifier = Modifier.size(36.dp),
                                                ) {
                                                    Icon(
                                                        imageVector = Icons.Default.Delete,
                                                        contentDescription = "Aktivierungssequenz löschen",
                                                        modifier = Modifier.size(18.dp),
                                                    )
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                OutlinedTextField(
                                    value = newSequenceInput,
                                    onValueChange = { newSequenceInput = it },
                                    label = { Text("Sequenz") },
                                    placeholder = { Text("z. B. [ oder ]") },
                                    singleLine = true,
                                    modifier = Modifier.weight(1f),
                                )
                                FilledTonalButton(
                                    onClick = {
                                        if (newSequenceInput.isNotEmpty()) {
                                            onAddSequence(newSequenceInput)
                                            newSequenceInput = ""
                                        }
                                    },
                                    enabled = newSequenceInput.isNotEmpty(),
                                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 10.dp),
                                ) {
                                    Icon(
                                        imageVector = Icons.Default.Add,
                                        contentDescription = "Aktivierungssequenz hinzufügen",
                                        modifier = Modifier.size(18.dp),
                                    )
                                }
                            }
                        }
                    }
                }
            }

            if (download != null) {
                val stageText = when (download.stage) {
                    "downloading_model" -> "Lade Sprachmodell… ${download.percent}%"
                    "downloading_voice" -> "Lade Stimmprofil… ${download.percent}%"
                    else -> "Vorbereiten…"
                }
                Text(
                    text = "$stageText (${TtsLocaleMapper.formatBytes(download.bytesDownloaded)} / ${TtsLocaleMapper.formatBytes(download.totalBytes)})",
                    style = MaterialTheme.typography.labelSmall,
                )
                LinearProgressIndicator(
                    progress = { (download.percent / 100f).coerceIn(0f, 1f) },
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(6.dp),
                )
            }
        }
    }
}

@Composable
private fun PrecisionDialog(
    currentPrecision: String,
    onSelect: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("ONNX-Modellqualität") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    RadioButton(
                        selected = currentPrecision == "q8",
                        onClick = { onSelect("q8") },
                    )
                    Column(modifier = Modifier.padding(start = 8.dp)) {
                        Text("Q8 Quantisiert (Empfohlen)", fontWeight = FontWeight.Medium)
                        Text(
                            "~88 MB • Schnellste Inferenz auf Pixel 9 / Tensor G4",
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    RadioButton(
                        selected = currentPrecision == "fp16",
                        onClick = { onSelect("fp16") },
                    )
                    Column(modifier = Modifier.padding(start = 8.dp)) {
                        Text("FP16 Halbpräzision", fontWeight = FontWeight.Medium)
                        Text(
                            "~156 MB • Maximale Klangtreue",
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) {
                Text("Schließen")
            }
        },
    )
}
