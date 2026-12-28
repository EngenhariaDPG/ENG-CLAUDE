#!/usr/bin/env bash
# Publica os instaladores mais novos no ramo `instaladores` do GitHub (é para onde os links do README
# apontam). O ramo tem sempre UM commit só, com os três instaladores de nome fixo e o VERSOES.md: trocar
# os arquivos não acumula megabytes no histórico do `main`.
#
# Uso: scripts/publicar-instaladores.sh <Eng-x.y.z-setup.exe> <EngERP-x.y.z-setup.exe> <EngERPFinanceiro-x.y.z-setup.exe> [EngCampo-x.y.z.apk]
#        [JFObras-x.y.z.zip] [JFObras-x.y.z.apk]
# (o quarto, o Eng Campo do celular Android, desde a fase 8; sem ele, o ramo vai sem o APK; o quinto, o JF Obras,
# o programa avulso das obras do CNO, desde 17/12, num zip sem instalador; o sexto, o JF Obras para Android)
set -euo pipefail
CRM=$1; ERP=$2; FIN=$3; CAMPO=${4:-}; OBRAS=${5:-}; OBRAS_APK=${6:-}
versao() { basename "$1" | sed -E 's/.*-([0-9]+\.[0-9]+\.[0-9]+)(-setup\.exe|\.apk|\.zip)/\1/'; }
AQUI=$(cd "$(dirname "$0")" && pwd)
ORIGEM=$(git -C "$AQUI/.." remote get-url origin)
D=$(mktemp -d)
cp "$CRM" "$D/EngCRM-setup.exe"
cp "$ERP" "$D/EngERP-setup.exe"
cp "$FIN" "$D/EngERPFinanceiro-setup.exe"
[ -n "$CAMPO" ] && cp "$CAMPO" "$D/EngCampo.apk"
[ -n "$OBRAS" ] && cp "$OBRAS" "$D/JFObras.zip"
[ -n "$OBRAS_APK" ] && cp "$OBRAS_APK" "$D/JFObras.apk"
# a linha do Eng Campo na tabela (só quando o APK veio)
LINHA_CAMPO=""
[ -n "$CAMPO" ] && LINHA_CAMPO="| Eng Campo (Android) | $(versao "$CAMPO") | EngCampo.apk | \`$(sha256sum "$D/EngCampo.apk" | cut -c1-16)…\` |"
LINHA_OBRAS=""
[ -n "$OBRAS" ] && LINHA_OBRAS="| JF Obras (sem instalador) | $(versao "$OBRAS") | JFObras.zip | \`$(sha256sum "$D/JFObras.zip" | cut -c1-16)…\` |"
LINHA_OBRAS_APK=""
[ -n "$OBRAS_APK" ] && LINHA_OBRAS_APK="| JF Obras (Android) | $(versao "$OBRAS_APK") | JFObras.apk | \`$(sha256sum "$D/JFObras.apk" | cut -c1-16)…\` |"
cat > "$D/VERSOES.md" <<TXT
# Instaladores mais recentes

| Programa | Versão | Arquivo | SHA-256 |
| --- | --- | --- | --- |
| Eng CRM | $(versao "$CRM") | EngCRM-setup.exe | \`$(sha256sum "$D/EngCRM-setup.exe" | cut -c1-16)…\` |
| Eng ERP | $(versao "$ERP") | EngERP-setup.exe | \`$(sha256sum "$D/EngERP-setup.exe" | cut -c1-16)…\` |
| Eng ERP Financeiro | $(versao "$FIN") | EngERPFinanceiro-setup.exe | \`$(sha256sum "$D/EngERPFinanceiro-setup.exe" | cut -c1-16)…\` |
$LINHA_CAMPO
$LINHA_OBRAS
$LINHA_OBRAS_APK

Publicado em $(date +%d/%m/%Y). O que mudou em cada versão: \`CHANGELOG.md\` (Eng CRM), \`erp/CHANGELOG.md\` (Eng ERP) e
\`erp/complementos/financeiro/CHANGELOG.md\` (Financeiro), no ramo \`main\`.
TXT
# versoes.json: o que o Eng Launcher lê (o fluxo "Atualizar o catálogo" do eng_luncher passa a cada 30 min). Cada
# programa pelo id do catálogo do launcher, com a versão, o SHA-256, o tamanho e o endereço público do arquivo neste
# ramo. Assim um programa novo chega ao launcher sem instalar launcher novo e sem mexer no eng_luncher.
RAW="https://raw.githubusercontent.com/EngenhariaDPG/ENG-CLAUDE/instaladores"
python3 - "$D" "$RAW" \
  "eng-crm=$(versao "$CRM")=EngCRM-setup.exe" \
  "eng-erp=$(versao "$ERP")=EngERP-setup.exe" \
  "eng-erp-financeiro=$(versao "$FIN")=EngERPFinanceiro-setup.exe" \
  ${CAMPO:+"eng-campo-android=$(versao "$CAMPO")=EngCampo.apk"} \
  ${OBRAS:+"jf-obras=$(versao "$OBRAS")=JFObras.zip"} \
  ${OBRAS_APK:+"jf-obras-android=$(versao "$OBRAS_APK")=JFObras.apk"} <<'PY'
import datetime, hashlib, json, os, sys
pasta, raw, itens = sys.argv[1], sys.argv[2], sys.argv[3:]
programas = {}
for item in itens:
    ident, versao, arquivo = item.split("=", 2)
    caminho = os.path.join(pasta, arquivo)
    h = hashlib.sha256(open(caminho, "rb").read()).hexdigest()
    programas[ident] = {"versao": versao, "arquivo": arquivo, "sha256": h,
                        "tamanho": os.path.getsize(caminho), "url": f"{raw}/{arquivo}"}
saida = {"formato": 1, "publicado_em": datetime.date.today().isoformat(), "programas": programas}
open(os.path.join(pasta, "versoes.json"), "w").write(json.dumps(saida, ensure_ascii=False, indent=2) + "\n")
PY
# o fluxo do GitHub Actions que copia os arquivos para a área de Releases vai junto no ramo
mkdir -p "$D/.github/workflows"
cp "$AQUI/release-instaladores.yml" "$D/.github/workflows/release-instaladores.yml"
cd "$D"
git init -q -b instaladores
git add -A
git -c user.name="Claude" -c user.email="noreply@anthropic.com" commit -qm "Instaladores: Eng CRM $(versao "$CRM"), Eng ERP $(versao "$ERP"), Financeiro $(versao "$FIN")${CAMPO:+, Eng Campo $(versao "$CAMPO")}${OBRAS:+, JF Obras $(versao "$OBRAS")}${OBRAS_APK:+, JF Obras Android $(versao "$OBRAS_APK")}"
# refs/heads explícito: a Release cria uma tag com o mesmo nome do ramo. O protocolo 1 evita a falha "expected
# 'acknowledgments', received 'packfile'" do protocolo 2 (07/12); sem o push, o script para com o erro.
git -c protocol.version=1 push -q --force "$ORIGEM" instaladores:refs/heads/instaladores || { echo "o push falhou" >&2; exit 1; }
echo "publicado: $(versao "$CRM") / $(versao "$ERP") / $(versao "$FIN")${CAMPO:+ / Eng Campo $(versao "$CAMPO")}${OBRAS:+ / JF Obras $(versao "$OBRAS")}${OBRAS_APK:+ / JF Obras Android $(versao "$OBRAS_APK")}"
rm -rf "$D"
