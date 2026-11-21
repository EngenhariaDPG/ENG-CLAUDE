#!/bin/bash
# sobe só o Eng CRM (eng serve :8788) com o banco e os dados zerados (para mapa_crm.py)
E=/tmp/claude-0/e2e8; T=/home/claude/src/target/debug
export PGPASSWORD=eng
pkill -f "eng serve --porta 8788"; sleep 1
psql -h 127.0.0.1 -U postgres -qc "DROP DATABASE IF EXISTS eng_crm_e2e8 WITH (FORCE)" -c "CREATE DATABASE eng_crm_e2e8"
rm -rf $E/crm/dados
ENG_CONFIG=$E/crm/eng.toml ENG_DADOS_DIR=$E/crm/dados nohup $T/eng serve --porta 8788 > $E/crm.log 2>&1 &
for i in $(seq 1 90); do curl -s -o /dev/null http://127.0.0.1:8788/ && break; sleep 1; done; sleep 3
# fase 7 (F7-R06): sem o assistente da primeira abertura nos testes (o fase7.py desmarca para testá-lo)
curl -s -o /dev/null -X POST -H 'content-type: application/json' -d '{"feita":true}' http://127.0.0.1:8788/api/primeira_abertura_marcar
