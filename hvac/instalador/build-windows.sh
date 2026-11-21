#!/usr/bin/env bash
# Eng HVAC: compilação cruzada Linux → Windows (x86_64-pc-windows-gnu), pacote zip e instalador.
# Uso (na raiz): bash hvac/instalador/build-windows.sh
#
# O mesmo jeito do Eng ERP (erp/instalador/build-windows.sh), com a saída em dist-windows-hvac/. Pedido
# do Denys: o instalador sai a cada três versões (0.3.0, 0.6.0…); nas outras, só código.
set -euo pipefail
cd "$(dirname "$0")/../.."
VERSAO=$(grep -m1 '^version' hvac/apps/desktop/Cargo.toml | cut -d'"' -f2)
ALVO=x86_64-pc-windows-gnu

(cd app && pnpm install --frozen-lockfile && pnpm build:hvac)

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
"${CARGO[@]}" build --release --target "$ALVO" "${EXTRA[@]}" -p hvac-desktop --features custom-protocol
"${CARGO[@]}" build --release --target "$ALVO" "${EXTRA[@]}" -p hvac-cli

R="$CARGO_TARGET_DIR/$ALVO/release"
SAIDA=dist-windows-hvac/EngHVAC
rm -rf dist-windows-hvac && mkdir -p "$SAIDA/cli"
cp "$R/EngHVAC.exe" "$SAIDA/"
cp "$(find "$R" -name WebView2Loader.dll | head -1)" "$SAIDA/"
cp "$R/enghvac.exe" "$SAIDA/cli/enghvac.exe"
cp hvac/instalador/LEIA-ME.txt "$SAIDA/"

(cd dist-windows-hvac && zip -qr "EngHVAC-$VERSAO-windows-x64.zip" EngHVAC)
(cd hvac/instalador && makensis -V2 -DVERSAO="$VERSAO" -DORIGEM="../../$SAIDA" hvac.nsi && mv "EngHVAC-$VERSAO-setup.exe" ../../dist-windows-hvac/)
ls -la dist-windows-hvac
