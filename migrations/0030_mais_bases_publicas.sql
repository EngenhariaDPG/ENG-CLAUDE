-- 2.48 (fase 10, F10-R01 a F10-R04): mais bases públicas em lote para o Raio-X e as campanhas (ADR 0027). São cópias
-- locais de dado aberto, refeitas a cada importação (sem auditoria nem arquivamento, como a base da Receita). A busca é
-- pela raiz do CNPJ (os 8 primeiros algarismos).

-- 1) Empresas punidas: CEIS e CNEP da CGU (F10-R01). Só pessoa jurídica.
CREATE TABLE crm.sancao (
    cadastro VARCHAR(4) NOT NULL,
    cnpj VARCHAR(14) NOT NULL,
    nome VARCHAR(250),
    categoria VARCHAR(300),
    orgao VARCHAR(300),
    uf_orgao VARCHAR(2),
    inicio DATE,
    fim DATE,
    publicacao DATE,
    processo VARCHAR(120),
    fundamentacao VARCHAR(500)
);
CREATE INDEX ix_sancao_raiz ON crm.sancao (left(cnpj, 8));

-- 2) Transportadoras de carga registradas na ANTT (RNTRC, F10-R02). Só CNPJ (o autônomo fica de fora).
CREATE TABLE crm.rntrc_transportador (
    cnpj VARCHAR(14) NOT NULL PRIMARY KEY,
    numero VARCHAR(20),
    nome VARCHAR(250),
    categoria VARCHAR(60),
    situacao VARCHAR(60),
    municipio VARCHAR(120),
    uf VARCHAR(2),
    cadastro DATE
);
CREATE INDEX ix_rntrc_raiz ON crm.rntrc_transportador (left(cnpj, 8));

-- 3) Meios de hospedagem do Cadastur (Ministério do Turismo, F10-R03).
CREATE TABLE crm.cadastur_hospedagem (
    cnpj VARCHAR(14) NOT NULL PRIMARY KEY,
    nome VARCHAR(250),
    tipo VARCHAR(120),
    situacao VARCHAR(60),
    municipio VARCHAR(120),
    uf VARCHAR(2),
    telefone VARCHAR(60),
    email VARCHAR(200),
    site VARCHAR(250)
);
CREATE INDEX ix_cadastur_raiz ON crm.cadastur_hospedagem (left(cnpj, 8));

-- 4) Equipamentos de engenharia dos estabelecimentos de saúde (CNES, F10-R04): ar-condicionado central, gerador,
--    usina de oxigênio, caldeira, autoclave, compressor. Só as UFs da base da Receita.
CREATE TABLE crm.cnes_equipamento (
    cnes VARCHAR(7) NOT NULL,
    cnpj VARCHAR(14),
    cnpj_mantenedora VARCHAR(14),
    nome VARCHAR(250),
    uf VARCHAR(2),
    equipamento VARCHAR(200) NOT NULL,
    grupo VARCHAR(20) NOT NULL,
    existentes INTEGER,
    em_uso INTEGER,
    PRIMARY KEY (cnes, equipamento)
);
CREATE INDEX ix_cnes_equip_raiz ON crm.cnes_equipamento (left(cnpj, 8));
CREATE INDEX ix_cnes_equip_mant ON crm.cnes_equipamento (left(cnpj_mantenedora, 8));
