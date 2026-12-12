package com.xlsxrefine.app.ui.viewmodels

import android.app.Application
import androidx.compose.runtime.*
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.xlsxrefine.app.data.NativeBridge
import kotlinx.coroutines.*
import org.json.JSONObject

class AnalyticsViewModel(private val app: Application) : AndroidViewModel(app) {
    var report by mutableStateOf<JSONObject?>(null)
    var error by mutableStateOf<String?>(null)

    fun load(period: String) {
        viewModelScope.launch {
            try {
                report =
                    withContext(Dispatchers.IO) {
                        NativeBridge.initialize(app.filesDir)
                        NativeBridge.report(period)
                    }
            } catch (e: Exception) {
                error = e.message
            }
        }
    }
}
