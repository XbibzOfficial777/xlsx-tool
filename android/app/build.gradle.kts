plugins { alias(libs.plugins.app); alias(libs.plugins.kotlin); alias(libs.plugins.compose) }
android {
    namespace = "com.xlsxrefine.app"
    compileSdk = 35
    ndkVersion = "27.2.12479018"
    defaultConfig { applicationId = "com.xlsxrefine.app"; minSdk = 26; targetSdk = 35; versionCode = 1; versionName = "0.1.0"; ndk { abiFilters += listOf("arm64-v8a", "x86_64") } }
    buildFeatures { compose = true }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    kotlinOptions { jvmTarget = "17" }
}
dependencies {
    implementation(platform(libs.bom))
    implementation(libs.activity)
    implementation(libs.viewmodel)
    implementation(libs.material)
    implementation(libs.icons)
    implementation(libs.navigation)
    implementation(libs.crypto)
    implementation("net.java.dev.jna:jna:5.19.1@aar")
}
