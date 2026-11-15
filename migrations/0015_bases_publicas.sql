-- 2.24 (ADR 0027): bases públicas em lote para o dossiê da empresa. São cópias locais de dados
-- abertos (cache refeito a cada importação, como a base da Receita): sem auditoria nem arquivamento.

-- 1) O que foi importado de cada base e quando.
CREATE TABLE crm.base_publica (
    fonte VARCHAR(30) NOT NULL,
    referencia VARCHAR(120),
    registros BIGINT NOT NULL DEFAULT 0,
    importado_em TIMESTAMP(3) NOT NULL DEFAULT LOCALTIMESTAMP(3),
    PRIMARY KEY (fonte)
);

-- 2) Dívida ativa da União (PGFN), só de pessoa jurídica, somada por CNPJ e sistema
--    (fgts, previdenciario, nao_previdenciario). É sinal de risco, não de venda.
CREATE TABLE crm.pgfn_divida (
    cnpj VARCHAR(14) NOT NULL,
    sistema VARCHAR(20) NOT NULL,
    inscricoes INTEGER NOT NULL,
    valor NUMERIC(16,2) NOT NULL,
    ajuizadas INTEGER NOT NULL DEFAULT 0,
    situacao VARCHAR(120),
    primeira_inscricao DATE,
    PRIMARY KEY (cnpj, sistema)
);

-- 3) Estabelecimentos registrados no Serviço de Inspeção Federal (MAPA): frigoríficos,
--    laticínios, pescado, ovos, mel.
CREATE TABLE crm.sif_estabelecimento (
    numero_sif INTEGER NOT NULL,
    cnpj VARCHAR(14),
    razao_social VARCHAR(250),
    nome_fantasia VARCHAR(250),
    municipio VARCHAR(120),
    uf VARCHAR(2),
    area VARCHAR(120),
    categoria VARCHAR(300),
    situacao VARCHAR(10),
    PRIMARY KEY (numero_sif)
);
CREATE INDEX ix_sif_cnpj ON crm.sif_estabelecimento (cnpj);

-- 4) Licenças ambientais de Minas Gerais (Semad, camada da IDE-Sisema). A camada publica o
--    CNPJ às vezes inteiro e às vezes arredondado (só os primeiros dígitos valem): a busca é pelo
--    prefixo guardado e pelo município.
CREATE TABLE crm.semad_licenca (
    solicitacao VARCHAR(40) NOT NULL,
    cnpj_prefixo VARCHAR(14) NOT NULL,
    nome VARCHAR(250),
    municipio VARCHAR(120),
    codigo_atividade VARCHAR(20),
    atividade VARCHAR(500),
    classe INTEGER,
    modalidade VARCHAR(60),
    emissao DATE,
    validade DATE,
    link VARCHAR(300),
    PRIMARY KEY (solicitacao, codigo_atividade)
);
CREATE INDEX ix_semad_prefixo ON crm.semad_licenca (cnpj_prefixo);
