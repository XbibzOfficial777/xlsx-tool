package com.xlsxrefine.app.data

import android.content.Context
import androidx.security.crypto.EncryptedSharedPreferences
import androidx.security.crypto.MasterKey
import com.xlsxrefine.app.domain.providers
import org.json.JSONObject

class SecureKeyStore(context: Context) {
    private val key =
        MasterKey.Builder(context).setKeyScheme(MasterKey.KeyScheme.AES256_GCM).build()
    private val prefs =
        EncryptedSharedPreferences.create(
            context,
            "provider-settings",
            key,
            EncryptedSharedPreferences.PrefKeyEncryptionScheme.AES256_SIV,
            EncryptedSharedPreferences.PrefValueEncryptionScheme.AES256_GCM,
        )

    fun active() = prefs.getString("active", "codex") ?: "codex"

    fun read(id: String = active()): JSONObject {
        val default = providers.first { it.id == id }
        return JSONObject(prefs.getString(id, null) ?: "{}").apply {
            put("provider", id)
            if (!has("model")) put("model", default.models.first())
            if (!has("max_tokens")) put("max_tokens", 32000)
            if (!has("usd_idr_rate")) put("usd_idr_rate", 16000)
        }
    }

    fun save(settings: JSONObject) {
        val id = settings.getString("provider")
        prefs.edit().putString(id, settings.toString()).putString("active", id).apply()
    }
}
