#!/usr/bin/env bash
# Confere o Eng HVAC inteiro antes de um commit: formatação, clippy, testes de todos os crates
# hvac-*, a janela no alvo Windows, as telas e as métricas do repositório.
# Uso (na raiz): bash hvac/ferramentas/conferir.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
CRATES=$(cargo metadata --no-deps --format-version 1 | python3 -c "import json,sys; print(' '.join('-p '+p['name'] for p in json.load(sys.stdin)['packages'] if p['name'].startswith('hvac-') and p['name']!='hvac-desktop'))")
cargo fmt $CRATES -p hvac-desktop -- --check
cargo clippy $CRATES --all-targets -- -D warnings
cargo test $CRATES
cargo clippy --target x86_64-pc-windows-gnu -p hvac-desktop -- -D warnings
(cd app && pnpm check && pnpm test && pnpm build:hvac)
python3 tools/metricas.py --conferir
python3 tools/rastreio.py --conferir
echo "Eng HVAC conferido."
