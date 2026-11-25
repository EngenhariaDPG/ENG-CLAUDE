-- Eng ERP (fase 8, etapa E) — o servidor de campo: a porta na rede local que o Eng Campo (o celular Android do
-- RT) usa para baixar os equipamentos e mandar as inspeções feitas sem internet (F8-R07). Fica desligado até o
-- RT ligar nas Configurações → Eng Campo. A chave vai no código QR do pareamento; trocar a chave desliga o
-- celular antigo. Os ajustes moram na linha única de `equipamento.ajuste` (a gravação é auditada).

ALTER TABLE equipamento.ajuste
    ADD COLUMN campo_ligado BOOLEAN NOT NULL DEFAULT false,
    ADD COLUMN campo_porta INT NOT NULL DEFAULT 8797 CHECK (campo_porta BETWEEN 1024 AND 65535),
    -- vazia até o primeiro pareamento (o ERP sorteia ao ligar)
    ADD COLUMN campo_chave VARCHAR(64) NOT NULL DEFAULT '';
