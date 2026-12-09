package de.kokikaitts.android.tts

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import de.kokikaitts.android.ui.MainActivity

class InstallVoiceDataActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val launch = Intent(this, MainActivity::class.java).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        }
        startActivity(launch)
        setResult(RESULT_OK)
        finish()
    }
}
