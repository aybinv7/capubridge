import java.util.Properties

plugins {
    id("com.android.application")
}

/** The release key lives outside the repository, see README.md. Without it a release build is unsigned. */
val signing: Properties? =
    providers.gradleProperty("capubridge.signing").orNull
        ?.let(::file)
        ?.let { source -> Properties().apply { source.inputStream().use(::load) } }

android {
    namespace = "com.capubridge.companion"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.capubridge.companion"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "1.0.0"
    }

    signingConfigs {
        signing?.let { key ->
            create("release") {
                storeFile = file(key.getProperty("storeFile"))
                storePassword = key.getProperty("storePassword")
                keyAlias = key.getProperty("keyAlias")
                keyPassword = key.getProperty("storePassword")
            }
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.findByName("release")
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20250517")
}
