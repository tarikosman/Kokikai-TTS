package de.kokikaitts.android.tts

import java.util.Locale

object TtsLocaleMapper {

    fun localeFromIso3(iso3Lang: String, iso3Country: String): Locale {
        val lang = when (iso3Lang.lowercase(Locale.ROOT)) {
            "deu", "de", "ger" -> "de"
            "eng", "en" -> "en"
            "spa", "es" -> "es"
            "fra", "fr", "fre" -> "fr"
            "ita", "it" -> "it"
            "por", "pt" -> "pt"
            "hin", "hi" -> "hi"
            "jpn", "ja" -> "ja"
            "zho", "zh", "chi", "cmn" -> "zh"
            else -> iso3Lang.lowercase(Locale.ROOT)
        }
        val country = when (iso3Country.uppercase(Locale.ROOT)) {
            "DEU", "DE", "AUT", "AT", "CHE", "CH" -> "DE"
            "USA", "US" -> "US"
            "GBR", "GB", "UK" -> "GB"
            "ESP", "ES" -> "ES"
            "FRA", "FR" -> "FR"
            "ITA", "IT" -> "IT"
            "BRA", "BR" -> "BR"
            "IND", "IN" -> "IN"
            "JPN", "JP" -> "JP"
            "CHN", "CN" -> "CN"
            else -> iso3Country.uppercase(Locale.ROOT)
        }
        return if (country.isNotEmpty()) Locale(lang, country) else Locale(lang)
    }

    fun sampleTextForLanguage(lang: String?, country: String?): String {
        val normLang = lang.orEmpty().lowercase(Locale.ROOT)
        val normCountry = country.orEmpty().uppercase(Locale.ROOT)
        return when (normLang) {
            "de", "deu", "ger" ->
                "Hallo! Dies ist ein Beispiel für die lokale Sprachausgabe mit Kokikai TTS auf Android."
            "en", "eng" -> if (normCountry == "GB" || normCountry == "GBR") {
                "Hello! This is a British English voice running locally with Kokikai TTS on Android."
            } else {
                "Hello! This is a local Kokikai TTS voice running smoothly on Android."
            }
            "es", "spa" -> "¡Hola! Esta es una demostración de síntesis de voz local con Kokikai TTS en Android."
            "fr", "fra", "fre" -> "Bonjour ! Ceci est un exemple de synthèse vocale locale avec Kokikai TTS sur Android."
            "it", "ita" -> "Ciao! Questo è un esempio di sintesi vocale locale con Kokikai TTS su Android."
            "pt", "por" -> "Olá! Este é um exemplo de síntese de voz local com Kokikai TTS no Android."
            "hi", "hin" -> "नमस्ते! यह एंड्रॉइड पर कोकिकाई टीटीएस के साथ स्थानीय आवाज का एक उदाहरण है।"
            "ja", "jpn" -> "こんにちは。これはアンドロイド上で動作するローカル音声合成のサンプルです。"
            "zh", "zho", "chi", "cmn" -> "你好！这是在安卓设备上本地运行的语音合成示例。"
            else -> "Hello! This is a local Kokikai TTS voice running smoothly on Android."
        }
    }

    fun formatBytes(bytes: Long): String {
        if (bytes <= 0L) return "0 MB"
        val mb = bytes / (1024.0 * 1024.0)
        return if (mb >= 100.0) {
            String.format(Locale.US, "%.0f MB", mb)
        } else if (mb >= 1.0) {
            String.format(Locale.US, "%.1f MB", mb)
        } else {
            val kb = bytes / 1024.0
            String.format(Locale.US, "%.0f KB", kb)
        }
    }

    fun formatPreviewStats(ttfaMs: Long, rtf: Float): String {
        return String.format(Locale.US, "TTFA %d ms • RTF %.2fx", ttfaMs, rtf)
    }

    fun resolveRequestVoiceId(voiceName: String?, variant: String?): String {
        return voiceName?.takeIf { it.isNotBlank() }
            ?: variant?.takeIf { it.isNotBlank() }
            ?: ""
    }
}
