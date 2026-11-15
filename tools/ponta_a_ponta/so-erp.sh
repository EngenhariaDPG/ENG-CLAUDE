#!/bin/bash
# sobe só o ERP (eng-erp serve :8799) com o banco e os dados zerados (para documentos.py)
E=/tmp/claude-0/e2e8; T=/home/claude/src/target/debug
export PGPASSWORD=eng
pkill -f "eng-erp serve --porta 8799"; sleep 1
psql -h 127.0.0.1 -U postgres -qc "DROP DATABASE IF EXISTS eng_erp_e2e8 WITH (FORCE)" -c "CREATE DATABASE eng_erp_e2e8"
rm -rf $E/erp/dados
ENG_CRM_CONFIG=$E/crm/eng.toml ENG_CONFIG=$E/erp/eng-erp.toml ENG_DADOS_DIR=$E/erp/dados ENG_COMPLEMENTOS_DIR=$E/complementos nohup $T/eng-erp serve --porta 8799 > $E/erp.log 2>&1 &
for i in $(seq 1 60); do curl -s -o /dev/null http://127.0.0.1:8799/ && break; sleep 1; done; sleep 3
