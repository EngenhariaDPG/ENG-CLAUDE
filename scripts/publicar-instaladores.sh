#!/usr/bin/env bash
# Publica os instaladores mais novos no ramo `instaladores` do GitHub (é para onde os links do README
# apontam). O ramo tem sempre UM commit só, com os três instaladores de nome fixo e o VERSOES.md: trocar
# os arquivos não acumula megabytes no histórico do `main`.
#
# Uso: scripts/publicar-instaladores.sh <Eng-x.y.z-setup.exe> <EngERP-x.y.z-setup.exe> <EngERPFinanceiro-x.y.z-setup.exe> [EngCampo-x.y.z.apk]
#        [EngObras-x.y.z.zip]
# (o quarto, o Eng Campo do celular Android, desde a fase 8; sem ele, o ramo vai sem o APK; o quinto, o Eng Obras,
# o programa avulso das obras do CNO, desde 17/12, num zip sem instalador)
set -euo pipefail
CRM=$1; ERP=$2; FIN=$3; CAMPO=${4:-}; OBRAS=${5:-}
versao() { basename "$1" | sed -E 's/.*-([0-9]+\.[0-9]+\.[0-9]+)(-setup\.exe|\.apk|\.zip)/\1/'; }
AQUI=$(cd "$(dirname "$0")" && pwd)
ORIGEM=$(git -C "$AQUI/.." remote get-url origin)
D=$(mktemp -d)
cp "$CRM" "$D/EngCRM-setup.exe"
cp "$ERP" "$D/EngERP-setup.exe"
cp "$FIN" "$D/EngERPFinanceiro-setup.exe"
[ -n "$CAMPO" ] && cp "$CAMPO" "$D/EngCampo.apk"
[ -n "$OBRAS" ] && cp "$OBRAS" "$D/EngObras.zip"
# a linha do Eng Campo na tabela (só quando o APK veio)
LINHA_CAMPO=""
[ -n "$CAMPO" ] && LINHA_CAMPO="| Eng Campo (Android) | $(versao "$CAMPO") | EngCampo.apk | \`$(sha256sum "$D/EngCampo.apk" | cut -c1-16)…\` |"
LINHA_OBRAS=""
[ -n "$OBRAS" ] && LINHA_OBRAS="| Eng Obras (sem instalador) | $(versao "$OBRAS") | EngObras.zip | \`$(sha256sum "$D/EngObras.zip" | cut -c1-16)…\` |"
cat > "$D/VERSOES.md" <<TXT
# Instaladores mais recentes

| Programa | Versão | Arquivo | SHA-256 |
| --- | --- | --- | --- |
| Eng CRM | $(versao "$CRM") | EngCRM-setup.exe | \`$(sha256sum "$D/EngCRM-setup.exe" | cut -c1-16)…\` |
| Eng ERP | $(versao "$ERP") | EngERP-setup.exe | \`$(sha256sum "$D/EngERP-setup.exe" | cut -c1-16)…\` |
| Eng ERP Financeiro | $(versao "$FIN") | EngERPFinanceiro-setup.exe | \`$(sha256sum "$D/EngERPFinanceiro-setup.exe" | cut -c1-16)…\` |
$LINHA_CAMPO
$LINHA_OBRAS

Publicado em $(date +%d/%m/%Y). O que mudou em cada versão: \`CHANGELOG.md\` (Eng CRM), \`erp/CHANGELOG.md\` (Eng ERP) e
\`erp/complementos/financeiro/CHANGELOG.md\` (Financeiro), no ramo \`main\`.
TXT
# o fluxo do GitHub Actions que copia os arquivos para a área de Releases vai junto no ramo
mkdir -p "$D/.github/workflows"
cp "$AQUI/release-instaladores.yml" "$D/.github/workflows/release-instaladores.yml"
cd "$D"
git init -q -b instaladores
git add -A
git -c user.name="Claude" -c user.email="noreply@anthropic.com" commit -qm "Instaladores: Eng CRM $(versao "$CRM"), Eng ERP $(versao "$ERP"), Financeiro $(versao "$FIN")${CAMPO:+, Eng Campo $(versao "$CAMPO")}${OBRAS:+, Eng Obras $(versao "$OBRAS")}"
# refs/heads explícito: a Release cria uma tag com o mesmo nome do ramo. O protocolo 1 evita a falha "expected
# 'acknowledgments', received 'packfile'" do protocolo 2 (07/12); sem o push, o script para com o erro.
git -c protocol.version=1 push -q --force "$ORIGEM" instaladores:refs/heads/instaladores || { echo "o push falhou" >&2; exit 1; }
echo "publicado: $(versao "$CRM") / $(versao "$ERP") / $(versao "$FIN")${CAMPO:+ / Eng Campo $(versao "$CAMPO")}${OBRAS:+ / Eng Obras $(versao "$OBRAS")}"
rm -rf "$D"
