-- 2.22 (ADR 0025): o Eng fica só com o Comercial. Os módulos que saíram (Técnico, Gestão, Fluxos)
-- mantêm as tabelas e os dados intactos, sem uso. O cofre de arquivos continua em uso (comprovante do
-- aceite da proposta) e passa da área dos Documentos para a da plataforma; as chaves estrangeiras
-- que apontam para ele seguem a tabela.
ALTER TABLE documentos.arquivo SET SCHEMA plataforma;
