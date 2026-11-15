#!/bin/bash
# sobe o Eng CRM (eng serve :8788, integração :8794) e o ERP 0.7 (eng-erp serve :8799), dados fictícios
E=/tmp/claude-0/e2e8; T=/home/claude/src/target/debug
pkill -f "eng serve --porta 8788"; pkill -f "eng-erp serve --porta 8799"; sleep 1
ENG_ERP_INSTALADO=1 ENG_CONFIG=$E/crm/eng.toml ENG_DADOS_DIR=$E/crm/dados nohup $T/eng serve --porta 8788 > $E/crm.log 2>&1 &
ENG_CRM_CONFIG=$E/crm/eng.toml ENG_CONFIG=$E/erp/eng-erp.toml ENG_DADOS_DIR=$E/erp/dados ENG_COMPLEMENTOS_DIR=$E/complementos nohup $T/eng-erp serve --porta 8799 > $E/erp.log 2>&1 &
for p in 8788 8799; do for i in $(seq 1 90); do curl -s -o /dev/null http://127.0.0.1:$p/ && break; sleep 1; done; done
sleep 5; curl -s -H "Authorization: Bearer chave-e2e8-ficticia" http://127.0.0.1:8794/integracao/v1/info; echo
