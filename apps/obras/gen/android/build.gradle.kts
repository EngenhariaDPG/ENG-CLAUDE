buildscript {
    repositories {
        google()
        // espelho do Maven Central no Google (fase 8): o repo.maven.apache.org devolve 429 (muitos pedidos) às vezes
        maven("https://maven-central.storage-download.googleapis.com/maven2/")
        mavenCentral()
    }
    dependencies {
        classpath("com.android.tools.build:gradle:9.3.1")
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.2.10")
    }
}

allprojects {
    repositories {
        google()
        // espelho do Maven Central no Google (fase 8): o repo.maven.apache.org devolve 429 (muitos pedidos) às vezes
        maven("https://maven-central.storage-download.googleapis.com/maven2/")
        mavenCentral()
    }
}

tasks.register("clean").configure {
    delete("build")
}

