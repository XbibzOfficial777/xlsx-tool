package com.xlsxrefine.app.ui.screens

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import com.xlsxrefine.app.domain.objects
import com.xlsxrefine.app.ui.viewmodels.AnalyticsViewModel

@Composable
fun TokenAnalyticsScreen(vm: AnalyticsViewModel, rate: Double) {
    var period by remember { mutableStateOf("30d") }
    LaunchedEffect(period) { vm.load(period) }
    val report = vm.report
    val t = report?.optJSONObject("totals")
    LazyColumn(
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                listOf("today", "7d", "30d", "all").forEach {
                    FilterChip(period == it, { period = it }, { Text(it) })
                }
            }
        }
        item {
            Text(
                "%,.0f tokens".format(t?.optDouble("total_tokens", 0.0) ?: 0.0),
                style = MaterialTheme.typography.headlineLarge,
            )
            val cost = t?.optDouble("estimated_cost_usd", 0.0) ?: 0.0
            Text("$%.4f · Rp %,.0f".format(cost, cost * rate))
            Text(
                "%.1f%% cache hits · %.1f tokens / 1,000 rows"
                    .format(
                        report?.optDouble("cache_hit_percent", 0.0) ?: 0.0,
                        report?.optDouble("tokens_per_1000_rows", 0.0) ?: 0.0,
                    )
            )
            if ((t?.optInt("unpriced_requests") ?: 0) > 0)
                Text("${t?.optInt("unpriced_requests")} requests without pricing")
        }
        val colors =
            listOf(Color(0xFF126653), Color(0xFF83BFA5), Color(0xFFB5742B), Color(0xFF647DAB))
        val groups = report?.optJSONObject("groups")?.optJSONObject("provider")
        if (groups != null) {
            item {
                Text("Tokens by provider", style = MaterialTheme.typography.titleLarge)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    listOf("Prompt", "Cached", "Reasoning", "Output").forEachIndexed { i, label ->
                        Text(label, color = colors[i], style = MaterialTheme.typography.labelMedium)
                    }
                }
            }
            val max =
                groups
                    .keys()
                    .asSequence()
                    .maxOfOrNull { groups.getJSONObject(it).optDouble("total_tokens") }
                    ?.coerceAtLeast(1.0) ?: 1.0
            items(groups.keys().asSequence().toList()) { k ->
                val g = groups.getJSONObject(k)
                Text(k)
                Canvas(Modifier.fillMaxWidth().height(18.dp)) {
                    var start = 0f
                    listOf(
                            g.optDouble("prompt_tokens"),
                            g.optDouble("cached_tokens"),
                            g.optDouble("reasoning_tokens"),
                            (g.optDouble("completion_tokens") - g.optDouble("reasoning_tokens"))
                                .coerceAtLeast(0.0),
                        )
                        .forEachIndexed { i, v ->
                            val width = (v / max * size.width).toFloat()
                            drawRect(colors[i], Offset(start, 0f), Size(width, size.height))
                            start += width
                        }
                }
            }
        }
        item { Text("Request history", style = MaterialTheme.typography.titleLarge) }
        val history = report?.optJSONArray("history")?.objects().orEmpty()
        if (history.isEmpty()) item { Text(vm.error ?: "No requests in this period.") }
        items(history) { r ->
            ListItem(
                headlineContent = { Text(r.optString("model_id")) },
                supportingContent = {
                    Text(
                        r.optString("timestamp_utc") +
                            " UTC · " +
                            r.optString("stage") +
                            "\n" +
                            r.optInt("total_tokens") +
                            " tokens · " +
                            r.optInt("latency_ms") +
                            " ms"
                    )
                },
            )
            HorizontalDivider()
        }
    }
}
