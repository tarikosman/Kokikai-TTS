# Kokikai TTS (Rust Core)

Eine offline-fähige **Android Text-to-Speech (TTS) Engine**, die **Kokoro-82M** und **Kyutai Pocket TTS** in einer gemeinsamen Architektur vereint. Die gesamte Kernlogik (Stimmenkatalog, Online-Downloader, Speicherverwaltung, Text- und Zahlennormalisierung, IPA-Phonemisierung, ONNX-Inferenz und lückenloses 24-kHz-PCM-Streaming) ist in **Rust** (`kokikai-core`, `kokikai-android-jni`) implementiert.

## Zum Namen „Kokikai“

Der Name **Kokikai** verbindet die beiden integrierten TTS-Engines **Kokoro** und **Kyutai** – und verweist zugleich auf **Kokikai (光気会)**, einen von Shuji Maruyama begründeten Aikido-Stil (*„Schule des strahlenden Ki“*). Kokikai betont Natürlichkeit, Entspannung und Minimalismus nach dem Leitmotiv **„minimaler Aufwand für maximale Wirkung“** (*minimum effort for maximum effect*). Genau dieses Prinzip verfolgt auch Kokikai TTS: natürliche, entspannte Sprachausgabe direkt auf dem Smartphone bei minimalem Ressourcenbedarf und niedriger Latenz.

## Highlights

- **Multi-Engine-Architektur**:
  - **Kokoro-82M**: Mehrsprachiges Basismodell (**Q8 ~92 MB** oder **FP16 ~163 MB**) sowie deutsche Community-Fine-Tunes (`df_kerstin`, `dm_martin`, `df_anna`, `df_victoria`) mit `espeak-ng`-IPA-Phonemisierung.
  - **Kyutai Pocket TTS**: Mehrsprachige Pocket-TTS-Modelle (Deutsch, Englisch, Französisch, Spanisch, Italienisch, Portugiesisch) mit SentencePiece-Tokenizer und `safetensors`-Voice-States.
- **System-TTS-Engine**: Registriert sich als Android `TextToSpeechService` (API 29–36+, getestet für 16-KB-Page-Size auf **Google Pixel 9 / Android 15–17**).
- **Online-Stimmen-Manager (Material 3)**: Filterung nach Engine und Sprache, Download-Manager, Standardstimme pro Sprache sowie konfigurierbarer Hörbuch-Satz-Puffer.
- **Lückenlose Wiedergabe (Gapless Playback) & Performance**:
  - Adaptives Satz-Chunking und Producer-Consumer-Pipelining
  - RMS-Stille-Trimmen + kontextabhängige Pausen + 8-ms-Crossfade an Blockübergängen (`24 kHz`, 16-Bit PCM Mono)
  - XNNPACK Execution Provider & 4-Thread-Performance-Core-Konfiguration für Pixel 9 / Tensor G4

## Voraussetzungen

- Rust Toolchain (`rustup target add aarch64-linux-android`)
- Android SDK + NDK `28.2.13676358` (`ANDROID_HOME` gesetzt)
- `cmake`, `ninja`, `git`, `jdk` 17+

## Build & Installation

```bash
# 1. Rust-Unit-Tests ausführen
cargo test --workspace

# 2. Android-Unit-Tests ausführen
(cd android && ./gradlew testDebugUnitTest)

# 3. espeak-ng, Rust-JNI-Core (arm64-v8a) und Debug-APK bauen
./scripts/build-android.sh

# 4. Auf Pixel 9 / Android-Gerät installieren
adb install -r android/app/build/outputs/apk/debug/app-debug.apk
```

Für einen vollständigen Clean-Rebuild inklusive Kopie nach `./kokikai-tts.apk`:

```bash
./rebuild-apk.sh
```

## Aktivierung auf dem Smartphone

1. **Kokikai TTS** öffnen und gewünschte Stimmen (z. B. Deutsch und Englisch) herunterladen.
2. Auf **Android TTS-Einstellungen** tippen (oder *Systemeinstellungen → Bedienungshilfen / System → Text-zu-Sprache-Ausgabe*).
3. **Kokikai TTS** als bevorzugte Engine auswählen und im Systemdialog die gewünschte Sprache/Stimme wählen.

## Lizenz

Copyright (C) 2026 Tarig Osman

Dieses Projekt steht unter der **GNU General Public License v3.0 oder neuer (`GPL-3.0-or-later`)** – vollständiger Lizenztext siehe [`LICENSE`](./LICENSE). Eine Übersicht der verwendeten Drittanbieter-Komponenten, Laufzeit-Modelle und Assets findet sich in [`THIRD_PARTY_LICENSES.md`](./THIRD_PARTY_LICENSES.md).

## Hinweis zu Projektcharakter & Haftung

Dieses Repository ist ein rein privates, unentgeltliches Freizeit- und Open-Source-Projekt ohne kommerzielle Absicht. Die Bereitstellung erfolgt wie besehen („as is“) im Rahmen der jeweiligen Open-Source-Lizenz; es besteht kein Anspruch auf Support, Wartung, Fehlerbehebung oder Eignung für einen bestimmten Zweck.
