-- Eng ERP (fase 9) — o Cadastro Nacional de Obras (CNO) da Receita nas obras: o número (F9-R01) e o que a última
-- conferência achou no arquivo aberto da Receita (F9-R02). Só as obras com número entram na conferência.

ALTER TABLE equipamento.obra
    -- o número do CNO, 12 algarismos (a tela mostra 00.000.00000/00)
    ADD COLUMN cno CHAR(12) CHECK (cno IS NULL OR cno ~ '^[0-9]{12}$'),
    -- vazio = ainda não conferido; false = o número não está no CNO
    ADD COLUMN cno_achado BOOLEAN,
    -- ativa, suspensa, paralisada, encerrada, nula ou outra (como a Receita escreve)
    ADD COLUMN cno_situacao VARCHAR(12),
    ADD COLUMN cno_situacao_data DATE,
    ADD COLUMN cno_inicio DATE,
    -- o nome empresarial do responsável (vazio quando é pessoa física: o CNO não traz o CPF)
    ADD COLUMN cno_responsavel VARCHAR(200),
    ADD COLUMN cno_responsavel_cnpj CHAR(14),
    -- quando o ERP leu esta obra no arquivo da Receita
    ADD COLUMN cno_conferido_em TIMESTAMP(3);
-- o mesmo número em duas obras é erro de digitação
CREATE UNIQUE INDEX ux_obra_cno ON equipamento.obra (cno) WHERE cno IS NOT NULL;

ALTER TABLE equipamento.ajuste
    -- a última conferência que deu certo e a versão do arquivo da Receita (o Last-Modified)
    ADD COLUMN cno_conferido_em TIMESTAMP(3),
    ADD COLUMN cno_versao VARCHAR(80),
    -- o erro da última tentativa (a Receita fora do ar, o arquivo estragado); some quando uma dá certo
    ADD COLUMN cno_erro TEXT,
    ADD COLUMN cno_erro_em TIMESTAMP(3);
