plugins {
    id("com.android.application")
}

android {
    namespace = "com.minimal.videowallpaper"
    compileSdk = 34

    defaultConfig {
        applicationId = "com.minimal.videowallpaper"
        minSdk = 24
        targetSdk = 34
        versionCode = 1
        versionName = "1.0"
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    // Sıfır harici kütüphane: En düşük RAM ve APK boyutu için saf Android SDK
}
