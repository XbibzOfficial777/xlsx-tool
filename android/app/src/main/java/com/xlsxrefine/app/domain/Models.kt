package com.xlsxrefine.app.domain

import org.json.JSONArray

const val XLSX = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"

fun JSONArray.objects() = (0 until length()).mapNotNull { optJSONObject(it) }

data class Workbook(val path: String, val name: String)

data class Message(val role: String, val text: String)

data class Provider(val id: String, val label: String, val models: List<String>)

val providers =
    listOf(
        Provider(
            "codex",
            "OpenAI Codex",
            listOf("gpt-4.1", "gpt-5.3-codex", "codex-mini-latest", "o4-mini"),
        ),
        Provider(
            "claude",
            "Claude Code",
            listOf("claude-sonnet-4-6", "claude-opus-4-6", "claude-haiku-4-5"),
        ),
        Provider(
            "agnes",
            "Agnes AI",
            listOf(
                "agnes-3.0-flash",
                "agnes-2.5-pro-alpha",
                "agnes-2.5-pro-theta",
                "agnes-2.5-flash",
            ),
        ),
        Provider("openrouter", "OpenRouter", listOf("openai/gpt-4.1")),
    )
