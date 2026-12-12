package com.xlsxrefine.app.ui.viewmodels

import android.app.Application
import android.net.Uri
import android.provider.OpenableColumns
import androidx.compose.runtime.*
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.xlsxrefine.app.data.*
import com.xlsxrefine.app.domain.*
import java.io.File
import java.util.UUID
import java.util.concurrent.CompletableFuture
import java.util.concurrent.atomic.AtomicReference
import kotlinx.coroutines.*
import org.json.*
import uniffi.xlsxrefine_core.AgentProgressCallback

class WorkbookViewModel(private val app: Application) : AndroidViewModel(app) {
    val store = SecureKeyStore(app)
    var config by mutableStateOf(store.read())
    var current by mutableStateOf<Workbook?>(null)
    var original by mutableStateOf<Workbook?>(null)
    var profile by mutableStateOf<JSONObject?>(null)
    var busy by mutableStateOf(false)
    var error by mutableStateOf<String?>(null)
    var diff by mutableStateOf<JSONObject?>(null)
    var approval by mutableStateOf<JSONObject?>(null)
    var exportReady by mutableStateOf<Workbook?>(null)
    var receipt by mutableStateOf<JSONObject?>(null)
    val messages = mutableStateListOf<Message>()
    val trace = mutableStateListOf<String>()
    val recent = mutableStateListOf<Workbook>()
    private val historyPrefs = app.getSharedPreferences("workbooks", 0)
    @Volatile private var closed = false
    private val decision = AtomicReference<CompletableFuture<Boolean>?>(null)
    private var history = JSONArray()
    private val folder = File(app.cacheDir, "workbooks").apply { mkdirs() }

    init {
        recent.addAll(
            JSONArray(historyPrefs.getString("recent", "[]"))
                .objects()
                .map { Workbook(it.getString("path"), it.getString("name")) }
                .filter { File(it.path).isFile }
        )
        viewModelScope.launch(Dispatchers.IO) {
            runCatching { NativeBridge.initialize(app.filesDir) }
                .onFailure { withContext(Dispatchers.Main) { error = it.message } }
        }
    }

    private fun remember(book: Workbook) {
        recent.removeAll { it.path == book.path }
        recent.add(0, book)
        while (recent.size > 20) recent.removeAt(recent.lastIndex)
        historyPrefs
            .edit()
            .putString(
                "recent",
                JSONArray(recent.map { JSONObject().put("path", it.path).put("name", it.name) })
                    .toString(),
            )
            .apply()
    }

    private fun work(block: suspend () -> Unit) {
        if (busy) return
        busy = true
        viewModelScope.launch {
            try {
                block()
            } catch (e: Exception) {
                error = e.message ?: "Workbook operation failed"
            } finally {
                busy = false
            }
        }
    }

    private suspend fun select(book: Workbook) {
        val inspected = withContext(Dispatchers.IO) { NativeBridge.inspect(book.path) }
        profile = inspected
        current = book
        original = book
        history = JSONArray()
        messages.clear()
        trace.clear()
        diff = null
        receipt = null
        remember(book)
    }

    fun open(book: Workbook) = work { select(book) }

    fun import(uri: Uri) = work {
        val book =
            withContext(Dispatchers.IO) {
                val name =
                    app.contentResolver
                        .query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
                        ?.use { if (it.moveToFirst()) it.getString(0) else null } ?: "Workbook.xlsx"
                val f = File(folder, UUID.randomUUID().toString() + ".xlsx")
                try {
                    requireNotNull(app.contentResolver.openInputStream(uri)).use { input ->
                        f.outputStream().use { input.copyTo(it) }
                    }
                    Workbook(f.path, name)
                } catch (e: Exception) {
                    f.delete()
                    throw e
                }
            }
        select(book)
    }

    fun export(book: Workbook, uri: Uri) =
        viewModelScope.launch {
            try {
                withContext(Dispatchers.IO) {
                    File(book.path).inputStream().use { input ->
                        requireNotNull(app.contentResolver.openOutputStream(uri, "wt")).use {
                            input.copyTo(it)
                        }
                    }
                }
            } catch (e: Exception) {
                error = e.message
            }
        }

    fun decide(apply: Boolean) {
        approval = null
        decision.getAndSet(null)?.complete(apply)
    }

    override fun onCleared() {
        closed = true
        decision.getAndSet(null)?.complete(false)
        super.onCleared()
    }

    fun send(instruction: String) {
        val book = current ?: return
        if (instruction.isBlank() || busy) return
        if (config.optString("api_key").isBlank()) {
            error = "Add an API key in Settings."
            return
        }
        work {
            messages.add(Message("You", instruction))
            trace.clear()
            diff = null
            val output = File(folder, UUID.randomUUID().toString() + ".xlsx")
            val cfg = JSONObject(config.toString()).put("history", history)
            val cb =
                object : AgentProgressCallback {
                    override fun onEvent(kind: String, payload: String) {
                        viewModelScope.launch(Dispatchers.Main) {
                            when (kind) {
                                "Thinking" ->
                                    trace.add(
                                        "Inspecting workbook · step " +
                                            JSONObject(payload).optInt("step")
                                    )
                                "ToolCallStarted" ->
                                    trace.add(
                                        JSONTokener(payload)
                                            .nextValue()
                                            .toString()
                                            .replace('_', ' ')
                                    )
                                "DiffReady" -> diff = JSONObject(payload).getJSONObject("diff")
                                "Usage" -> receipt = JSONObject(payload)
                            }
                        }
                    }

                    override fun confirm(details: String): Boolean {
                        val pending = CompletableFuture<Boolean>()
                        decision.set(pending)
                        if (closed) {
                            decision.compareAndSet(pending, null)
                            return false
                        }
                        viewModelScope.launch(Dispatchers.Main) { approval = JSONObject(details) }
                        return pending.get()
                    }
                }
            val result =
                withContext(Dispatchers.IO) {
                    NativeBridge.initialize(app.filesDir)
                    NativeBridge.run(book.path, output.path, instruction, cfg, cb)
                }
            history = result.getJSONArray("history")
            messages.add(Message("XlsxRefine", result.optString("summary")))
            if (result.optBoolean("committed")) {
                val saved =
                    Workbook(output.path, book.name.substringBeforeLast('.') + ".cleaned.xlsx")
                profile = withContext(Dispatchers.IO) { NativeBridge.inspect(saved.path) }
                original = book
                current = saved
                remember(saved)
                exportReady = saved
            }
        }
    }
}
