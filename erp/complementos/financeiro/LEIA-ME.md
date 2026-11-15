# Eng ERP Financeiro (complemento)

Contas a receber e a pagar, baixas, contas bancárias e caixa, plano de contas, despesas fixas e fluxo de caixa; no
1.1, impostos e retenções como tabelas com data de início (ADR 0042), conciliação OFX, cobrança, DRE, notas anexadas e
o pacote do contador — num programa à parte (`eng-erp-financeiro.exe`, sem janela) que o Eng ERP liga (ADR 0041). As telas vêm no pacote e
abrem dentro do ERP, no menu Financeiro. Instalador e versão próprios: mudou a lei, atualiza só o complemento.

| O quê | Onde |
| --- | --- |
| Banco | schema `financeiro` (dono: o usuário próprio do complemento, sem acesso ao resto do ERP); migrações próprias em `migrations/`, controle em `financeiro.migracao` |
| Tabelas | `titulo`, `baixa`, `conta`, `categoria`, `recorrencia`, `auditoria`, `sequencia`; no 1.1 `regime`, `faixa_simples`, `tributo`, `retencao`, `receita_anterior`, `extrato`, `extrato_item`, `cobranca`, `anexo` |
| Comandos | `fin_painel`, `fin_titulos`, `fin_titulo_ver`, `fin_titulo_salvar`, `fin_baixar`, `fin_estornar`, `fin_cancelar`, `fin_fluxo`, `fin_contas`, `fin_conta_salvar`, `fin_conta_arquivar`, `fin_categorias`, `fin_categoria_salvar`, `fin_categoria_arquivar`, `fin_recorrencias`, `fin_recorrencia_salvar`, `fin_recorrencia_arquivar`, `fin_sincronizar`, `fin_situacao_origens`; no 1.1 `fin_fiscal_tabelas`, `fin_regime_salvar`, `fin_faixa_salvar`, `fin_tributo_salvar`, `fin_retencao_salvar`, `fin_receita_anterior_salvar`, `fin_fiscal_arquivar`, `fin_apuracao`, `fin_impostos_lancar`, `fin_retencoes_calcular`, `fin_ofx_importar`, `fin_conciliacao`, `fin_conciliar_titulo`, `fin_conciliar_baixa`, `fin_conciliar_novo`, `fin_extrato_ignorar`, `fin_extrato_desfazer`, `fin_dre`, `fin_cobranca`, `fin_cobranca_registrar`, `fin_cobranca_contatos`, `fin_anexar`, `fin_anexo_abrir`, `fin_anexo_arquivar`, `fin_pacote_contador` |
| Regras | `src/modelo.rs`: título (pessoa, descrição, vencimento, valor; retenções entre zero e o valor; competência no mês), situação pelas baixas (quitado = baixas + descontos; saldo = valor − retenções − quitado), baixa (vazia = o saldo; não passa do saldo — o a mais é juros ou multa; data não futura), motivo obrigatório para cancelar e estornar, contas, categorias (linha do DRE) e despesas fixas |
| Fluxo | `src/fluxo.rs`: mês a mês, realizado (as baixas, desde o dia do saldo de partida de cada conta) e previsto (o saldo dos títulos em aberto pelo vencimento; os atrasados no mês de hoje); os meses de cada despesa fixa (o vencimento antes do início não conta) |
| Do ERP | `src/sincronia.rs`: as origens viram títulos a receber pela chave (de novo não duplica; aberto sem baixa acompanha valor, vencimento e descrição; o recebido não muda); as canceladas cancelam o título aberto; as despesas fixas geram os títulos a pagar até 30 dias à frente |
| Edição | o lançado à mão e sem baixa muda tudo; o que veio do ERP (ou tem baixa) só muda categoria, nota fiscal e observações |
| Telas | `app/src/complementos/financeiro` (`pnpm build:financeiro` → `telas/financeiro.js` e `.css`); falam só pelo contexto que o ERP entrega no `montar` |
| Testes | `cargo test -p eng-erp-financeiro` (regras, fluxo e o programa de verdade pela entrada e saída, com `ENG_TEST_PG`); o caminho com o ERP em `erp/crates/nucleo/tests/financeiro.rs` |
| Fiscal (1.1) | `src/fiscal/`: a linha que vale num dia é a de maior `vigente_desde` até ele (`modelo::vigente`); Simples pela receita de 12 meses (proporcional no início da atividade), faixa, alíquota efetiva e fator R; tributo = (receita acima de `receita_acima`) × presunção − base isenta, × alíquota, mensal ou no fim do trimestre; retenções com mínimo e "vale no Simples" |
| Conciliação (1.1) | `src/conciliacao/`: leitura do OFX, sugestões (mesmo lado, saldo igual até 45 dias ou parecido até 2 % e 15 dias; baixa solta de mesmo total até 5 dias) e as ações |
| Relatórios (1.1) | `src/relatorios/` (DRE e cobrança), `src/anexos.rs`, `src/contador.rs` (`ENG_PACOTE_DIR` troca a pasta nos testes) |
| Para depois | a competência das parcelas vinda do ERP (hoje o mês do vencimento; pede o ERP 0.7), resultado por contrato (pede os custos das OS), NFS-e e boleto por serviço pago |
