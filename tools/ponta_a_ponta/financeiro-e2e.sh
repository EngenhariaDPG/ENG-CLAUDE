#!/bin/bash
# Põe o complemento Financeiro atual na pasta de complementos dos testes ponta a ponta
# (/tmp/claude-0/e2e8/complementos/financeiro): compila as telas e o programa, copia e assina.
# Sem isso o ERP dos testes usa o pacote antigo, e a revisão das telas confere telas velhas (fase 6).
#
# A chave privada fica fora do repositório: passe o caminho em ENG_CHAVE_COMPLEMENTOS.
# Rode com o ERP dos testes parado (o executável do complemento fica preso enquanto ele roda).
set -euo pipefail
: "${ENG_CHAVE_COMPLEMENTOS:?defina ENG_CHAVE_COMPLEMENTOS com o caminho da chave privada}"
RAIZ=$(cd "$(dirname "$0")/../.." && pwd)
T=${CARGO_TARGET_DIR:-/home/claude/src/target}
F=/tmp/claude-0/e2e8/complementos/financeiro
VFIN=$(grep -m1 '^version' "$RAIZ/erp/complementos/financeiro/Cargo.toml" | cut -d'"' -f2)
(cd "$RAIZ/app" && pnpm -s build:financeiro >/dev/null)
(cd "$RAIZ" && CARGO_TARGET_DIR=$T cargo build -q -p eng-erp-financeiro -p eng-erp-complemento --bins)
mkdir -p "$F/telas"
cp "$RAIZ"/erp/complementos/financeiro/telas/* "$F/telas/"
cp "$T/debug/eng-erp-financeiro" "$F/"
"$T/debug/eng-erp-assinar" assinar "$F" "$ENG_CHAVE_COMPLEMENTOS" financeiro "$VFIN" eng-erp-financeiro telas/financeiro.js telas/financeiro.css
"$T/debug/eng-erp-assinar" conferir "$F"
