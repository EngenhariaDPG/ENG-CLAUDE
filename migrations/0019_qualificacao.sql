-- Qualificação (ADR 0032, 2.29): a ficha de cada oportunidade (por que compra agora, até quando, quem decide,
-- verba, concorrentes, tamanho), o roteiro da visita técnica e as objeções do cliente.

CREATE TABLE crm.qualificacao (
    oportunidade_id BIGINT NOT NULL,
    motivo_compra VARCHAR(30),
    motivo_detalhe VARCHAR(300),
    prazo DATE,
    decisor VARCHAR(150),
    falou_com_decisor BOOLEAN NOT NULL DEFAULT FALSE,
    verba VARCHAR(20),
    concorrentes VARCHAR(300),
    tamanho VARCHAR(300),
    visita_em DATE,
    visita_obs TEXT,
    roteiro JSONB NOT NULL DEFAULT '[]',
    objecoes JSONB NOT NULL DEFAULT '[]',
    criado_em TIMESTAMP(3) NOT NULL DEFAULT LOCALTIMESTAMP(3),
    atualizado_em TIMESTAMP(3) NOT NULL DEFAULT LOCALTIMESTAMP(3),
    PRIMARY KEY (oportunidade_id)
);
CREATE TRIGGER tg_qualificacao_atualizado_em BEFORE UPDATE ON crm.qualificacao FOR EACH ROW EXECUTE FUNCTION eng_atualizado_em();
ALTER TABLE crm.qualificacao ADD CONSTRAINT fk_qualificacao_oportunidade FOREIGN KEY (oportunidade_id) REFERENCES crm.oportunidade (id) ON DELETE RESTRICT;
