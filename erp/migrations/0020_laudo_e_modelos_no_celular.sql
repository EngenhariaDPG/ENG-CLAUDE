-- Fase 16 (F16-R02, F16-R03): o celular também manda laudos, modelos de checklist novos ou corrigidos e
-- tipos de equipamento novos. Cada um entra em "Vindos do celular" como as outras mudanças; esta migração
-- só acrescenta os nomes novos à lista dos tipos de mudança que o banco aceita. Nada é apagado.
ALTER TABLE equipamento.mudanca_campo
    DROP CONSTRAINT mudanca_campo_tipo_check,
    ADD CONSTRAINT mudanca_campo_tipo_check CHECK (tipo IN ('cliente_novo', 'obra_nova', 'equipamento_novo', 'ida',
        'saida', 'obra_editada', 'equipamento_editado', 'arquivo', 'inspecao', 'cliente_editado', 'inspecao_corrigida',
        'laudo', 'modelo_novo', 'modelo_editado', 'tipo_novo'));

-- O modelo novo e o tipo novo também levam o id provisório do celular (o tipo espera o modelo, o equipamento
-- espera o tipo), como o cliente, a obra e o equipamento novos.
ALTER TABLE equipamento.mudanca_campo
    DROP CONSTRAINT ck_mudanca_nova,
    ADD CONSTRAINT ck_mudanca_nova CHECK ((tipo IN ('cliente_novo', 'obra_nova', 'equipamento_novo', 'modelo_novo',
        'tipo_novo')) = (local_id IS NOT NULL));
