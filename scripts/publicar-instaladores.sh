#!/usr/bin/env bash
# Publica os instaladores mais novos no ramo `instaladores` do GitHub (é para onde os links do README
# apontam). O ramo tem sempre UM commit só, com os três instaladores de nome fixo e o VERSOES.md: trocar
# os arquivos não acumula megabytes no histórico do `main`.
#
# Uso: scripts/publicar-instaladores.sh <Eng-x.y.z-setup.exe> <EngERP-x.y.z-setup.exe> <EngERPFinanceiro-x.y.z-setup.exe>
set -euo pipefail
CRM=$1; ERP=$2; FIN=$3
versao() { basename "$1" | sed -E 's/.*-([0-9]+\.[0-9]+\.[0-9]+)-setup\.exe/\1/'; }
AQUI=$(cd "$(dirname "$0")" && pwd)
ORIGEM=$(git -C "$AQUI/.." remote get-url origin)
D=$(mktemp -d)
cp "$CRM" "$D/EngCRM-setup.exe"
cp "$ERP" "$D/EngERP-setup.exe"
cp "$FIN" "$D/EngERPFinanceiro-setup.exe"
cat > "$D/VERSOES.md" <<TXT
# Instaladores mais recentes

| Programa | Versão | Arquivo | SHA-256 |
| --- | --- | --- | --- |
| Eng CRM | $(versao "$CRM") | EngCRM-setup.exe | \`$(sha256sum "$D/EngCRM-setup.exe" | cut -c1-16)…\` |
| Eng ERP | $(versao "$ERP") | EngERP-setup.exe | \`$(sha256sum "$D/EngERP-setup.exe" | cut -c1-16)…\` |
| Eng ERP Financeiro | $(versao "$FIN") | EngERPFinanceiro-setup.exe | \`$(sha256sum "$D/EngERPFinanceiro-setup.exe" | cut -c1-16)…\` |

Publicado em $(date +%d/%m/%Y). O que mudou em cada versão: \`CHANGELOG.md\` (Eng CRM), \`erp/CHANGELOG.md\` (Eng ERP) e
\`erp/complementos/financeiro/CHANGELOG.md\` (Financeiro), no ramo \`main\`.
TXT
# o fluxo do GitHub Actions que copia os arquivos para a área de Releases vai junto no ramo
mkdir -p "$D/.github/workflows"
cp "$AQUI/release-instaladores.yml" "$D/.github/workflows/release-instaladores.yml"
cd "$D"
git init -q -b instaladores
git add -A
git -c user.name="Claude" -c user.email="noreply@anthropic.com" commit -qm "Instaladores: Eng CRM $(versao "$CRM"), Eng ERP $(versao "$ERP"), Financeiro $(versao "$FIN")"
# refs/heads explícito: a Release cria uma tag com o mesmo nome do ramo
git push -q --force "$ORIGEM" instaladores:refs/heads/instaladores
echo "publicado: $(versao "$CRM") / $(versao "$ERP") / $(versao "$FIN")"
rm -rf "$D"
