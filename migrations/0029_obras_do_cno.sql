-- Eng CRM (fase 9, F9-R03 e F9-R04) — as obras do Cadastro Nacional de Obras (CNO) da Receita nas cidades
-- escolhidas, para prospectar: a construtora (o responsável), o endereço, o início, a área e os CNAEs.
--
-- A atualização lê o `cno.zip` aberto da Receita e guarda só as cidades escolhidas. A obra que aparece pela
-- primeira vez entra como "nova"; o que o Denys decidiu (interesse, descartada) nunca é apagado nem desfeito pela
-- atualização. A obra que sumiu do arquivo fica marcada (`fora_do_arquivo`), não é apagada.

CREATE TABLE crm.obra_cno (
    cno CHAR(12) PRIMARY KEY CHECK (cno ~ '^[0-9]{12}$'),
    nome VARCHAR(200),
    -- ativa, suspensa, paralisada, encerrada, nula ou outra (como a Receita escreve)
    situacao VARCHAR(12) NOT NULL,
    situacao_data DATE,
    inicio DATE,
    registro DATE,
    -- o responsável: o CNPJ (vazio quando é pessoa física: o CNO não traz o CPF), a qualificação e o nome
    cnpj_responsavel CHAR(14),
    qualificacao VARCHAR(4),
    nome_empresarial VARCHAR(200),
    municipio VARCHAR(100),
    uf VARCHAR(2),
    cep CHAR(8),
    endereco VARCHAR(400),
    area NUMERIC(14,2),
    unidade VARCHAR(20),
    cnaes JSONB NOT NULL DEFAULT '[]',
    -- nova, interesse ou descartada (as abas da lista)
    marcacao VARCHAR(12) NOT NULL DEFAULT 'nova' CHECK (marcacao IN ('nova', 'interesse', 'descartada')),
    oportunidade_id BIGINT,
    motivo VARCHAR(200),
    encontrada_em TIMESTAMP(3) NOT NULL DEFAULT LOCALTIMESTAMP(3),
    -- a última atualização que viu a obra no arquivo da Receita
    vista_em TIMESTAMP(3) NOT NULL DEFAULT LOCALTIMESTAMP(3),
    fora_do_arquivo BOOLEAN NOT NULL DEFAULT false
);
CREATE INDEX obra_cno_marcacao ON crm.obra_cno (marcacao, inicio DESC);
CREATE INDEX obra_cno_cnpj ON crm.obra_cno (cnpj_responsavel) WHERE cnpj_responsavel IS NOT NULL;
ALTER TABLE crm.obra_cno ADD CONSTRAINT fk_obra_cno_oportunidade FOREIGN KEY (oportunidade_id) REFERENCES crm.oportunidade (id) ON DELETE RESTRICT;
