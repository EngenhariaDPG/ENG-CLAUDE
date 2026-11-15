-- Eng 2.0 — cada módulo na sua área (schema), com um dono só por tabela (ADR 0012).
-- As consultas continuam sem schema: a conexão usa search_path = base, crm, projetos, financeiro, prazos,
-- plataforma, public. Mover a tabela leva junto índices, chaves, gatilhos e sequências; os dados não mudam.
-- Tabela nova daqui em diante: sempre com o schema do dono (ex.: crm.nova_tabela).

CREATE SCHEMA IF NOT EXISTS base;
CREATE SCHEMA IF NOT EXISTS crm;
CREATE SCHEMA IF NOT EXISTS projetos;
CREATE SCHEMA IF NOT EXISTS financeiro;
CREATE SCHEMA IF NOT EXISTS prazos;
CREATE SCHEMA IF NOT EXISTS plataforma;

ALTER TABLE public.empresa SET SCHEMA base;
ALTER TABLE public.contato SET SCHEMA base;
ALTER TABLE public.ativo SET SCHEMA base;
ALTER TABLE public.tipo_equipamento SET SCHEMA base;
ALTER TABLE public.setor SET SCHEMA base;
ALTER TABLE public.setor_cnae SET SCHEMA base;
ALTER TABLE public.cnae SET SCHEMA base;
ALTER TABLE public.municipio SET SCHEMA base;
ALTER TABLE public.feriado SET SCHEMA base;
ALTER TABLE public.escritorio SET SCHEMA base;
ALTER TABLE public.tarefa SET SCHEMA base;
ALTER TABLE public.modelo_tarefa SET SCHEMA base;

ALTER TABLE public.oportunidade SET SCHEMA crm;
ALTER TABLE public.atividade SET SCHEMA crm;
ALTER TABLE public.proposta SET SCHEMA crm;
ALTER TABLE public.proposta_item SET SCHEMA crm;
ALTER TABLE public.servico_catalogo SET SCHEMA crm;
ALTER TABLE public.servico_pacote SET SCHEMA crm;
ALTER TABLE public.servico_relacionado SET SCHEMA crm;
ALTER TABLE public.servico_motivo SET SCHEMA crm;
ALTER TABLE public.motivo_compra SET SCHEMA crm;
ALTER TABLE public.segmento SET SCHEMA crm;
ALTER TABLE public.hipotese SET SCHEMA crm;
ALTER TABLE public.hipotese_motivo SET SCHEMA crm;
ALTER TABLE public.evidencia SET SCHEMA crm;
ALTER TABLE public.meta_comercial SET SCHEMA crm;
ALTER TABLE public.campanha SET SCHEMA crm;
ALTER TABLE public.campanha_lead SET SCHEMA crm;
ALTER TABLE public.lead_contato SET SCHEMA crm;
ALTER TABLE public.lead_evento SET SCHEMA crm;
ALTER TABLE public.lead_fonte SET SCHEMA crm;
ALTER TABLE public.lead_mensagem SET SCHEMA crm;
ALTER TABLE public.nao_contatar SET SCHEMA crm;
ALTER TABLE public.raio_x SET SCHEMA crm;
ALTER TABLE public.receita_cnae SET SCHEMA crm;
ALTER TABLE public.receita_empresa SET SCHEMA crm;
ALTER TABLE public.receita_estabelecimento SET SCHEMA crm;
ALTER TABLE public.receita_importacao SET SCHEMA crm;
ALTER TABLE public.receita_municipio SET SCHEMA crm;
ALTER TABLE public.receita_socio SET SCHEMA crm;
ALTER TABLE public.email_envio SET SCHEMA crm;
ALTER TABLE public.email_recebido SET SCHEMA crm;

ALTER TABLE public.projeto SET SCHEMA projetos;
ALTER TABLE public.os SET SCHEMA projetos;

ALTER TABLE public.titulo SET SCHEMA financeiro;
ALTER TABLE public.categoria_conta SET SCHEMA financeiro;
ALTER TABLE public.contrato SET SCHEMA financeiro;
ALTER TABLE public.contrato_ativo SET SCHEMA financeiro;
ALTER TABLE public.contrato_evento SET SCHEMA financeiro;

ALTER TABLE public.obrigacao SET SCHEMA prazos;
ALTER TABLE public.obrigacao_ocorrencia SET SCHEMA prazos;

ALTER TABLE public.auditoria SET SCHEMA plataforma;
ALTER TABLE public.sequencia SET SCHEMA plataforma;
ALTER TABLE public.parametro SET SCHEMA plataforma;
ALTER TABLE public.pesquisa_uso SET SCHEMA plataforma;

-- conexões abertas por outras ferramentas (psql, pgAdmin) também enxergam as áreas
DO $$ BEGIN
    EXECUTE format('ALTER DATABASE %I SET search_path = base, crm, projetos, financeiro, prazos, plataforma, public',
                   current_database());
END $$;
