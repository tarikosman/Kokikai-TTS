use futures_util::StreamExt;
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::io::AsyncWriteExt;

use crate::catalog::{find_voice, ModelPrecision};
use crate::error::{Result, TtsError};
use crate::storage::StorageManager;

#[derive(Debug, Clone, Serialize)]
pub struct DownloadProgress {
    pub voice_id: String,
    pub stage: String,
    pub bytes_downloaded: u64,
    pub total_bytes: u64,
    pub percent: u8,
}

pub struct DownloadManager {
    client: reqwest::Client,
    active_cancels: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl DownloadManager {
    pub fn new() -> Result<Self> {
        let client = reqwest::Client::builder()
            .user_agent("KokikaiTTS-Android/0.1")
            .connect_timeout(Duration::from_secs(20))
            .build()
            .map_err(|e| TtsError::DownloadFailed {
                url: "client".to_string(),
                reason: e.to_string(),
            })?;
        Ok(Self {
            client,
            active_cancels: Mutex::new(HashMap::new()),
        })
    }

    pub fn cancel_download(&self, voice_id: &str) {
        if let Some(flag) = self.active_cancels.lock().unwrap().get(voice_id) {
            flag.store(true, Ordering::Relaxed);
        }
    }

    pub async fn download_voice<F>(
        &self,
        storage: &StorageManager,
        voice_id: &str,
        requested_precision: Option<ModelPrecision>,
        mut on_progress: F,
    ) -> Result<()>
    where
        F: FnMut(DownloadProgress) + Send,
    {
        let voice = find_voice(voice_id).ok_or_else(|| TtsError::UnknownVoice(voice_id.to_string()))?;
        let precision = storage.effective_precision_for(voice.model_pack, requested_precision);

        let cancel_flag = Arc::new(AtomicBool::new(false));
        {
            let mut guard = self.active_cancels.lock().unwrap();
            if let Some(prev) = guard.insert(voice_id.to_string(), cancel_flag.clone()) {
                prev.store(true, Ordering::Relaxed);
            }
        }

        let res = self
            .download_voice_inner(storage, voice, precision, &cancel_flag, &mut on_progress)
            .await;

        self.active_cancels.lock().unwrap().remove(voice_id);
        res
    }

    async fn download_voice_inner<F>(
        &self,
        storage: &StorageManager,
        voice: &'static crate::catalog::VoiceSpec,
        precision: ModelPrecision,
        cancel: &AtomicBool,
        on_progress: &mut F,
    ) -> Result<()>
    where
        F: FnMut(DownloadProgress) + Send,
    {
        // 1. Download base ONNX model (single file for Kokoro or 6-file bundle for Pocket TTS).
        let model_filename = voice.model_pack.model_filename(precision);
        if storage.model_file_path(voice.model_pack, precision).is_none() {
            if voice.model_pack.is_multi_file_bundle() {
                let bundle_dir = storage.models_dir().join(model_filename);
                tokio::fs::create_dir_all(&bundle_dir).await?;
                let files = voice.model_pack.bundle_files(precision);
                let total_bundle_bytes: u64 =
                    files.iter().map(|f| f.approx_size_bytes).sum::<u64>().max(1);
                let mut completed_bytes: u64 = 0;
                let mut actual_total: u64 = 0;

                for spec in files {
                    if cancel.load(Ordering::Relaxed) {
                        return Err(TtsError::DownloadCancelled(voice.id.to_string()));
                    }
                    let dest = bundle_dir.join(spec.filename);
                    if let Ok(meta) = tokio::fs::metadata(&dest).await {
                        if meta.len() >= 256 {
                            completed_bytes += spec.approx_size_bytes;
                            actual_total += meta.len();
                            continue;
                        }
                    }

                    let base_done = completed_bytes;
                    let bytes = self
                        .stream_file(
                            spec.url,
                            &dest,
                            voice.id,
                            "downloading_model",
                            spec.approx_size_bytes,
                            base_done,
                            total_bundle_bytes,
                            cancel,
                            on_progress,
                        )
                        .await?;
                    completed_bytes += spec.approx_size_bytes;
                    actual_total += bytes;
                }

                storage.record_model_installed(
                    voice.model_pack,
                    precision,
                    model_filename.to_string(),
                    actual_total,
                )?;
            } else {
                let model_dest = storage.models_dir().join(model_filename);
                let model_url = voice.model_pack.download_url(precision);
                let model_size_hint = voice.model_pack.approx_size_bytes(precision);

                let bytes = self
                    .stream_file(
                        model_url,
                        &model_dest,
                        voice.id,
                        "downloading_model",
                        model_size_hint,
                        0,
                        model_size_hint,
                        cancel,
                        on_progress,
                    )
                    .await?;

                storage.record_model_installed(
                    voice.model_pack,
                    precision,
                    model_filename.to_string(),
                    bytes,
                )?;
            }
        }

        if cancel.load(Ordering::Relaxed) {
            return Err(TtsError::DownloadCancelled(voice.id.to_string()));
        }

        // 2. Download voice embedding file (.bin, .npz, or .safetensors).
        let voice_dest = storage.voices_dir().join(voice.voice_filename);
        let voice_bytes = self
            .stream_file(
                voice.voice_url,
                &voice_dest,
                voice.id,
                "downloading_voice",
                voice.voice_size_bytes,
                0,
                voice.voice_size_bytes,
                cancel,
                on_progress,
            )
            .await?;

        let epoch_s = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        storage.record_voice_installed(voice, voice_bytes, epoch_s)?;

        on_progress(DownloadProgress {
            voice_id: voice.id.to_string(),
            stage: "completed".to_string(),
            bytes_downloaded: voice_bytes,
            total_bytes: voice_bytes,
            percent: 100,
        });

        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn stream_file<F>(
        &self,
        url: &str,
        dest: &Path,
        voice_id: &str,
        stage: &str,
        size_hint: u64,
        progress_offset: u64,
        aggregate_total: u64,
        cancel: &AtomicBool,
        on_progress: &mut F,
    ) -> Result<u64>
    where
        F: FnMut(DownloadProgress) + Send,
    {
        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|e| TtsError::DownloadFailed {
                url: url.to_string(),
                reason: e.to_string(),
            })?;

        if !response.status().is_success() {
            return Err(TtsError::DownloadFailed {
                url: url.to_string(),
                reason: format!("HTTP {}", response.status()),
            });
        }

        let file_total = response.content_length().unwrap_or(size_hint).max(1);
        let reported_total = aggregate_total.max(progress_offset + file_total).max(1);
        let tmp_path = part_path_for(dest);
        let mut file = tokio::fs::File::create(&tmp_path).await?;
        let mut downloaded: u64 = 0;
        let mut last_emit = Instant::now();
        let mut last_pct: u8 = 255;

        let mut stream = response.bytes_stream();
        while let Some(chunk_res) = stream.next().await {
            if cancel.load(Ordering::Relaxed) {
                drop(file);
                let _ = tokio::fs::remove_file(&tmp_path).await;
                return Err(TtsError::DownloadCancelled(voice_id.to_string()));
            }
            let chunk = chunk_res.map_err(|e| TtsError::DownloadFailed {
                url: url.to_string(),
                reason: e.to_string(),
            })?;
            file.write_all(&chunk).await?;
            downloaded += chunk.len() as u64;

            let agg_done = progress_offset.saturating_add(downloaded);
            let pct = ((agg_done.saturating_mul(100)) / reported_total).min(99) as u8;
            if pct != last_pct && last_emit.elapsed() >= Duration::from_millis(80) {
                last_pct = pct;
                last_emit = Instant::now();
                on_progress(DownloadProgress {
                    voice_id: voice_id.to_string(),
                    stage: stage.to_string(),
                    bytes_downloaded: agg_done,
                    total_bytes: reported_total,
                    percent: pct,
                });
            }
        }

        file.flush().await?;
        drop(file);

        if downloaded < 256 {
            let _ = tokio::fs::remove_file(&tmp_path).await;
            return Err(TtsError::DownloadFailed {
                url: url.to_string(),
                reason: format!("downloaded file unexpectedly small ({downloaded} bytes)"),
            });
        }

        tokio::fs::rename(&tmp_path, dest).await?;
        Ok(downloaded)
    }
}

fn part_path_for(dest: &Path) -> PathBuf {
    let mut os = dest.as_os_str().to_os_string();
    os.push(".part");
    PathBuf::from(os)
}
