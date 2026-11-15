#!/usr/bin/env bash
# Eng ERP: compilação cruzada Linux → Windows (x86_64-pc-windows-gnu), pacote zip e instalador.
# Uso (na raiz): bash erp/instalador/build-windows.sh
#
# O mesmo jeito do Comercial (scripts/build-windows.sh: requisitos e variáveis ENG_RUST_SRC e
# ENG_LIGADOR), com a saída em dist-windows-erp/ (não mexe na do Comercial). O PostgreSQL é baixado
# pelo instalador; o modelo de IA nunca vai no pacote (ADR 0011 e 0040). O complemento Financeiro sai
# junto, com instalador próprio, se ENG_CHAVE_COMPLEMENTOS apontar para a chave privada (ADR 0041).
set -euo pipefail
cd "$(dirname "$0")/../.."
VERSAO=$(grep -m1 '^version' erp/crates/nucleo/Cargo.toml | cut -d'"' -f2)
ALVO=x86_64-pc-windows-gnu

(cd app && pnpm install --frozen-lockfile && pnpm build:erp && pnpm build:financeiro)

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
"${CARGO[@]}" build --release --target "$ALVO" "${EXTRA[@]}" -p eng-erp-desktop --features custom-protocol
"${CARGO[@]}" build --release --target "$ALVO" "${EXTRA[@]}" -p eng-erp-servidor
"${CARGO[@]}" build --release --target "$ALVO" "${EXTRA[@]}" -p eng-erp-financeiro

R="$CARGO_TARGET_DIR/$ALVO/release"
SAIDA=dist-windows-erp/EngERP
rm -rf dist-windows-erp && mkdir -p "$SAIDA/cli"
cp "$R/EngERP.exe" "$SAIDA/"
cp "$(find "$R" -name WebView2Loader.dll | head -1)" "$SAIDA/"
cp "$R/eng-erp.exe" "$SAIDA/cli/eng-erp.exe"
cp erp/instalador/LEIA-ME.txt "$SAIDA/"

(cd dist-windows-erp && zip -qr "EngERP-$VERSAO-windows-x64.zip" EngERP)
(cd erp/instalador && makensis -V2 -DVERSAO="$VERSAO" -DORIGEM="../../$SAIDA" erp.nsi && mv "EngERP-$VERSAO-setup.exe" ../../dist-windows-erp/)
# O complemento Financeiro (ADR 0041): o programa e as telas numa pasta, assinada com a chave privada de
# ENG_CHAVE_COMPLEMENTOS (fora do repositório), e o instalador dele. Sem a chave, não sai pacote: o ERP
# só liga complemento assinado.
VFIN=$(grep -m1 '^version' erp/complementos/financeiro/Cargo.toml | cut -d'"' -f2)
FIN=dist-windows-erp/Financeiro
mkdir -p "$FIN/telas"
cp "$R/eng-erp-financeiro.exe" "$FIN/"
cp erp/complementos/financeiro/telas/* "$FIN/telas/"
if [ -n "${ENG_CHAVE_COMPLEMENTOS:-}" ]; then
  # a ferramenta de assinar roda aqui (Linux), sem as variáveis da compilação cruzada
  (unset RUSTC RUSTC_BOOTSTRAP __CARGO_TESTS_ONLY_SRC_ROOT CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER
   CARGO_TARGET_DIR="${ENG_TARGET_NATIVO:-target}" cargo run -q -p eng-erp-complemento --bin eng-erp-assinar -- \
     assinar "$FIN" "$ENG_CHAVE_COMPLEMENTOS" financeiro "$VFIN" eng-erp-financeiro.exe telas/financeiro.js telas/financeiro.css)
  (cd erp/instalador && makensis -V2 -DVERSAO="$VFIN" -DORIGEM="../../$FIN" financeiro.nsi && mv "EngERPFinanceiro-$VFIN-setup.exe" ../../dist-windows-erp/)
else
  echo "ENG_CHAVE_COMPLEMENTOS não definida: o Financeiro não foi assinado nem empacotado"
fi
ls -la dist-windows-erp
