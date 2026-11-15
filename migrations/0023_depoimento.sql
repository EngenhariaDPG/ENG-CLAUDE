-- Satisfação e depoimento (ADR 0036, 2.33): o cliente autorizou usar o que disse na avaliação como depoimento.
ALTER TABLE crm.carteira_item ADD COLUMN depoimento_autorizado BOOLEAN NOT NULL DEFAULT FALSE;
