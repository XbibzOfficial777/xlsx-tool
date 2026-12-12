package com.xlsxrefine.app.ui.navigation

import androidx.compose.runtime.Composable
import androidx.navigation.NavHostController
import androidx.navigation.compose.*
import com.xlsxrefine.app.domain.Workbook
import com.xlsxrefine.app.ui.screens.*
import com.xlsxrefine.app.ui.viewmodels.*

@Composable
fun AppNavHost(
    nav: NavHostController,
    vm: WorkbookViewModel,
    analytics: AnalyticsViewModel,
    export: (Workbook) -> Unit,
) {
    NavHost(nav, "home") {
        composable("home") { HomeScreen(vm, { nav.navigate(it) }, export) }
        composable("inspect") { InspectorScreen(vm) }
        composable("chat") { AgentChatScreen(vm) }
        composable("preview") { SheetPreviewScreen(vm) }
        composable("usage") {
            TokenAnalyticsScreen(analytics, vm.config.optDouble("usd_idr_rate", 16000.0))
        }
        composable("settings") { SettingsScreen(vm) }
    }
}
