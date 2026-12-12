package com.xlsxrefine.app.ui.screens

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.xlsxrefine.app.domain.objects
import com.xlsxrefine.app.ui.viewmodels.WorkbookViewModel

@Composable
fun InspectorScreen(vm: WorkbookViewModel) {
    val sheets = vm.profile?.optJSONArray("sheets")?.objects().orEmpty()
    if (sheets.isEmpty()) return
    var index by remember(vm.current) { mutableIntStateOf(0) }
    val sheet = sheets[index]
    val issues = sheet.getJSONObject("issues")
    Column {
        ScrollableTabRow(index) {
            sheets.forEachIndexed { i, s ->
                Tab(
                    selected = i == index,
                    onClick = { index = i },
                    text = { Text(s.getString("name")) },
                )
            }
        }
        LazyColumn(
            contentPadding = PaddingValues(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            item {
                val severity =
                    issues.keys().asSequence().sumOf { issues.getJSONArray(it).optInt(0) }
                val cells =
                    (sheet.optInt("rows").toDouble() * sheet.optInt("columns_used")).coerceAtLeast(
                        1.0
                    )
                Text(
                    "Health  ${(100-100*severity/cells).toInt().coerceIn(0,100)}/100",
                    style = MaterialTheme.typography.headlineSmall,
                )
                Text(
                    "Header row ${sheet.optInt("header_row")} · ${sheet.optInt("rows")} rows × ${sheet.optInt("columns_used")} columns"
                )
            }
            items(issues.keys().asSequence().toList()) { name ->
                val a = issues.getJSONArray(name)
                Text(
                    "${a.optInt(0)}  ·  " +
                        name.replace(Regex("([a-z])([A-Z])"), "$1 $2") +
                        "  " +
                        a.optJSONArray(1).toString(),
                    color = MaterialTheme.colorScheme.secondary,
                )
            }
            item { Text("Column schema", style = MaterialTheme.typography.titleLarge) }
            items(sheet.getJSONArray("columns").objects()) { col ->
                var expanded by remember(col) { mutableStateOf(false) }
                OutlinedCard(
                    onClick = { expanded = !expanded },
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(Modifier.padding(16.dp)) {
                        Text(
                            col.optString("column") + "  ·  " + col.optString("header"),
                            style = MaterialTheme.typography.titleMedium,
                        )
                        Text(col.optString("semantic_type"))
                        if (expanded) {
                            Text(
                                "${col.optInt("null_count")} empty · ${col.optInt("unique_count")} unique · ${col.optInt("duplicate_count")} duplicates"
                            )
                            Text(col.getJSONArray("samples").toString())
                        }
                    }
                }
            }
        }
    }
}
