plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

/** arkui, the look every Ark app on Android shares (ui/kotlin), compiled from its sources. */
val arkUi = rootProject.file("../../ui/kotlin/src")

android {
    namespace = "dev.arkui.showcase"
    compileSdk = 35

    defaultConfig {
        applicationId = "dev.arkui.showcase"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "1"
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_21
        targetCompatibility = JavaVersion.VERSION_21
    }

    kotlinOptions {
        jvmTarget = "21"
    }

    buildFeatures {
        compose = true
    }

    sourceSets {
        getByName("main") {
            kotlin.srcDir(arkUi)
            // ArkUI's tokens, the standard theme's, as `ark-theme library
            // showcase/.theme` writes them (README.md; never committed).
            kotlin.srcDir(rootProject.file("../.theme/kotlin/common"))
            kotlin.srcDir(rootProject.file("../.theme/kotlin/static"))
            kotlin.srcDir(rootProject.file("../../ui/kotlin/shots"))
        }
    }
}

// What ark-ui's sources import, at the versions the apps use.
dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2024.12.01")
    implementation(composeBom)
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.8.7")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.8.7")
    implementation("androidx.navigation:navigation-compose:2.8.5")
    implementation("androidx.core:core-ktx:1.15.0")
    implementation("androidx.core:core-splashscreen:1.0.1")
}
