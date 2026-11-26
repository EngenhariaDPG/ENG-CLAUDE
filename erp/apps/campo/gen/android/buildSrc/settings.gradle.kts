// Onde o buildSrc acha os plugins do Gradle (o `kotlin-dsl`): o espelho do Maven Central no Google primeiro,
// porque o repo.maven.apache.org às vezes devolve 429 (muitos pedidos) — fase 8, Eng Campo
pluginManagement {
    repositories {
        maven("https://maven-central.storage-download.googleapis.com/maven2/")
        gradlePluginPortal()
    }
}
