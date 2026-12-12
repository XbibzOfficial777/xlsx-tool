package com.xlsxrefine.app.ui.screens

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.xlsxrefine.app.domain.objects
import com.xlsxrefine.app.ui.viewmodels.WorkbookViewModel
import org.json.JSONObject

@Composable
fun DiffList(diff: JSONObject) {
    LazyColumn {
        diff.optJSONArray("warnings")?.let { warnings ->
            items(warnings.length()) { index ->
                Text(warnings.getString(index), color = MaterialTheme.colorScheme.error)
            }
        }
        items(diff.optJSONArray("samples")?.objects().orEmpty()) { r ->
            ListItem(
                headlineContent = { Text(r.optString("sheet") + " · " + r.optString("coord")) },
                supportingContent = {
                    Text(
                        "${r.optString("old_value")} → ${r.optString("new_value")}\n${r.optString("old_format")} → ${r.optString("new_format")}"
                    )
                },
            )
            HorizontalDivider()
        }
    }
}

@Composable
fun AgentChatScreen(vm: WorkbookViewModel) {
    var text by remember { mutableStateOf("") }
    Column(
        Modifier.fillMaxSize().padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Text(vm.current?.name.orEmpty(), style = MaterialTheme.typography.titleMedium)
        Row(
            Modifier.horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            listOf(
                    "Rapikan Otomatis Semua",
                    "Standarisasi Tanggal & Rupiah",
                    "Hapus Duplikat & Baris Kosong",
                    "Unmerge & Rapikan Header",
                )
                .forEach {
                    AssistChip(onClick = { vm.send(it) }, enabled = !vm.busy, label = { Text(it) })
                }
        }
        LazyColumn(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            items(vm.messages) { m ->
                Text(
                    m.role,
                    color = MaterialTheme.colorScheme.primary,
                    style = MaterialTheme.typography.labelLarge,
                )
                Text(m.text)
            }
            items(vm.trace) { Text(it, style = MaterialTheme.typography.bodySmall) }
            vm.diff?.let {
                item {
                    Text(
                        "${it.optInt("cells_modified")} cells in preview",
                        style = MaterialTheme.typography.labelLarge,
                    )
                }
            }
        }
        OutlinedTextField(
            text,
            { text = it },
            modifier = Modifier.fillMaxWidth(),
            label = { Text("Ask about this workbook") },
            maxLines = 4,
        )
        Button(
            onClick = {
                vm.send(text)
                text = ""
            },
            enabled = text.isNotBlank() && !vm.busy,
        ) {
            Text("Send")
        }
    }
}
