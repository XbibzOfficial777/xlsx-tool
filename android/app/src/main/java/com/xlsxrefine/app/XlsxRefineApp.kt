package com.xlsxrefine.app

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.*
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.outlined.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation.compose.*
import com.xlsxrefine.app.domain.*
import com.xlsxrefine.app.ui.navigation.AppNavHost
import com.xlsxrefine.app.ui.screens.DiffList
import com.xlsxrefine.app.ui.viewmodels.*

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun XlsxRefineApp(
    vm: WorkbookViewModel = viewModel(),
    analytics: AnalyticsViewModel = viewModel(),
) {
    val nav = rememberNavController()
    val back by nav.currentBackStackEntryAsState()
    val route = back?.destination?.route ?: "home"
    val snackbar = remember { SnackbarHostState() }
    var exporting by remember { mutableStateOf<Workbook?>(null) }
    val export =
        rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument(XLSX)) { uri ->
            exporting?.let { book -> if (uri != null) vm.export(book, uri) }
            exporting = null
        }
    fun save(book: Workbook) {
        exporting = book
        export.launch(book.name)
    }
    LaunchedEffect(vm.exportReady) {
        vm.exportReady?.let {
            vm.exportReady = null
            save(it)
        }
    }
    LaunchedEffect(vm.error) {
        vm.error?.let {
            snackbar.showSnackbar(it)
            vm.error = null
        }
    }
    Scaffold(
        snackbarHost = { SnackbarHost(snackbar) },
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        mapOf(
                                "home" to "XlsxRefine AI",
                                "inspect" to "Inspector",
                                "chat" to "Workbook agent",
                                "preview" to "Sheet preview",
                                "usage" to "Token analytics",
                                "settings" to "Settings",
                            )[route]
                            .orEmpty()
                    )
                },
                navigationIcon = {
                    if (route != "home")
                        IconButton(onClick = { nav.navigateUp() }) {
                            Icon(Icons.AutoMirrored.Filled.ArrowBack, "Back")
                        }
                },
                actions = {
                    if (route != "usage")
                        IconButton(onClick = { nav.navigate("usage") { launchSingleTop = true } }) {
                            Icon(Icons.Outlined.BarChart, "Token analytics")
                        }
                    if (route != "settings")
                        IconButton(
                            onClick = { nav.navigate("settings") { launchSingleTop = true } }
                        ) {
                            Icon(Icons.Outlined.Settings, "Settings")
                        }
                },
            )
        },
    ) { padding ->
        Column(Modifier.fillMaxSize().padding(padding)) {
            if (vm.busy) LinearProgressIndicator(Modifier.fillMaxWidth())
            AppNavHost(nav, vm, analytics, ::save)
        }
    }
    vm.approval?.let { details ->
        ModalBottomSheet(onDismissRequest = { vm.decide(false) }) {
            Column(Modifier.fillMaxWidth().padding(androidx.compose.ui.unit.Dp(16f))) {
                Text("Review changes", style = MaterialTheme.typography.headlineSmall)
                Text(details.getJSONObject("plan").optString("summary"))
                Box(Modifier.weight(1f, false)) { DiffList(details.getJSONObject("diff")) }
                Button(onClick = { vm.decide(true) }, modifier = Modifier.fillMaxWidth()) {
                    Text("Apply & export")
                }
                TextButton(onClick = { vm.decide(false) }) { Text("Decline changes") }
            }
        }
    }
}
