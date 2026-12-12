package com.xlsxrefine.app.ui.theme

import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

private val colors =
    lightColorScheme(
        primary = Color(0xFF126653),
        onPrimary = Color.White,
        primaryContainer = Color(0xFFC5EBDC),
        onPrimaryContainer = Color(0xFF123F34),
        background = Color(0xFFF7F9F5),
        surface = Color(0xFFF7F9F5),
        surfaceContainer = Color(0xFFEBEFE8),
        onSurface = Color(0xFF1A2923),
        secondary = Color(0xFF49655A),
    )

@Composable
fun RefineTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = colors, content = content)
}
