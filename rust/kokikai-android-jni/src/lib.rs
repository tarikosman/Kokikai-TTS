use jni::objects::{JClass, JObject, JString, JValue};
use jni::sys::{jboolean, jfloat, jint, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use once_cell::sync::OnceCell;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Mutex;

use kokikai_core::catalog::ModelPrecision;
use kokikai_core::TtsRuntime;

static RUNTIME: OnceCell<TtsRuntime> = OnceCell::new();
static LAST_INIT_ERROR: Mutex<Option<String>> = Mutex::new(None);

#[derive(Serialize)]
struct MultiVoiceSaveResultJson {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Serialize)]
struct SynthesisResultJson {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    voice_id: Option<String>,
    ttfa_ms: u64,
    total_inference_ms: u64,
    audio_duration_ms: u64,
    rtf: f32,
    chunk_count: usize,
}

fn init_logger() {
    #[cfg(target_os = "android")]
    {
        android_logger::init_once(
            android_logger::Config::default()
                .with_max_level(log::LevelFilter::Info)
                .with_tag("KokikaiRust"),
        );
    }
}

fn get_str(env: &mut JNIEnv, s: &JString) -> String {
    if s.is_null() {
        return String::new();
    }
    env.get_string(s).map(|js| js.into()).unwrap_or_default()
}

fn to_jstring(env: &mut JNIEnv, text: &str) -> jstring {
    env.new_string(text)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeInit(
    mut env: JNIEnv,
    _class: JClass,
    files_dir: JString,
    native_lib_dir: JString,
    espeak_data_dir: JString,
) -> jboolean {
    init_logger();

    if RUNTIME.get().is_some() {
        return JNI_TRUE;
    }

    let files = PathBuf::from(get_str(&mut env, &files_dir));
    let libs = PathBuf::from(get_str(&mut env, &native_lib_dir));
    let espeak_data = PathBuf::from(get_str(&mut env, &espeak_data_dir));

    let ort_path = libs.join("libonnxruntime.so");
    let espeak_path = libs.join("libespeak-ng.so");

    match TtsRuntime::init(files, ort_path, espeak_path, espeak_data) {
        Ok(rt) => {
            if let Some(warn) = rt.phonemizer_warning() {
                *LAST_INIT_ERROR.lock().unwrap() = Some(warn.to_string());
            } else {
                *LAST_INIT_ERROR.lock().unwrap() = None;
            }
            let _ = RUNTIME.set(rt);
            log::info!("TtsRuntime initialized successfully");
            JNI_TRUE
        }
        Err(e) => {
            let msg = format!("TtsRuntime init failed: {e}");
            log::error!("{msg}");
            *LAST_INIT_ERROR.lock().unwrap() = Some(msg);
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeGetLastInitError(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let msg = LAST_INIT_ERROR
        .lock()
        .unwrap()
        .clone()
        .unwrap_or_default();
    to_jstring(&mut env, &msg)
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeGetCatalogJson(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let Some(rt) = RUNTIME.get() else {
        return to_jstring(&mut env, "{\"preferred_precision\":\"q8\",\"total_disk_bytes\":0,\"voices\":[]}");
    };
    let json = serde_json::to_string(&rt.catalog_status()).unwrap_or_else(|_| "{}".to_string());
    to_jstring(&mut env, &json)
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeGetInstalledVoicesJson(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let Some(rt) = RUNTIME.get() else {
        return to_jstring(&mut env, "[]");
    };
    let json = serde_json::to_string(&rt.installed_voices()).unwrap_or_else(|_| "[]".to_string());
    to_jstring(&mut env, &json)
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeGetLanguageStatusJson(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let Some(rt) = RUNTIME.get() else {
        return to_jstring(&mut env, "{\"available_locales\":[],\"unavailable_locales\":[]}");
    };
    let json =
        serde_json::to_string(&rt.language_data_status()).unwrap_or_else(|_| "{}".to_string());
    to_jstring(&mut env, &json)
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeIsLanguageAvailable(
    mut env: JNIEnv,
    _class: JClass,
    lang: JString,
    country: JString,
    variant: JString,
) -> jint {
    let Some(rt) = RUNTIME.get() else {
        return kokikai_core::catalog::LANG_NOT_SUPPORTED;
    };
    let l = get_str(&mut env, &lang);
    let c = get_str(&mut env, &country);
    let v = get_str(&mut env, &variant);
    rt.is_language_available(&l, &c, &v)
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeLoadLanguage(
    mut env: JNIEnv,
    _class: JClass,
    lang: JString,
    country: JString,
    variant: JString,
) -> jint {
    let Some(rt) = RUNTIME.get() else {
        return kokikai_core::catalog::LANG_NOT_SUPPORTED;
    };
    let l = get_str(&mut env, &lang);
    let c = get_str(&mut env, &country);
    let v = get_str(&mut env, &variant);
    rt.load_language(&l, &c, &v)
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeLoadVoice(
    mut env: JNIEnv,
    _class: JClass,
    voice_id: JString,
) -> jboolean {
    let Some(rt) = RUNTIME.get() else {
        return JNI_FALSE;
    };
    let vid = get_str(&mut env, &voice_id);
    match rt.load_voice(&vid) {
        Ok(()) => JNI_TRUE,
        Err(e) => {
            log::error!("nativeLoadVoice('{vid}') failed: {e}");
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeSynthesizeStream(
    mut env: JNIEnv,
    _class: JClass,
    text: JString,
    voice_id: JString,
    lang: JString,
    country: JString,
    speed: jfloat,
    callback: JObject,
) -> jstring {
    let Some(rt) = RUNTIME.get() else {
        let err = SynthesisResultJson {
            ok: false,
            error: Some("Runtime not initialized".to_string()),
            voice_id: None,
            ttfa_ms: 0,
            total_inference_ms: 0,
            audio_duration_ms: 0,
            rtf: 0.0,
            chunk_count: 0,
        };
        return to_jstring(&mut env, &serde_json::to_string(&err).unwrap());
    };

    let text_str = get_str(&mut env, &text);
    let voice_str = get_str(&mut env, &voice_id);
    let lang_str = get_str(&mut env, &lang);
    let country_str = get_str(&mut env, &country);

    let res = rt.synthesize_stream(&text_str, &voice_str, &lang_str, &country_str, speed, |pcm_bytes| {
        if callback.is_null() {
            return false;
        }
        let Ok(jarr) = env.byte_array_from_slice(pcm_bytes) else {
            return false;
        };
        let call_res = env.call_method(
            &callback,
            "onAudioChunk",
            "([B)Z",
            &[JValue::Object(&JObject::from(jarr))],
        );
        match call_res {
            Ok(v) => v.z().unwrap_or(false),
            Err(e) => {
                log::error!("JNI onAudioChunk callback error: {e}");
                let _ = env.exception_clear();
                false
            }
        }
    });

    let payload = match res {
        Ok(stats) => SynthesisResultJson {
            ok: true,
            error: None,
            voice_id: Some(stats.voice_id),
            ttfa_ms: stats.ttfa_ms,
            total_inference_ms: stats.total_inference_ms,
            audio_duration_ms: stats.audio_duration_ms,
            rtf: stats.rtf,
            chunk_count: stats.chunk_count,
        },
        Err(e) => SynthesisResultJson {
            ok: false,
            error: Some(e.to_string()),
            voice_id: None,
            ttfa_ms: 0,
            total_inference_ms: 0,
            audio_duration_ms: 0,
            rtf: 0.0,
            chunk_count: 0,
        },
    };
    let json = serde_json::to_string(&payload).unwrap_or_else(|_| "{\"ok\":false}".to_string());
    to_jstring(&mut env, &json)
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeStopSynthesis(
    _env: JNIEnv,
    _class: JClass,
) {
    if let Some(rt) = RUNTIME.get() {
        rt.stop_synthesis();
    }
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeDownloadVoice(
    mut env: JNIEnv,
    _class: JClass,
    voice_id: JString,
    precision: JString,
    callback: JObject,
) -> jboolean {
    let Some(rt) = RUNTIME.get() else {
        return JNI_FALSE;
    };
    let vid = get_str(&mut env, &voice_id);
    let prec_str = get_str(&mut env, &precision);
    let req_prec = if prec_str.trim().is_empty() {
        None
    } else {
        Some(ModelPrecision::from_str_lossy(&prec_str))
    };

    let jvm = match env.get_java_vm() {
        Ok(vm) => vm,
        Err(e) => {
            log::error!("Failed to get JavaVM: {e}");
            return JNI_FALSE;
        }
    };
    let Ok(global_cb) = env.new_global_ref(&callback) else {
        return JNI_FALSE;
    };

    let res = rt.download_voice(&vid, req_prec, move |prog| {
        if let Ok(mut cb_env) = jvm.attach_current_thread() {
            if let (Ok(jvid), Ok(jstage)) = (
                cb_env.new_string(&prog.voice_id),
                cb_env.new_string(&prog.stage),
            ) {
                let _ = cb_env.call_method(
                    &global_cb,
                    "onProgress",
                    "(Ljava/lang/String;Ljava/lang/String;JJI)V",
                    &[
                        JValue::Object(&JObject::from(jvid)),
                        JValue::Object(&JObject::from(jstage)),
                        JValue::Long(prog.bytes_downloaded as i64),
                        JValue::Long(prog.total_bytes as i64),
                        JValue::Int(prog.percent as i32),
                    ],
                );
                let _ = cb_env.exception_clear();
            }
        }
    });

    match res {
        Ok(()) => JNI_TRUE,
        Err(e) => {
            log::error!("nativeDownloadVoice('{vid}') failed: {e}");
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeCancelDownload(
    mut env: JNIEnv,
    _class: JClass,
    voice_id: JString,
) {
    if let Some(rt) = RUNTIME.get() {
        let vid = get_str(&mut env, &voice_id);
        rt.cancel_download(&vid);
    }
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeDeleteVoice(
    mut env: JNIEnv,
    _class: JClass,
    voice_id: JString,
) -> jboolean {
    let Some(rt) = RUNTIME.get() else {
        return JNI_FALSE;
    };
    let vid = get_str(&mut env, &voice_id);
    match rt.delete_voice(&vid) {
        Ok(true) => JNI_TRUE,
        Ok(false) => JNI_FALSE,
        Err(e) => {
            log::error!("nativeDeleteVoice('{vid}') failed: {e}");
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeSetDefaultVoice(
    mut env: JNIEnv,
    _class: JClass,
    locale: JString,
    voice_id: JString,
) -> jboolean {
    let Some(rt) = RUNTIME.get() else {
        return JNI_FALSE;
    };
    let loc = get_str(&mut env, &locale);
    let vid = get_str(&mut env, &voice_id);
    match rt.set_default_voice(&loc, &vid) {
        Ok(true) => JNI_TRUE,
        _ => JNI_FALSE,
    }
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeSetPreferredPrecision(
    mut env: JNIEnv,
    _class: JClass,
    precision: JString,
) -> jboolean {
    let Some(rt) = RUNTIME.get() else {
        return JNI_FALSE;
    };
    let prec = ModelPrecision::from_str_lossy(&get_str(&mut env, &precision));
    match rt.set_preferred_precision(prec) {
        Ok(()) => JNI_TRUE,
        Err(e) => {
            log::error!("nativeSetPreferredPrecision failed: {e}");
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeLoadLexiconJson(
    mut env: JNIEnv,
    _class: JClass,
    json: JString,
) -> jboolean {
    let Some(rt) = RUNTIME.get() else {
        return JNI_FALSE;
    };
    let payload = get_str(&mut env, &json);
    match rt.load_lexicon_json(&payload) {
        Ok(_) => JNI_TRUE,
        Err(e) => {
            log::error!("nativeLoadLexiconJson failed: {e}");
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeGetCustomMappingsJson(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let Some(rt) = RUNTIME.get() else {
        return to_jstring(&mut env, "{}");
    };
    let json = serde_json::to_string(&rt.custom_mappings()).unwrap_or_else(|_| "{}".to_string());
    to_jstring(&mut env, &json)
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeSetCustomMappingsForLang(
    mut env: JNIEnv,
    _class: JClass,
    lang: JString,
    mappings_json: JString,
) -> jboolean {
    let Some(rt) = RUNTIME.get() else {
        return JNI_FALSE;
    };
    let lang_str = get_str(&mut env, &lang);
    let payload = get_str(&mut env, &mappings_json);
    let parsed: Vec<kokikai_core::custom_mappings::CustomMapping> =
        match serde_json::from_str(&payload) {
            Ok(v) => v,
            Err(e) => {
                log::error!("nativeSetCustomMappingsForLang invalid JSON: {e}");
                return JNI_FALSE;
            }
        };
    match rt.set_custom_mappings_for_lang(&lang_str, parsed) {
        Ok(()) => JNI_TRUE,
        Err(e) => {
            log::error!("nativeSetCustomMappingsForLang failed: {e}");
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeGetMultiVoiceConfigJson(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let Some(rt) = RUNTIME.get() else {
        return to_jstring(
            &mut env,
            "{\"enabled\":{},\"sequences\":{},\"orphans\":[]}",
        );
    };
    let json = serde_json::to_string(&rt.multi_voice_config())
        .unwrap_or_else(|_| "{\"enabled\":{},\"sequences\":{},\"orphans\":[]}".to_string());
    to_jstring(&mut env, &json)
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeSetMultiVoiceEnabled(
    mut env: JNIEnv,
    _class: JClass,
    engine: JString,
    enabled: jboolean,
) -> jboolean {
    let Some(rt) = RUNTIME.get() else {
        return JNI_FALSE;
    };
    let eng = get_str(&mut env, &engine);
    match rt.set_multi_voice_enabled(&eng, enabled == JNI_TRUE) {
        Ok(()) => JNI_TRUE,
        Err(e) => {
            log::error!("nativeSetMultiVoiceEnabled('{eng}') failed: {e}");
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeSetMultiVoiceSequences(
    mut env: JNIEnv,
    _class: JClass,
    voice_id: JString,
    sequences_json: JString,
) -> jstring {
    let Some(rt) = RUNTIME.get() else {
        let err = MultiVoiceSaveResultJson {
            ok: false,
            error: Some("Runtime not initialized".to_string()),
        };
        return to_jstring(&mut env, &serde_json::to_string(&err).unwrap());
    };
    let vid = get_str(&mut env, &voice_id);
    let payload = get_str(&mut env, &sequences_json);
    let parsed: Vec<String> = match serde_json::from_str(&payload) {
        Ok(v) => v,
        Err(e) => {
            let err = MultiVoiceSaveResultJson {
                ok: false,
                error: Some(format!("Ungültiges JSON: {e}")),
            };
            return to_jstring(&mut env, &serde_json::to_string(&err).unwrap());
        }
    };
    let res = match rt.set_multi_voice_sequences_for_voice(&vid, parsed) {
        Ok(()) => MultiVoiceSaveResultJson {
            ok: true,
            error: None,
        },
        Err(msg) => MultiVoiceSaveResultJson {
            ok: false,
            error: Some(msg),
        },
    };
    let json = serde_json::to_string(&res).unwrap_or_else(|_| "{\"ok\":false}".to_string());
    to_jstring(&mut env, &json)
}

#[no_mangle]
pub extern "system" fn Java_de_kokikaitts_android_KokikaiNative_nativeClearOrphanMultiVoiceSequences(
    _env: JNIEnv,
    _class: JClass,
) -> jint {
    let Some(rt) = RUNTIME.get() else {
        return 0;
    };
    match rt.clear_orphan_multi_voice_sequences() {
        Ok(count) => count as jint,
        Err(e) => {
            log::error!("nativeClearOrphanMultiVoiceSequences failed: {e}");
            0
        }
    }
}
