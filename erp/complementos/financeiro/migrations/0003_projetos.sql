-- Financeiro 1.3 — o projeto no título (Eng ERP 1.2, ADR 0047): a despesa de material, de terceiro, de
-- deslocamento ou a taxa da ART lançada no projeto, e a receita avulsa dele. O complemento não lê o ERP: guarda o
-- id do projeto e o nome para mostrar ("PRJ-2026-0007 · Inspeção NR-13"). Os títulos que vêm do ERP (parcela do
-- contrato, OS) entram no projeto pela origem, sem precisar disto.
ALTER TABLE titulo ADD COLUMN projeto_id BIGINT;
ALTER TABLE titulo ADD COLUMN projeto VARCHAR(240);
CREATE INDEX ix_titulo_projeto ON titulo (projeto_id) WHERE projeto_id IS NOT NULL;
