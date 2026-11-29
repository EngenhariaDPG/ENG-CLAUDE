-- 1.12 (fase 10, F10-R07): os preços de referência do SINAPI (Caixa), para a composição do serviço e do orçamento.
-- Cada importação grava o mês dela; os meses anteriores ficam (o mesmo mês importado de novo é trocado). Os preços de
-- todas as UFs ficam num JSON por item ({"MG": "123.45", ...}): cerca de 30 mil linhas por mês, não 800 mil.

CREATE TABLE catalogo.sinapi_item (
    mes DATE NOT NULL,
    desonerado BOOLEAN NOT NULL,
    tipo VARCHAR(10) NOT NULL CHECK (tipo IN ('insumo', 'composicao')),
    codigo VARCHAR(20) NOT NULL,
    descricao TEXT NOT NULL,
    unidade VARCHAR(20),
    precos JSONB NOT NULL DEFAULT '{}',
    PRIMARY KEY (mes, desonerado, tipo, codigo)
);

-- O que foi importado de cada mês.
CREATE TABLE catalogo.sinapi_importacao (
    mes DATE PRIMARY KEY,
    arquivo TEXT,
    itens INTEGER NOT NULL,
    importado_em TIMESTAMP(3) NOT NULL DEFAULT LOCALTIMESTAMP(3)
);
