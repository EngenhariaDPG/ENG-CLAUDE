-- Cadência de vários toques (ADR 0035, 2.32): depois do primeiro contato, os toques seguintes da campanha (dia e canal),
-- puxados pela agenda até o lead responder. O padrão é WhatsApp no dia 3, ligação no dia 7 e último e-mail no dia 14.

ALTER TABLE crm.campanha ADD COLUMN cadencia JSONB NOT NULL
    DEFAULT '[{"dia":3,"canal":"whatsapp"},{"dia":7,"canal":"ligacao"},{"dia":14,"canal":"email"}]';
