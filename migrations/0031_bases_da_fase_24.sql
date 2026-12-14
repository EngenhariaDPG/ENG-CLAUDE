-- 2.52 (fase 24, F24-R02, F24-R03 e F24-R06): mais bases públicas em lote. São cópias locais de dado aberto, refeitas
-- a cada importação (sem auditoria nem arquivamento, como a base da Receita e as bases da fase 10).

-- 1) Atividades poluidoras do Cadastro Técnico Federal do IBAMA (CTF/APP, F24-R02). Só pessoa jurídica.
CREATE TABLE crm.ibama_ctf (
    cnpj VARCHAR(14) NOT NULL,
    nome VARCHAR(250),
    categoria VARCHAR(250),
    atividade VARCHAR(500),
    situacao VARCHAR(60),
    municipio VARCHAR(120),
    uf VARCHAR(2),
    inicio DATE
);
CREATE INDEX ix_ibama_ctf_raiz ON crm.ibama_ctf (left(cnpj, 8));

-- 2) Escolas privadas em atividade do Censo Escolar do INEP (F24-R03), com a infraestrutura que pede engenharia.
CREATE TABLE crm.inep_escola (
    codigo VARCHAR(8) NOT NULL PRIMARY KEY,
    cnpj VARCHAR(14),
    cnpj_mantenedora VARCHAR(14),
    nome VARCHAR(250),
    municipio VARCHAR(120),
    uf VARCHAR(2),
    ano INTEGER NOT NULL,
    matriculas INTEGER,
    salas_climatizadas INTEGER,
    infraestrutura VARCHAR(500)
);
CREATE INDEX ix_inep_escola_raiz ON crm.inep_escola (left(cnpj, 8));
CREATE INDEX ix_inep_escola_mantenedora ON crm.inep_escola (left(cnpj_mantenedora, 8));

-- 3) Empregos por município e classe do CNAE (F24-R06): os vínculos ativos da RAIS e o saldo de 12 meses do Novo
--    Caged. O município é o código do IBGE de 6 algarismos (sem o dígito), como vem nos microdados; a classe do CNAE
--    vai com 4 algarismos (sem o dígito), como vem na CAT.
CREATE TABLE crm.setor_emprego (
    municipio INTEGER NOT NULL,
    cnae VARCHAR(4) NOT NULL,
    estabelecimentos INTEGER NOT NULL DEFAULT 0,
    vinculos INTEGER NOT NULL DEFAULT 0,
    saldo_12_meses INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (municipio, cnae)
);

-- 4) Acidentes de trabalho comunicados ao INSS (CAT, F24-R06), sem nenhum dado da pessoa acidentada.
CREATE TABLE crm.cat_acidente (
    cnpj VARCHAR(14),
    data DATE,
    municipio INTEGER NOT NULL,
    cnae VARCHAR(4) NOT NULL,
    tipo VARCHAR(30),
    obito BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX ix_cat_acidente_municipio ON crm.cat_acidente (municipio, cnae);
