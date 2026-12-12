package com.xlsxrefine.app.ui.screens

import androidx.compose.foundation.*
import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import com.xlsxrefine.app.data.NativeBridge
import com.xlsxrefine.app.domain.*
import com.xlsxrefine.app.ui.viewmodels.WorkbookViewModel
import kotlinx.coroutines.*
import org.json.JSONObject

@Composable
fun SettingsScreen(vm: WorkbookViewModel) {
    var index by remember {
        mutableIntStateOf(
            providers.indexOfFirst { it.id == vm.config.optString("provider") }.coerceAtLeast(0)
        )
    }
    val provider = providers[index]
    val settings = remember(index) { vm.store.read(provider.id) }
    var api by remember(index) { mutableStateOf(settings.optString("api_key")) }
    var model by remember(index) { mutableStateOf(settings.optString("model")) }
    var rate by remember(index) { mutableStateOf(settings.optDouble("usd_idr_rate").toString()) }
    var tokens by remember(index) { mutableFloatStateOf(settings.optInt("max_tokens").toFloat()) }
    var menu by remember(index) { mutableStateOf(false) }
    var models by remember(index) { mutableStateOf(provider.models) }
    var search by remember(index) { mutableStateOf("") }
    val scope = rememberCoroutineScope()
    var saved by remember(index, api, model, tokens, rate) { mutableStateOf(false) }
    Column(Modifier.fillMaxSize()) {
        ScrollableTabRow(index) {
            providers.forEachIndexed { i, p ->
                Tab(i == index, { index = i }, text = { Text(p.label) })
            }
        }
        Column(
            Modifier.verticalScroll(rememberScrollState()).padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            OutlinedTextField(
                api,
                { api = it },
                Modifier.fillMaxWidth(),
                label = { Text("API key") },
                visualTransformation = PasswordVisualTransformation(),
                singleLine = true,
            )
            OutlinedTextField(
                model,
                { model = it },
                Modifier.fillMaxWidth(),
                label = { Text("Model ID") },
                singleLine = true,
            )
            if (provider.id == "openrouter") {
                OutlinedTextField(search, { search = it }, label = { Text("Search models") })
                TextButton({
                    scope.launch {
                        try {
                            val list = withContext(Dispatchers.IO) { NativeBridge.models(api) }
                            models = list.objects().map { it.getString("id") }
                            menu = true
                        } catch (e: Exception) {
                            vm.error = e.message
                        }
                    }
                }) {
                    Text("Sync models & pricing")
                }
            }
            Box {
                OutlinedButton({ menu = true }) { Text("Choose model") }
                DropdownMenu(menu, { menu = false }, modifier = Modifier.heightIn(max = 320.dp)) {
                    models
                        .filter { it.contains(search, true) }
                        .take(100)
                        .forEach { m ->
                            DropdownMenuItem(
                                text = { Text(m) },
                                onClick = {
                                    model = m
                                    menu = false
                                },
                            )
                        }
                }
            }
            if (provider.id == "agnes") {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    listOf("default", "think", "fast").forEach { mode ->
                        FilterChip(
                            selected =
                                if (mode == "default") !model.contains(':')
                                else model.endsWith(":" + mode),
                            onClick = {
                                model =
                                    model.substringBefore(':') +
                                        if (mode == "default") "" else ":" + mode
                            },
                            label = { Text(mode) },
                        )
                    }
                }
            }
            Text("Token budget · ${tokens.toInt()}")
            Slider(tokens, { tokens = it }, valueRange = 1000f..128000f)
            OutlinedTextField(
                rate,
                { rate = it },
                label = { Text("IDR per USD") },
                singleLine = true,
            )
            Button(
                enabled = model.isNotBlank() && (rate.toDoubleOrNull() ?: 0.0) > 0 && !vm.busy,
                onClick = {
                    val c =
                        JSONObject(settings.toString())
                            .put("api_key", api.trim())
                            .put("model", model.trim())
                            .put("max_tokens", tokens.toInt())
                            .put("usd_idr_rate", rate.toDouble())
                    vm.store.save(c)
                    vm.config = c
                    saved = true
                },
            ) {
                Text(if (saved) "Settings saved" else "Save settings")
            }
        }
    }
}
