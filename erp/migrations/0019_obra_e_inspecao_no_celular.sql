-- 1.17 (fase 15): o Eng Campo mais independente.
--
-- F15-R03: o ponto do GPS da obra (latitude e longitude, em graus), que o celular lê no canteiro. Vazio nas obras
-- de antes e nas cadastradas sem o GPS.

ALTER TABLE equipamento.obra
    ADD COLUMN latitude DOUBLE PRECISION,
    ADD COLUMN longitude DOUBLE PRECISION,
    ADD CONSTRAINT ck_obra_ponto CHECK ((latitude IS NULL) = (longitude IS NULL));

-- F15-R02 e F15-R05: os tipos novos de mudança do celular (a correção do cliente e a da inspeção). O nome da
-- restrição é o que o PostgreSQL deu à da coluna na 0013.
ALTER TABLE equipamento.mudanca_campo
    DROP CONSTRAINT mudanca_campo_tipo_check,
    ALTER COLUMN tipo TYPE VARCHAR(30),
    ADD CONSTRAINT mudanca_campo_tipo_check CHECK (tipo IN ('cliente_novo', 'obra_nova', 'equipamento_novo', 'ida',
        'saida', 'obra_editada', 'equipamento_editado', 'arquivo', 'inspecao', 'cliente_editado', 'inspecao_corrigida'));
