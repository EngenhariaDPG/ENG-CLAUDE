#!/bin/bash
# para os dois, zera os bancos e sobe de novo
pkill -f "eng serve --porta 8788"; pkill -f "eng-erp serve --porta 8799"; sleep 2
export PGPASSWORD=eng
for b in eng_crm_e2e8 eng_erp_e2e8; do psql -h 127.0.0.1 -U postgres -qc "DROP DATABASE IF EXISTS $b WITH (FORCE)" -c "CREATE DATABASE $b"; done
rm -rf /tmp/claude-0/e2e8/crm/dados /tmp/claude-0/e2e8/erp/dados
/tmp/claude-0/e2e8/subir.sh
