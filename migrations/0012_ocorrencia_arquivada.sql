-- Nada é apagado (ADR 0011 e 0022): quando a regra de uma obrigação muda, os vencimentos futuros
-- ainda pendentes passam a ser arquivados (antes eram apagados) e a varredura gera os novos.
-- O índice único (um vencimento por obrigação e data) vale só para os não arquivados.
ALTER TABLE prazos.obrigacao_ocorrencia ADD COLUMN arquivado_em TIMESTAMP(3);
DROP INDEX prazos.ux_ocorrencia;
CREATE UNIQUE INDEX ux_ocorrencia ON prazos.obrigacao_ocorrencia (obrigacao_id, vencimento) WHERE arquivado_em IS NULL;
