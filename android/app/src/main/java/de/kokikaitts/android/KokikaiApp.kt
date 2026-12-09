package de.kokikaitts.android

import android.app.Application
import android.content.Context
import android.util.Log
import java.io.File

class KokikaiApp : Application() {

    override fun onCreate() {
        super.onCreate()
        // Pre-initialize in background on app process start so UI & TTS service respond immediately.
        Thread {
            ensureInitialized(this)
        }.start()
    }

    companion object {
        private const val TAG = "KokikaiApp"
        private const val DATA_STAMP = "espeak-ng-1.52.0-v1"

        @Volatile
        private var initialized = false
        @Volatile
        var lastInitError: String? = null
            private set
        private val initLock = Any()

        fun ensureInitialized(context: Context): Boolean {
            if (initialized) return true
            synchronized(initLock) {
                if (initialized) return true
                return try {
                    val appContext = context.applicationContext
                    extractEspeakDataIfNeeded(appContext)
                    val ok = KokikaiNative.nativeInit(
                        filesDir = appContext.filesDir.absolutePath,
                        nativeLibDir = appContext.applicationInfo.nativeLibraryDir,
                        // espeak_ng_InitializePath expects the parent directory containing espeak-ng-data/
                        espeakDataDir = appContext.filesDir.absolutePath,
                    )
                    initialized = ok
                    val nativeMsg = runCatching { KokikaiNative.nativeGetLastInitError() }.getOrDefault("")
                    lastInitError = nativeMsg.takeIf { it.isNotBlank() }
                    if (!ok) {
                        Log.e(TAG, "KokikaiNative.nativeInit returned false: $lastInitError")
                    }
                    ok
                } catch (e: Throwable) {
                    val msg = "${e.javaClass.simpleName}: ${e.message ?: "Unbekannter Fehler"}"
                    lastInitError = msg
                    Log.e(TAG, "Failed to initialize Kokikai native runtime", e)
                    false
                }
            }
        }

        private fun extractEspeakDataIfNeeded(context: Context): File {
            val targetDir = File(context.filesDir, "espeak-ng-data")
            val stampFile = File(targetDir, ".version")
            if (stampFile.exists() && stampFile.readText().trim() == DATA_STAMP) {
                return targetDir
            }

            if (targetDir.exists()) {
                targetDir.deleteRecursively()
            }
            targetDir.mkdirs()

            val assets = context.assets
            val manifestLines = assets.open("espeak-ng-data/manifest.txt").bufferedReader().use {
                it.readLines()
            }

            val buffer = ByteArray(16 * 1024)
            for (relPath in manifestLines) {
                val trimmed = relPath.trim()
                if (trimmed.isEmpty() || trimmed == "manifest.txt") continue
                val outFile = File(targetDir, trimmed)
                outFile.parentFile?.mkdirs()
                assets.open("espeak-ng-data/$trimmed").use { input ->
                    outFile.outputStream().use { output ->
                        while (true) {
                            val read = input.read(buffer)
                            if (read <= 0) break
                            output.write(buffer, 0, read)
                        }
                    }
                }
            }

            stampFile.writeText(DATA_STAMP)
            return targetDir
        }
    }
}
