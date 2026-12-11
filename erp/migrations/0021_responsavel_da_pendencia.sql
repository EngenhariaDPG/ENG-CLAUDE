-- Fase 18 (F18-R01, F18-R04): cada pendência diz quem resolve, o dono do equipamento (a locadora) ou a obra.
-- As pendências que já existem ficam do dono do equipamento (resposta do Denys, 11/12).
-- A obra diz se o relatório que vai para ela é completo (o padrão) ou só a parte dela.
ALTER TABLE equipamento.pendencia
    ADD COLUMN responsavel VARCHAR(10) NOT NULL DEFAULT 'dono'
        CONSTRAINT ck_pendencia_responsavel CHECK (responsavel IN ('dono', 'obra'));

ALTER TABLE equipamento.obra
    ADD COLUMN relatorio_so_da_obra BOOLEAN NOT NULL DEFAULT false;
