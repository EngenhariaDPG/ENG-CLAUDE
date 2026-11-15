#!/usr/bin/env bash
# Compilação cruzada Linux → Windows (x86_64-pc-windows-gnu) + pacote zip + instalador.
# Uso: scripts/build-windows.sh
#
# Não precisa baixar nada para o pacote: PostgreSQL, llama.cpp, Visual C++ e WebView2 são baixados
# pelo instalador, na versão mais nova (ADR 0011).
#
# Requer: mingw-w64, nsis, zip, Node/pnpm e um Rust que compile para x86_64-pc-windows-gnu:
#  - com o target do rustup instalado (rustup target add x86_64-pc-windows-gnu), usa o cargo normal;
#  - sem ele, usa o Rust do Ubuntu (rustc-1.91 + rust-1.91-src) com build-std. Variáveis:
#      ENG_RUST_SRC   biblioteca padrão com o windows-targets ligado (padrão: /opt/rust-src-win/library)
#      ENG_LIGADOR    ligador que acha rsbegin.o/rsend.o (padrão: /opt/mingw-ligador.sh)
#    Ver DEVELOPMENT na seção "Build de release" do README para preparar os dois.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSAO=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
ALVO=x86_64-pc-windows-gnu

(cd app && pnpm install --frozen-lockfile && pnpm build)

CARGO=(cargo)
EXTRA=()
if ! rustup target list --installed 2>/dev/null | grep -q "$ALVO"; then
  echo "target $ALVO ausente no rustup: usando rustc-1.91 do sistema com build-std"
  export RUSTC=rustc-1.91 RUSTC_BOOTSTRAP=1
  export __CARGO_TESTS_ONLY_SRC_ROOT="${ENG_RUST_SRC:-/opt/rust-src-win/library}"
  export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="${ENG_LIGADOR:-/opt/mingw-ligador.sh}"
  CARGO=(cargo-1.91)
  EXTRA=(-Zbuild-std=std,panic_abort)
fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target-windows}"
# desde a 2.22 (ADR 0025) o Eng é só o Comercial: o Eng.exe
"${CARGO[@]}" build --release --target "$ALVO" "${EXTRA[@]}" -p eng-comercial --features custom-protocol
"${CARGO[@]}" build --release --target "$ALVO" "${EXTRA[@]}" -p eng-servidor-app -p eng-cli

R="$CARGO_TARGET_DIR/$ALVO/release"
SAIDA=dist-windows/Eng
rm -rf dist-windows && mkdir -p "$SAIDA/cli"
cp "$R/Eng.exe" "$SAIDA/Eng.exe"
cp "$R/EngServidor.exe" "$SAIDA/"
cp "$(find "$R" -name WebView2Loader.dll | head -1)" "$SAIDA/"
cp "$R/eng.exe" "$SAIDA/cli/eng.exe"
cp installer/LEIA-ME.txt "$SAIDA/"

(cd dist-windows && zip -qr "Eng-$VERSAO-windows-x64.zip" Eng)
(cd installer && makensis -V2 -DVERSAO="$VERSAO" -DORIGEM="../$SAIDA" eng.nsi && mv "Eng-$VERSAO-setup.exe" ../dist-windows/)
# manifesto para a atualização automática (publique junto com o instalador e ajuste a url se precisar)
SHA=$(sha256sum "dist-windows/Eng-$VERSAO-setup.exe" | cut -d' ' -f1)
TAM=$(stat -c %s "dist-windows/Eng-$VERSAO-setup.exe")
URL_BASE=${ENG_URL_BASE:-https://exemplo.invalid/eng}
cat > dist-windows/versao.json <<JSON
{ "versao": "$VERSAO", "data": "$(date +%F)", "url": "$URL_BASE/Eng-$VERSAO-setup.exe", "sha256": "$SHA", "tamanho": $TAM,
  "notas": "Veja o CHANGELOG." }
JSON
ls -la dist-windows
