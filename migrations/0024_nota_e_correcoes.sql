-- 2.35: a nota da qualificação (0 a 100) entra na probabilidade da oportunidade.
ALTER TABLE crm.oportunidade ADD COLUMN IF NOT EXISTS nota_qualificacao SMALLINT;

-- uma vez só: a nota das fichas já preenchidas (a regra é a de Qualificacao::nota, 25 por item)
-- e a probabilidade pela faixa do estágio (Estagio::probabilidade_com_nota)
UPDATE crm.oportunidade o SET nota_qualificacao = q.nota
FROM (
    SELECT oportunidade_id,
           (CASE WHEN motivo_compra IS NOT NULL THEN 25 ELSE 0 END
          + CASE WHEN prazo IS NOT NULL THEN 25 ELSE 0 END
          + CASE WHEN falou_com_decisor THEN 25 ELSE 0 END
          + CASE WHEN verba = 'tem' THEN 25 ELSE 0 END)::smallint AS nota
    FROM crm.qualificacao
) q
WHERE q.oportunidade_id = o.id AND o.nota_qualificacao IS NULL;

UPDATE crm.oportunidade SET probabilidade = f.mn + (f.mx - f.mn) * nota_qualificacao / 100.0
FROM (VALUES ('prospeccao', 5, 30), ('qualificacao', 10, 45), ('visita_tecnica', 20, 55),
             ('proposta', 30, 70), ('negociacao', 50, 90)) AS f(estagio, mn, mx)
WHERE crm.oportunidade.estagio = f.estagio AND crm.oportunidade.nota_qualificacao IS NOT NULL;
