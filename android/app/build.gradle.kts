import java.util.Properties

plugins {
    id("com.android.application")
}

// A chave da versão oficial fica fora do repositório. Sem ela, a compilação usa a chave de depuração.
val chave = Properties().apply {
    val arquivo = file("${System.getProperty("user.home")}/.android/sidespan/assinatura.properties")
    if (arquivo.exists()) arquivo.inputStream().use(::load)
}

android {
    namespace = "vip.nyxz.sidespan"
    compileSdk = 36

    defaultConfig {
        applicationId = "vip.nyxz.sidespan"
        minSdk = 28
        targetSdk = 36
        versionCode = 2
        versionName = "1.0.0"
    }

    signingConfigs {
        if (chave.isNotEmpty()) create("oficial") {
            storeFile = file(chave.getProperty("arquivo"))
            storePassword = chave.getProperty("senha")
            keyAlias = "sidespan"
            keyPassword = chave.getProperty("senha")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
            signingConfig = signingConfigs.findByName("oficial") ?: signingConfigs.getByName("debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}
