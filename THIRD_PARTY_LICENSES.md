# Third-Party Licenses & Attributions

This project builds upon or downloads the following third-party components, libraries, models, and assets.

## Bundled / Linked Software Components

| Component / Asset | Location / Integration | Author / Source | License |
| :--- | :--- | :--- | :--- |
| **eSpeak NG** (`1.52.0`) | Cloned & built at build time via `scripts/build-espeak-ng.sh`; loaded via FFI (`libespeak-ng.so`) and bundled into Android APK (`espeak-ng-data`) | eSpeak NG Project (`https://github.com/espeak-ng/espeak-ng`) | `GPL-3.0-or-later` |
| **ONNX Runtime for Android** (`1.24.3`) | Gradle dependency in `android/app/build.gradle.kts` (`com.microsoft.onnxruntime:onnxruntime-android`) | Microsoft Corporation (`https://github.com/microsoft/onnxruntime`) | `MIT` |
| **AndroidX, Jetpack Compose & Kotlin Libraries** | Gradle dependencies in `android/app/build.gradle.kts` | Google / JetBrains | `Apache-2.0` |
| **Gradle Wrapper** | `android/gradlew`, `android/gradlew.bat`, `android/gradle/wrapper/` | Gradle Inc. (`https://gradle.org`) | `Apache-2.0` |
| **Rust Dependencies** | `Cargo.toml`, `rust/*/Cargo.toml`, `Cargo.lock` (`tokio`, `serde`, `reqwest`, `ort`, `jni`, `libloading`, `zip`, `regex-lite`, `webpki-roots`, etc.) | Respective crate authors (`https://crates.io`) | Predominantly `MIT` / `Apache-2.0`, `ISC`, `MPL-2.0` (`webpki-roots`) |

> [!NOTE]
> For a complete, machine-generated bill of materials of all transitive Rust crates in `Cargo.lock`, run `cargo license` or `cargo deny list` locally.

## Runtime-Downloaded TTS Models (Not Included in Repository)

No model weights are distributed in this Git repository. Models and voice packs are downloaded directly by the user at runtime from Hugging Face (see `rust/kokikai-core/src/catalog.rs`). Each model is subject to its respective upstream license:

| Model / Voice Pack | Upstream Source | Upstream License (verify on model card) |
| :--- | :--- | :--- |
| **Kokoro-82M v1.0 (ONNX)** | `https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX` | `Apache-2.0` |
| **Kyutai Pocket TTS (without voice cloning)** | `https://huggingface.co/kyutai/pocket-tts-without-voice-cloning` | `CC-BY-4.0` |
| **Pocket TTS ONNX exports** | `https://huggingface.co/KevinAHM/pocket-tts-onnx` | See upstream Hugging Face model card |
| **German Kokoro Community Fine-Tunes** (`df_anna`, `df_kerstin`, `df_victoria`, `dm_martin`) | `ovas10`, `crane-local-ai`, `Benjamin-Wegener`, `Godelaune` on Hugging Face | See respective upstream Hugging Face model cards |

## Visual Assets

| Asset | Location in Repo | Origin / Notes |
| :--- | :--- | :--- |
| **Kokikai App Icon** | `assets/kokikai-icon.jpeg`, `android/app/src/main/res/mipmap-*/ic_launcher*.png` | Created with Google Gemini by the project author |

---

## License Texts & Notices

- The full text of the **GNU General Public License v3.0** (applying to Kokikai TTS and eSpeak NG) is provided in [`LICENSE`](./LICENSE).
- The **Apache License 2.0** applies to Gradle Wrapper and AndroidX/Kotlin components; see `https://www.apache.org/licenses/LICENSE-2.0`.
- The **MIT License** applies to ONNX Runtime for Android and permissive Rust crates; see `https://opensource.org/licenses/MIT`.
