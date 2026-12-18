-- 2.55 (fase 27): as bases públicas nas campanhas e o erro da última importação.

-- 1) F27-R06: o público da campanha filtra "aparece na base" pela raiz do CNPJ. As bases que ainda não tinham o
--    índice da raiz ganham um (a PGFN tem milhões de linhas; sem o índice, a campanha fica lenta).
CREATE INDEX IF NOT EXISTS ix_pgfn_divida_raiz ON crm.pgfn_divida (left(cnpj, 8));
CREATE INDEX IF NOT EXISTS ix_sif_estabelecimento_raiz ON crm.sif_estabelecimento (left(cnpj, 8));
CREATE INDEX IF NOT EXISTS ix_semad_licenca_raiz ON crm.semad_licenca (left(cnpj_prefixo, 8));
CREATE INDEX IF NOT EXISTS ix_obra_cno_raiz ON crm.obra_cno (left(cnpj_responsavel, 8)) WHERE cnpj_responsavel IS NOT NULL;

-- 2) F27-R05: a última importação que falhou, por base (a que deu certo continua em base_publica). Uma importação
--    que dá certo apaga a linha da base.
CREATE TABLE crm.base_publica_falha (
    fonte VARCHAR(30) NOT NULL PRIMARY KEY,
    erro TEXT NOT NULL,
    falhou_em TIMESTAMP(3) NOT NULL DEFAULT LOCALTIMESTAMP(3)
);
