package com.xlsxrefine.app.ui.screens

import android.content.Intent
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.*
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.core.content.FileProvider
import com.xlsxrefine.app.domain.*
import com.xlsxrefine.app.ui.viewmodels.WorkbookViewModel
import java.io.File

@Composable
fun HomeScreen(vm: WorkbookViewModel, nav: (String) -> Unit, export: (Workbook) -> Unit) {
    val picker =
        rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) {
            if (it != null) vm.import(it)
        }
    val ctx = LocalContext.current
    LazyColumn(
        contentPadding = PaddingValues(20.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        item {
            Text(
                vm.config.optString("provider").uppercase() +
                    "  ·  " +
                    vm.config.optString("model"),
                style = MaterialTheme.typography.labelLarge,
                color = MaterialTheme.colorScheme.primary,
            )
        }
        item {
            ElevatedCard(
                colors =
                    CardDefaults.elevatedCardColors(
                        containerColor = MaterialTheme.colorScheme.primaryContainer
                    ),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(Modifier.padding(22.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Icon(Icons.Outlined.TableChart, null, Modifier.size(36.dp))
                    Text("Open a workbook", style = MaterialTheme.typography.headlineMedium)
                    Button(enabled = !vm.busy, onClick = { picker.launch(arrayOf(XLSX)) }) {
                        Text("Choose .xlsx file")
                    }
                }
            }
        }
        vm.current?.let { book ->
            item {
                Text(book.name, style = MaterialTheme.typography.titleLarge)
                Text(
                    "${vm.profile?.optInt("sheet_count")} sheets",
                    style = MaterialTheme.typography.bodyMedium,
                )
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    OutlinedButton({ nav("inspect") }) { Text("Inspect") }
                    OutlinedButton({ nav("preview") }) { Text("Preview") }
                    Button({ nav("chat") }) { Text("Agent") }
                }
            }
        }
        vm.receipt?.let { r ->
            item {
                Text(
                    "Last run · ${r.optLong("total")} tokens · $%.4f"
                        .format(r.optDouble("cost_usd"))
                )
            }
        }
        if (vm.recent.isNotEmpty())
            item { Text("Recent workbooks", style = MaterialTheme.typography.titleMedium) }
        items(vm.recent, key = { it.path }) { book ->
            ListItem(
                headlineContent = {
                    TextButton(onClick = { vm.open(book) }, enabled = !vm.busy) { Text(book.name) }
                },
                trailingContent = {
                    Row {
                        IconButton(
                            onClick = {
                                val uri =
                                    FileProvider.getUriForFile(
                                        ctx,
                                        ctx.packageName + ".files",
                                        File(book.path),
                                    )
                                ctx.startActivity(
                                    Intent.createChooser(
                                        Intent(Intent.ACTION_SEND)
                                            .setType(XLSX)
                                            .putExtra(Intent.EXTRA_STREAM, uri)
                                            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION),
                                        "Share workbook",
                                    )
                                )
                            }
                        ) {
                            Icon(Icons.Outlined.Share, "Share " + book.name)
                        }
                        IconButton(onClick = { export(book) }) {
                            Icon(Icons.Outlined.FileDownload, "Export " + book.name)
                        }
                    }
                },
            )
        }
    }
}
