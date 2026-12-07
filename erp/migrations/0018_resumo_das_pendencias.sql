-- 1.16 (fase 14, F14-R01): o resumo das pendências no fim do relatório.
--
-- Os modelos de checklist já gravados ganham o bloco "Resumo das pendências" no relatório, antes das assinaturas
-- (sem bloco de assinaturas, no fim). Os outros blocos ficam como estão, na mesma ordem. O modelo que já tem o bloco
-- não muda. O laudo (`dados.laudo`) não muda: ele fecha com a conclusão e as recomendações.

UPDATE equipamento.modelo_checklist m
SET dados = jsonb_set(
        m.dados,
        '{relatorio,blocos}',
        -- os blocos antes das assinaturas, o resumo, e as assinaturas
        COALESCE((SELECT jsonb_agg(b ORDER BY o)
                  FROM jsonb_array_elements(m.dados -> 'relatorio' -> 'blocos') WITH ORDINALITY x (b, o)
                  WHERE b ->> 'bloco' <> 'assinaturas'), '[]'::jsonb)
        || '[{"bloco": "resumo_pendencias", "titulo": "Resumo das pendências"}]'::jsonb
        || COALESCE((SELECT jsonb_agg(b ORDER BY o)
                     FROM jsonb_array_elements(m.dados -> 'relatorio' -> 'blocos') WITH ORDINALITY x (b, o)
                     WHERE b ->> 'bloco' = 'assinaturas'), '[]'::jsonb)
    ),
    atualizado_em = LOCALTIMESTAMP(3)
WHERE jsonb_typeof(m.dados -> 'relatorio' -> 'blocos') = 'array'
  AND NOT (m.dados -> 'relatorio' -> 'blocos') @> '[{"bloco": "resumo_pendencias"}]'::jsonb;
