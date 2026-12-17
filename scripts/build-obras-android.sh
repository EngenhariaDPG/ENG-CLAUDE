#!/usr/bin/env bash
# O JF Obras para Android (17/12, pedido do Denys): o mesmo programa do JFObras.exe, num APK para celular (arm64).
# Monta as telas, compila a biblioteca do JF Obras para o Android e gera "dist-obras/JFObras-<versão>.apk",
# assinado com a chave do JF Obras (fora do repositório; sem ela o Android não instala por cima da versão anterior).
#
# Uso: ENG_OBRAS_ASSINATURA=/caminho/jf-obras.properties scripts/build-obras-android.sh
#   O arquivo de propriedades tem storeFile, storePassword, keyAlias e keyPassword (ver
#   apps/obras/gen/android/app/build.gradle.kts). Sem a variável, o APK sai sem assinatura e não instala.
# Requer: o Android SDK (ANDROID_HOME, padrão /home/claude/android) com o NDK 27.2.12479018, o Java 17+, o alvo
# aarch64-linux-android do rustup e o Node/pnpm (o Tauri CLI fica no app/).
set -euo pipefail
cd "$(dirname "$0")/.."
VERSAO=$(grep -m1 '^version' apps/obras/Cargo.toml | cut -d'"' -f2)
export ANDROID_HOME=${ANDROID_HOME:-/home/claude/android}
export NDK_HOME=${NDK_HOME:-$ANDROID_HOME/ndk/27.2.12479018}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR_ANDROID:-/home/claude/src/target-android}

(cd app && pnpm install --frozen-lockfile && pnpm build:obras)
# a validade (90 dias, ou JF_OBRAS_DIAS) conta a partir desta build (apps/obras/build.rs), como no Windows
export JF_OBRAS_BUILD=${JF_OBRAS_BUILD:-$(date +%s)}
(cd apps/obras && node tauri android build --apk --target aarch64 --ci)

mkdir -p dist-obras
cp apps/obras/gen/android/app/build/outputs/apk/universal/release/app-universal-release*.apk "dist-obras/JFObras-$VERSAO.apk"
ls -la dist-obras
