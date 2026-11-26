import java.util.Properties
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("rust")
}

val tauriProperties = Properties().apply {
    val propFile = file("tauri.properties")
    if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
    }
}

android {
    // compilar com o SDK 37 (os plugins sharekit e barcode-scanner exigem); o alvo (targetSdk, abaixo) é o
    // Android 15 (API 35), que os celulares de hoje conhecem — o primeiro APK, com alvo 37, não instalou no
    // Galaxy M52 do Denys ("erro ao analisar o pacote", 26/11; a causa não está confirmada)
    compileSdk = 37
    namespace = "br.com.dpgengenharia.eng.campo"
    // Eng Campo (fase 8): a sincronia fala com o servidor de campo do Eng ERP por HTTP na rede local do
    // escritório (http://192.168.x.x:8797, com a chave do pareamento), então o HTTP sem TLS fica liberado
    // também no APK de entrega
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "true"
        applicationId = "br.com.dpgengenharia.eng.campo"
        minSdk = 24
        targetSdk = 35
        versionCode = tauriProperties.getProperty("tauri.android.versionCode", "1").toInt()
        versionName = tauriProperties.getProperty("tauri.android.versionName", "1.0")
    }
    // A assinatura do APK de entrega: a chave fica FORA do repositório (como a dos complementos). O build
    // lê o arquivo de propriedades apontado por ENG_CAMPO_ASSINATURA, com storeFile, storePassword,
    // keyAlias e keyPassword. Sem a variável, o APK de entrega sai sem assinatura.
    val assinatura = System.getenv("ENG_CAMPO_ASSINATURA")?.let { caminho ->
        Properties().apply { file(caminho).inputStream().use { load(it) } }
    }
    signingConfigs {
        if (assinatura != null) {
            create("entrega") {
                storeFile = file(assinatura.getProperty("storeFile"))
                storePassword = assinatura.getProperty("storePassword")
                keyAlias = assinatura.getProperty("keyAlias")
                keyPassword = assinatura.getProperty("keyPassword")
                // as assinaturas v1 e v2: o instalador de qualquer Android 7+ aceita
                enableV1Signing = true
                enableV2Signing = true
            }
        }
    }
    buildTypes {
        getByName("debug") {
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
            packaging {
                jniLibs.keepDebugSymbols.add("*/arm64-v8a/*.so")
                jniLibs.keepDebugSymbols.add("*/armeabi-v7a/*.so")
                jniLibs.keepDebugSymbols.add("*/x86/*.so")
                jniLibs.keepDebugSymbols.add("*/x86_64/*.so")
            }
        }
        getByName("release") {
            if (assinatura != null) signingConfig = signingConfigs.getByName("entrega")
            optimization {
               enable = true
            }
            proguardFiles(
                *fileTree(".") {
                  include("**/*.pro")
                  exclude("build/**")
                }.files.toTypedArray()
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }
    buildFeatures {
        buildConfig = true
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_1_8
    }
}

rust {
    rootDirRel = "../../../"
}

dependencies {
    implementation("androidx.webkit:webkit:1.14.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.activity:activity-ktx:1.10.1")
    implementation("com.google.android.material:material:1.12.0")
    implementation("androidx.lifecycle:lifecycle-process:2.10.0")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.1.4")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.0")
}

apply(from = file("tauri.build.gradle.kts"))
