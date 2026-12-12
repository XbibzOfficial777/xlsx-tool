package com.xlsxrefine.app.ui.screens

import androidx.compose.foundation.*
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import com.xlsxrefine.app.data.NativeBridge
import com.xlsxrefine.app.domain.objects
import com.xlsxrefine.app.ui.viewmodels.WorkbookViewModel
import kotlinx.coroutines.*
import org.json.JSONArray

@Composable
fun SheetPreviewScreen(vm: WorkbookViewModel) {
    val sheets = vm.profile?.optJSONArray("sheets")?.objects().orEmpty()
    if (sheets.isEmpty()) return
    var index by remember(vm.current) { mutableIntStateOf(0) }
    var first by remember(index) { mutableIntStateOf(1) }
    val sheet = sheets[index]
    val name = sheet.getString("name")
    var rows by remember { mutableStateOf(JSONArray()) }
    var before by remember { mutableStateOf(JSONArray()) }
    val scroll = rememberScrollState()
    val samples =
        vm.diff
            ?.optJSONArray("samples")
            ?.objects()
            .orEmpty()
            .filter { it.optString("sheet") == name }
            .associateBy { it.optString("coord") }
    LaunchedEffect(vm.current, name, first) {
        try {
            val book = vm.current ?: return@LaunchedEffect
            val pair =
                withContext(Dispatchers.IO) {
                    val current = NativeBridge.slice(book.path, name, first)
                    val old =
                        vm.original
                            ?.takeIf { it.path != book.path }
                            ?.let { NativeBridge.slice(it.path, name, first) } ?: current
                    current to old
                }
            rows = pair.first
            before = pair.second
        } catch (e: Exception) {
            vm.error = e.message
        }
    }
    Column {
        ScrollableTabRow(index) {
            sheets.forEachIndexed { i, s ->
                Tab(i == index, { index = i }, text = { Text(s.getString("name")) })
            }
        }
        Row(
            Modifier.fillMaxWidth().padding(8.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            TextButton({ first = (first - 60).coerceAtLeast(1) }, enabled = first > 1) {
                Text("Previous")
            }
            Text("Rows $first–${(first+59).coerceAtMost(sheet.optInt("rows"))}")
            TextButton({ first += 60 }, enabled = first + 59 < sheet.optInt("rows")) {
                Text("Next")
            }
        }
        Box(Modifier.fillMaxSize().horizontalScroll(scroll)) {
            LazyColumn {
                items(maxOf(rows.length(), before.length())) { r ->
                    val line = rows.optJSONArray(r) ?: JSONArray()
                    val old = before.optJSONArray(r) ?: JSONArray()
                    Row {
                        repeat(maxOf(line.length(), old.length())) { col ->
                            val cell = line.optJSONObject(col)
                            val prior = old.optJSONObject(col)
                            val at = (cell ?: prior)?.optString("coord").orEmpty()
                            fun display(c: org.json.JSONObject?): String =
                                if (c == null) ""
                                else if (!c.isNull("formula")) "=" + c.optString("formula")
                                else c.optString("value")
                            val changed = samples[at]
                            val previous = display(prior)
                            val value = display(cell)
                            val color =
                                when {
                                    previous != value && value.isEmpty() -> Color(0xFFF9DCDF)
                                    previous != value -> Color(0xFFD2EFE1)
                                    changed != null -> Color(0xFFFFE9B9)
                                    else -> MaterialTheme.colorScheme.surface
                                }
                            Column(
                                Modifier.width(150.dp)
                                    .heightIn(min = 65.dp)
                                    .border(0.5.dp, MaterialTheme.colorScheme.outlineVariant)
                                    .background(color)
                                    .padding(8.dp)
                            ) {
                                Text(at, style = MaterialTheme.typography.labelSmall)
                                if (previous != value)
                                    Text(previous, style = MaterialTheme.typography.bodySmall)
                                Text(value, maxLines = 3)
                            }
                        }
                    }
                }
            }
        }
    }
}
