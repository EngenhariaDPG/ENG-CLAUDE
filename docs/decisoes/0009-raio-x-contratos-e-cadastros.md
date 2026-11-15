# ADR 0009 — Raio-X do cliente, contratos, obrigações e cadastros validados (Eng 1.6)

**Contexto.** Usando o Eng, o engenheiro definiu o foco desta fase:
- Na parte comercial, o software para no **Raio-X do cliente** (um relatório para o vendedor), e não no contato
  automático. Se o relatório funcionar bem, automatizar contatos depois é simples.
- Na operação, o Eng cuida do resto do escritório: contratos recorrentes, obrigações, contas e o que vem pela frente.
- E **todo dado é validado**: o mesmo serviço, setor ou categoria é sempre o mesmo registro do cadastro.

**Decisões.**
- **Raio-X em duas camadas.**
  - *Regras* (sempre): dados da Receita, contatos validados e sinais por palavras-chave num vocabulário fixo de 10
    temas, com trecho e fonte. Fontes de cadastro de CNPJ não contam. Serviços indicados só do catálogo: o da
    campanha, os das hipóteses do setor do CNAE e os ligados aos temas por nome do catálogo.
  - *IA* (opcional): resumo, observações, aderência, perguntas e abordagem. A resposta é conferida: temas fora do
    vocabulário e serviços fora do catálogo são descartados.
  - O JSON fica em `raio_x` (um por lead, um por empresa); a parte da IA é guardada para reaproveitar quando só os
    dados mudam.
  - Na fila, a análise da IA do Raio-X substitui a análise antiga: uma chamada por lead.
  - A validação dos contatos roda antes, sem Maps; o Maps só entra para quem passa da nota.
- **Contratos.**
  - Uma fatura (título a receber) e uma OS de visita por contrato e competência (`contrato_id` + `competencia`,
    únicos em `titulo` e `os`), geradas pela varredura da agenda até 35 dias à frente.
  - Nada é gerado antes do início nem de antes de o contrato entrar no Eng (`primeira_competencia` e `criado_em`).
  - As OS ficam num projeto do contrato (ou no da proposta aceita).
  - Reajuste e renovação ficam registrados em `contrato_evento`. As tarefas fecham sozinhas quando o fim da
    vigência muda ou o reajuste é registrado.
- **Obrigações.**
  - Regra de vencimento (mês com menos dias usa o último dia). As ocorrências são criadas 45 dias antes, com a conta a
    pagar se a obrigação for paga.
  - Pagar a conta cumpre a ocorrência; concluir a tarefa também. Editar a regra refaz os vencimentos futuros ainda
    pendentes.
- **Próximos meses** é só leitura: junta o que existe com o que contratos e obrigações vão gerar, sem gravar nada.
- **Cadastros oficiais embarcados** (CNAE 2.3 e municípios do IBGE), para validar sem depender da base da Receita.
  Nomes comparados sem acento, maiúsculas e espaços para impedir duplicados.

**Consequências.**
- Migrations 0010 e 0011.
- Campanhas antigas viram setores na primeira abertura.
- Contratos exigem serviço marcado como recorrente no catálogo.
- Fornecedores precisam estar marcados como fornecedor para receber contas a pagar.
