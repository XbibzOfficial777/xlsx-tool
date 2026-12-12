package com.xlsxrefine.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import com.xlsxrefine.app.ui.theme.RefineTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent { RefineTheme { XlsxRefineApp() } }
    }
}
