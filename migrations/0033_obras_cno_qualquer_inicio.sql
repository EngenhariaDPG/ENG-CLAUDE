-- 2.57 (fase 30, F30-R01): as obras do CNO do CRM como as do JF Obras.
-- O padrão de "início nos últimos meses" era 24; o JF Obras guarda qualquer início. A configuração gravada com o
-- padrão antigo passa a 0 (qualquer início). Quem escolheu outro número fica como está.
UPDATE parametro
   SET valor = jsonb_set(valor::jsonb, '{meses}', '0'::jsonb)::text
 WHERE chave = 'obras_cno_config'
   AND valor::jsonb ->> 'meses' = '24';
