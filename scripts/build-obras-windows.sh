#!/usr/bin/env bash
# O JF Obras para Windows, sem instalador: compila o JFObras.exe (Linux → x86_64-pc-windows-gnu, com as telas
# embutidas) e monta o zip "JFObras-<versão>.zip" com o programa, a DLL do WebView2 e o LEIA-ME.
# Uso: CARGO_TARGET_DIR=... scripts/build-obras-windows.sh
# Requer o mesmo da build do Eng (scripts/build-windows.sh): mingw-w64, zip, Node/pnpm e o target do rustup.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSAO=$(grep -m1 '^version' apps/obras/Cargo.toml | cut -d'"' -f2)
ALVO=x86_64-pc-windows-gnu
ALVO_DIR=${CARGO_TARGET_DIR:-target}

(cd app && pnpm install --frozen-lockfile && pnpm build:obras)
# a validade (90 dias, ou JF_OBRAS_DIAS) conta a partir desta build (apps/obras/build.rs)
export JF_OBRAS_BUILD=${JF_OBRAS_BUILD:-$(date +%s)}
cargo build --release --target "$ALVO" -p eng-obras-app --features custom-protocol

R="$ALVO_DIR/$ALVO/release"
SAIDA="dist-obras/JF Obras"
rm -rf dist-obras && mkdir -p "$SAIDA"
cp "$R/JFObras.exe" "$SAIDA/"
# o WebView2 do Windows é carregado por esta DLL (o compilador GNU não a embute no .exe)
cp "$(find "$R" -name WebView2Loader.dll | head -1)" "$SAIDA/"
cp apps/obras/LEIA-ME.txt "$SAIDA/"
(cd dist-obras && zip -qr "JFObras-$VERSAO.zip" "JF Obras")
ls -la dist-obras
