-- Opções na mesma proposta e checklist de início (ADR 0034, 2.31).
-- Opções: a proposta oferece até três opções (básica, completa…); cada item é comum (opcao NULL) ou de
-- uma opção (1, 2 ou 3). O total da proposta é o da opção recomendada; no aceite o cliente escolhe uma.
-- Início: depois do aceite, o que falta para começar (sinal, ART, dados da nota, data de início).

ALTER TABLE crm.proposta ADD COLUMN opcoes JSONB NOT NULL DEFAULT '[]';
ALTER TABLE crm.proposta ADD COLUMN aceite_opcao SMALLINT;
ALTER TABLE crm.proposta ADD COLUMN inicio JSONB;
ALTER TABLE crm.proposta_item ADD COLUMN opcao SMALLINT;
ALTER TABLE crm.proposta_item ADD CONSTRAINT ck_proposta_item_opcao CHECK (opcao IS NULL OR opcao BETWEEN 1 AND 3);
ALTER TABLE crm.proposta ADD CONSTRAINT ck_proposta_aceite_opcao CHECK (aceite_opcao IS NULL OR aceite_opcao BETWEEN 1 AND 3);
