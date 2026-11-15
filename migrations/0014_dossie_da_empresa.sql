-- 2.23 (ADR 0026): dossiê da empresa.
-- 1) Cada serviço do catálogo diz quais temas do Raio-X ele atende (códigos do vocabulário de temas);
--    é o que personaliza as indicações de serviço.
ALTER TABLE crm.servico_catalogo ADD COLUMN temas TEXT[] NOT NULL DEFAULT '{}';

-- 2) Estabelecimentos de saúde do CNES (API aberta do Ministério da Saúde), guardados por município
--    na primeira pesquisa de uma empresa de saúde daquele município. A API não filtra por CNPJ.
CREATE TABLE crm.cnes_estabelecimento (
    codigo_cnes BIGINT NOT NULL,
    cnpj VARCHAR(14),
    municipio_ibge INTEGER NOT NULL,
    razao_social VARCHAR(250),
    nome_fantasia VARCHAR(250),
    tipo_unidade INTEGER,
    centro_cirurgico BOOLEAN NOT NULL DEFAULT FALSE,
    centro_obstetrico BOOLEAN NOT NULL DEFAULT FALSE,
    centro_neonatal BOOLEAN NOT NULL DEFAULT FALSE,
    atendimento_hospitalar BOOLEAN NOT NULL DEFAULT FALSE,
    telefone VARCHAR(60),
    email VARCHAR(200),
    atualizado_em TIMESTAMP(3) NOT NULL DEFAULT LOCALTIMESTAMP(3),
    PRIMARY KEY (codigo_cnes)
);
CREATE INDEX ix_cnes_cnpj ON crm.cnes_estabelecimento (cnpj);
CREATE INDEX ix_cnes_municipio ON crm.cnes_estabelecimento (municipio_ibge);
