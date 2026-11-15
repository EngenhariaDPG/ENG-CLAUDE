// Gerado de `eng-erp-financeiro` (comandos tipados, ADR 0022). NÃO EDITE À MÃO:
// ENG_GERAR_TIPOS=1 cargo test -p eng-erp-financeiro tipos_das_telas_em_dia

export type Anexo = { 
/**
 * Id.
 */
id: number, 
/**
 * O título.
 */
titulo_id: number, 
/**
 * O nome do arquivo.
 */
nome: string, 
/**
 * O tipo (`application/pdf`).
 */
tipo: string, 
/**
 * O tamanho em bytes.
 */
tamanho: number, 
/**
 * Quando foi anexado.
 */
criado_em: string, };

export type Apuracao = { 
/**
 * O mês (dia 1).
 */
competencia: string, 
/**
 * `simples`, `presumido` ou vazio (sem regime cadastrado).
 */
regime: string | null, 
/**
 * O anexo usado (no Simples).
 */
anexo: string | null, 
/**
 * `competencia` ou `caixa`.
 */
apuracao: string | null, 
/**
 * A receita do mês.
 */
receita_mes: string, 
/**
 * A receita dos 12 meses anteriores (no Simples).
 */
rbt12: string | null, 
/**
 * O fator R em % (quando se aplica).
 */
fator_r: string | null, 
/**
 * Os impostos.
 */
impostos: Array<ImpostoApurado>, 
/**
 * A soma.
 */
total: string, 
/**
 * O que os clientes retiveram nas notas do mês (para compensar; o contador confirma).
 */
retido: string, 
/**
 * O retido por retenção (`iss`, `inss`, `irrf`, `pcc`; `outras` = sem detalhe).
 */
retido_detalhe: Record<string, string>, 
/**
 * O que conferir.
 */
avisos: Array<string>, };

export type Atrasado = { 
/**
 * Id.
 */
id: number, 
/**
 * Código.
 */
codigo: string, 
/**
 * O cliente.
 */
pessoa: string, 
/**
 * CNPJ ou CPF.
 */
pessoa_documento: string | null, 
/**
 * O que é.
 */
descricao: string, 
/**
 * O código no ERP.
 */
referencia: string | null, 
/**
 * A nota fiscal.
 */
documento_fiscal: string | null, 
/**
 * O vencimento.
 */
vencimento: string, 
/**
 * O que falta.
 */
saldo: string, 
/**
 * O último contato: canal.
 */
ultimo_canal: string | null, 
/**
 * Quando.
 */
ultimo_em: string | null, 
/**
 * O que ficou combinado.
 */
ultimo_obs: string | null, 
/**
 * O próximo contato combinado.
 */
proximo_contato: string | null, };

export type Baixa = { 
/**
 * Id.
 */
id: number, 
/**
 * A conta.
 */
conta_id: number, 
/**
 * Nome da conta.
 */
conta_nome: string, 
/**
 * O dia.
 */
data: string, 
/**
 * O que abateu.
 */
valor: string, 
/**
 * Juros.
 */
juros: string, 
/**
 * Multa.
 */
multa: string, 
/**
 * Desconto.
 */
desconto: string, 
/**
 * Como.
 */
forma: string, 
/**
 * Observação.
 */
obs: string | null, 
/**
 * Quando foi estornada (vazia = vale).
 */
estornada_em: string | null, 
/**
 * Por quê.
 */
estorno_motivo: string | null, };

export type BaseApuracao = "competencia" | "caixa";

export type CandidatoBaixa = { 
/**
 * Id da baixa.
 */
id: number, 
/**
 * O título.
 */
titulo_id: number, 
/**
 * Código do título.
 */
codigo: string, 
/**
 * `receber` ou `pagar`.
 */
tipo: string, 
/**
 * Cliente ou fornecedor.
 */
pessoa: string, 
/**
 * O dia da baixa.
 */
data: string, 
/**
 * O que passou pela conta (valor + juros + multa).
 */
total: string, };

export type CandidatoTitulo = { 
/**
 * Id.
 */
id: number, 
/**
 * Código.
 */
codigo: string, 
/**
 * `receber` ou `pagar`.
 */
tipo: string, 
/**
 * Cliente ou fornecedor.
 */
pessoa: string, 
/**
 * O que é.
 */
descricao: string, 
/**
 * Vencimento.
 */
vencimento: string, 
/**
 * O que falta.
 */
saldo: string, };

export type Categoria = { 
/**
 * Id.
 */
id: number, 
/**
 * Nome.
 */
nome: string, 
/**
 * `receita` ou `despesa`.
 */
tipo: string, 
/**
 * A linha do DRE.
 */
grupo: string, 
/**
 * Entra na folha do fator R.
 */
folha: boolean, };

export type ClienteOrigem = { 
/**
 * O id do cliente no ERP.
 */
id: number, 
/**
 * Nome (fantasia, se tiver).
 */
nome: string, 
/**
 * CNPJ ou CPF.
 */
documento: string | null, };

export type Conciliacao = { 
/**
 * A conta.
 */
conta: Conta, 
/**
 * O saldo do último extrato importado e o dia dele.
 */
saldo_extrato: string | null, 
/**
 * O dia do último extrato.
 */
extrato_ate: string | null, 
/**
 * Os pendentes, com as sugestões.
 */
pendentes: Array<ItemConciliacao>, 
/**
 * Os últimos resolvidos (conciliados ou postos de lado).
 */
resolvidos: Array<ItemExtrato>, };

export type Conta = { 
/**
 * Id.
 */
id: number, 
/**
 * Nome.
 */
nome: string, 
/**
 * `banco` ou `caixa`.
 */
tipo: string, 
/**
 * Banco.
 */
banco: string | null, 
/**
 * Agência.
 */
agencia: string | null, 
/**
 * Número.
 */
numero: string | null, 
/**
 * O saldo de partida.
 */
saldo_inicial: string, 
/**
 * O dia do saldo de partida.
 */
saldo_em: string, 
/**
 * A que vem escolhida na baixa.
 */
padrao: boolean, 
/**
 * O saldo agora.
 */
saldo: string, };

export type ContatoCobranca = { 
/**
 * Id.
 */
id: number, 
/**
 * O título.
 */
titulo_id: number, 
/**
 * `whatsapp`, `email`, `telefone` ou `outro`.
 */
canal: string, 
/**
 * O que ficou combinado.
 */
obs: string | null, 
/**
 * O próximo contato.
 */
proximo_contato: string | null, 
/**
 * Quando.
 */
criado_em: string, };

export type ConteudoAnexo = { 
/**
 * O nome.
 */
nome: string, 
/**
 * O tipo.
 */
tipo: string, 
/**
 * O arquivo em base64.
 */
conteudo: string, };

export type DadosCategoria = { 
/**
 * Nome.
 */
nome: string, 
/**
 * `receita` ou `despesa`.
 */
tipo: string, 
/**
 * A linha do DRE (`receita_servicos`, `impostos`, `custo_servicos`…).
 */
grupo: string, 
/**
 * Entra na folha do fator R do Simples (pró-labore, salários e encargos).
 */
folha: boolean, };

export type DadosConta = { 
/**
 * Nome ("Banco do Brasil PJ", "Caixa").
 */
nome: string, 
/**
 * `banco` ou `caixa`.
 */
tipo: string, 
/**
 * Banco.
 */
banco: string | null, 
/**
 * Agência.
 */
agencia: string | null, 
/**
 * Número da conta.
 */
numero: string | null, 
/**
 * O saldo no dia `saldo_em`.
 */
saldo_inicial: string, 
/**
 * O dia do saldo de partida (vazio = hoje).
 */
saldo_em: string | null, 
/**
 * A que vem escolhida na baixa.
 */
padrao: boolean, };

export type DadosFaixa = { 
/**
 * `III`, `IV` ou `V`.
 */
anexo: string, 
/**
 * 1 a 6.
 */
faixa: number, 
/**
 * Receita de 12 meses até (R$).
 */
receita_ate: string, 
/**
 * Alíquota nominal (%).
 */
aliquota: string, 
/**
 * Parcela a deduzir (R$).
 */
deduzir: string, 
/**
 * A partir de quando.
 */
vigente_desde: string | null, };

export type DadosReceitaAnterior = { 
/**
 * O mês (vira o dia 1).
 */
mes: string | null, 
/**
 * A receita bruta do mês.
 */
receita: string, 
/**
 * A folha do mês (pró-labore, salários e encargos), para o fator R.
 */
folha: string, };

export type DadosRecorrencia = { 
/**
 * O que é ("Aluguel da sala").
 */
descricao: string, 
/**
 * A quem se paga.
 */
pessoa: string | null, 
/**
 * A categoria.
 */
categoria_id: number | null, 
/**
 * O valor de cada mês.
 */
valor: string, 
/**
 * O dia do vencimento (31 vira o último dia nos meses curtos).
 */
dia_vencimento: number, 
/**
 * O primeiro mês.
 */
inicio: string | null, 
/**
 * O último (vazio = sem fim).
 */
fim: string | null, };

export type DadosRegime = { 
/**
 * A partir de quando (vira o dia 1 do mês).
 */
vigente_desde: string | null, 
/**
 * Simples ou presumido.
 */
regime: RegimeTributario, 
/**
 * O anexo do Simples (`III`, `IV` ou `V`).
 */
anexo: string | null, 
/**
 * Sujeito ao fator R (folha de 12 meses ≥ 28 % da receita: Anexo III; abaixo: Anexo V).
 */
fator_r: boolean, 
/**
 * Competência ou caixa.
 */
apuracao: BaseApuracao, 
/**
 * Quando a empresa começou (para a receita de 12 meses proporcional do primeiro ano).
 */
inicio_atividade: string | null, 
/**
 * Observações.
 */
observacoes: string | null, };

export type DadosRetencao = { 
/**
 * `iss`, `inss`, `irrf` ou `pcc`.
 */
codigo: string, 
/**
 * O nome.
 */
nome: string, 
/**
 * Alíquota (%).
 */
aliquota: string, 
/**
 * Retenção até este valor é dispensada (R$).
 */
minimo: string, 
/**
 * Vale também para a empresa do Simples.
 */
no_simples: boolean, 
/**
 * A partir de quando.
 */
vigente_desde: string | null, 
/**
 * Observações.
 */
observacoes: string | null, };

export type DadosTitulo = { 
/**
 * A receber ou a pagar.
 */
tipo: TipoTitulo, 
/**
 * O cliente ou o fornecedor.
 */
pessoa: string, 
/**
 * CNPJ ou CPF (só os números).
 */
pessoa_documento: string | null, 
/**
 * O que é.
 */
descricao: string, 
/**
 * A categoria (plano de contas).
 */
categoria_id: number | null, 
/**
 * O mês a que se refere (vazio = o do vencimento).
 */
competencia: string | null, 
/**
 * O vencimento.
 */
vencimento: string | null, 
/**
 * O valor.
 */
valor: string, 
/**
 * O que o cliente retém na nota.
 */
retencoes: string, 
/**
 * O detalhe das retenções (`{"iss": "50.00"}`), quando calculadas pelas regras (Financeiro 1.1);
 * com detalhe, `retencoes` é a soma dele.
 */
retencoes_detalhe: Record<string, string> | null, 
/**
 * O número da nota fiscal emitida fora.
 */
documento_fiscal: string | null, 
/**
 * Observações.
 */
observacoes: string | null, 
/**
 * O projeto do ERP (1.3): a despesa ou a receita lançada nele.
 */
projeto_id?: number | null, 
/**
 * O nome do projeto para mostrar ("PRJ-2026-0007 · Inspeção NR-13").
 */
projeto?: string | null, };

export type DadosTributo = { 
/**
 * O código (`pis`, `irpj`…): a linha nova com o mesmo código substitui a antiga dali em diante.
 */
codigo: string, 
/**
 * O nome.
 */
nome: string, 
/**
 * `simples`, `presumido` ou `todos`.
 */
regime: string, 
/**
 * `mensal` ou `trimestral`.
 */
periodo: string, 
/**
 * Alíquota (%).
 */
aliquota: string, 
/**
 * Presunção (% da receita que vira base; 100 = a receita inteira).
 */
presuncao: string, 
/**
 * Só a receita acima deste valor no período entra (R$).
 */
receita_acima: string, 
/**
 * Parte da base que não paga (R$ no período; o adicional do IRPJ: 60 mil no trimestre).
 */
base_isenta: string, 
/**
 * O dia do vencimento no mês seguinte ao período.
 */
vence_dia: number, 
/**
 * A partir de quando.
 */
vigente_desde: string | null, 
/**
 * Observações.
 */
observacoes: string | null, };

export type Devedor = { 
/**
 * O cliente.
 */
pessoa: string, 
/**
 * CNPJ ou CPF.
 */
documento: string | null, 
/**
 * A soma dos saldos.
 */
total: string, 
/**
 * O maior atraso, em dias.
 */
dias: number, 
/**
 * O próximo contato combinado mais cedo (vazio = nunca foi cobrado ou nada combinado).
 */
proximo_contato: string | null, 
/**
 * Cobrar hoje: nunca foi cobrado, ou o contato combinado já chegou.
 */
cobrar_hoje: boolean, 
/**
 * A mensagem pronta.
 */
mensagem: string, 
/**
 * Os títulos, do mais antigo ao mais novo.
 */
titulos: Array<Atrasado>, };

export type Dre = { 
/**
 * O mês.
 */
mes: string, 
/**
 * `competencia` ou `caixa`.
 */
base: string, 
/**
 * As linhas, de cima para baixo.
 */
linhas: Array<LinhaDre>, };

export type Faixa = { 
/**
 * Id.
 */
id: number, 
/**
 * O anexo.
 */
anexo: string, 
/**
 * 1 a 6.
 */
faixa: number, 
/**
 * Receita de 12 meses até.
 */
receita_ate: string, 
/**
 * Alíquota nominal (%).
 */
aliquota: string, 
/**
 * Parcela a deduzir.
 */
deduzir: string, 
/**
 * A partir de quando.
 */
vigente_desde: string, };

export type FinAnexar = { 
/**
 * O título.
 */
titulo_id: number, 
/**
 * O nome do arquivo.
 */
nome: string, 
/**
 * O tipo (`application/pdf`); vazio = pela extensão.
 */
tipo?: string | null, 
/**
 * O arquivo em base64.
 */
conteudo: string, };

export type FinAnexoAbrir = { 
/**
 * Id.
 */
id: number, };

export type FinAnexoArquivar = { 
/**
 * Id.
 */
id: number, };

export type FinApuracao = { 
/**
 * O mês.
 */
mes?: string | null, };

export type FinBaixar = { 
/**
 * Id do título.
 */
id: number, 
/**
 * A baixa.
 */
baixa: NovaBaixa, };

export type FinCancelar = { 
/**
 * Id do título.
 */
id: number, 
/**
 * Por quê.
 */
motivo: Motivo, };

export type FinCategoriaArquivar = { 
/**
 * Id.
 */
id: number, };

export type FinCategoriaSalvar = { 
/**
 * Id; vazio = nova.
 */
id?: number | null, 
/**
 * Os dados.
 */
dados: DadosCategoria, };

export type FinCategorias = Record<symbol, never>;

export type FinCobranca = Record<symbol, never>;

export type FinCobrancaContatos = { 
/**
 * O título.
 */
titulo_id: number, };

export type FinCobrancaRegistrar = { 
/**
 * O contato.
 */
contato: NovoContato, };

export type FinConciliacao = { 
/**
 * A conta.
 */
conta_id: number, };

export type FinConciliarBaixa = { 
/**
 * O lançamento.
 */
item_id: number, 
/**
 * A baixa.
 */
baixa_id: number, };

export type FinConciliarNovo = { 
/**
 * O lançamento.
 */
item_id: number, 
/**
 * O título.
 */
novo: NovoDoExtrato, };

export type FinConciliarTitulo = { 
/**
 * O lançamento.
 */
item_id: number, 
/**
 * O título.
 */
titulo_id: number, };

export type FinContaArquivar = { 
/**
 * Id.
 */
id: number, };

export type FinContaSalvar = { 
/**
 * Id; vazio = nova.
 */
id?: number | null, 
/**
 * Os dados.
 */
dados: DadosConta, };

export type FinContas = Record<symbol, never>;

export type FinDre = { 
/**
 * O mês (vazio = este).
 */
mes?: string | null, 
/**
 * `competencia` (padrão) ou `caixa`.
 */
base?: string | null, };

export type FinEstornar = { 
/**
 * Id da baixa.
 */
baixa_id: number, 
/**
 * Por quê.
 */
motivo: Motivo, };

export type FinExtratoDesfazer = { 
/**
 * O lançamento.
 */
item_id: number, };

export type FinExtratoIgnorar = { 
/**
 * O lançamento.
 */
item_id: number, 
/**
 * Por quê.
 */
motivo: Motivo, };

export type FinFaixaSalvar = { 
/**
 * Id; vazio = nova.
 */
id?: number | null, 
/**
 * Os dados.
 */
dados: DadosFaixa, };

export type FinFiscalArquivar = { 
/**
 * A tabela.
 */
tabela: string, 
/**
 * Id.
 */
id: number, };

export type FinFiscalTabelas = Record<symbol, never>;

export type FinFluxo = { 
/**
 * O primeiro mês (vazio = dois meses atrás).
 */
de?: string | null, 
/**
 * Quantos meses (vazio = 6).
 */
meses?: number | null, };

export type FinImpostosLancar = { 
/**
 * O mês.
 */
mes: string, };

export type FinOfxImportar = { 
/**
 * A conta.
 */
conta_id: number, 
/**
 * O nome do arquivo.
 */
arquivo: string, 
/**
 * O arquivo em base64.
 */
conteudo: string, };

export type FinPacoteContador = { 
/**
 * O mês.
 */
mes: string, };

export type FinPainel = Record<symbol, never>;

export type FinProjeto = { 
/**
 * O projeto.
 */
projeto_id: number, 
/**
 * As chaves das origens do projeto (parcelas dos contratos e OS).
 */
chaves?: Array<string> | null, };

export type FinReceitaAnteriorSalvar = { 
/**
 * Os dados.
 */
dados: DadosReceitaAnterior, };

export type FinRecorrenciaArquivar = { 
/**
 * Id.
 */
id: number, };

export type FinRecorrenciaSalvar = { 
/**
 * Id; vazio = nova.
 */
id?: number | null, 
/**
 * Os dados.
 */
dados: DadosRecorrencia, };

export type FinRecorrencias = Record<symbol, never>;

export type FinRegimeSalvar = { 
/**
 * Id; vazio = novo.
 */
id?: number | null, 
/**
 * Os dados.
 */
dados: DadosRegime, };

export type FinRetencaoSalvar = { 
/**
 * Id; vazio = nova.
 */
id?: number | null, 
/**
 * Os dados.
 */
dados: DadosRetencao, };

export type FinRetencoesCalcular = { 
/**
 * O valor da nota.
 */
valor: string, 
/**
 * A competência (vazio = este mês).
 */
competencia?: string | null, 
/**
 * Quais (`iss`, `inss`, `irrf`, `pcc`).
 */
quais: Array<string>, };

export type FinSincronizar = { 
/**
 * As origens.
 */
sincronizacao: Sincronizacao, };

export type FinSituacaoOrigens = { 
/**
 * As chaves.
 */
chaves: Array<string>, };

export type FinTituloSalvar = { 
/**
 * Id; vazio = novo.
 */
id?: number | null, 
/**
 * Os dados.
 */
dados: DadosTitulo, };

export type FinTituloVer = { 
/**
 * Id.
 */
id: number, };

export type FinTitulos = { 
/**
 * `receber` ou `pagar`.
 */
tipo?: string | null, 
/**
 * Um status, `abertos` ou `vencidos`.
 */
status?: string | null, 
/**
 * Parte do código, da pessoa, da descrição ou da referência.
 */
busca?: string | null, 
/**
 * Vencimento a partir de.
 */
de?: string | null, 
/**
 * Vencimento até.
 */
ate?: string | null, };

export type FinTributoSalvar = { 
/**
 * Id; vazio = novo.
 */
id?: number | null, 
/**
 * Os dados.
 */
dados: DadosTributo, };

export type FinanceiroProjeto = { 
/**
 * Os títulos (sem os cancelados), pelo vencimento.
 */
titulos: Array<TituloDoProjeto>, 
/**
 * A receber (líquido), total.
 */
receber: string, 
/**
 * Já recebido.
 */
recebido: string, 
/**
 * A pagar (despesas do projeto), total.
 */
pagar: string, 
/**
 * Já pago.
 */
pago: string, };

export type FormaPagamento = "pix" | "boleto" | "transferencia" | "dinheiro" | "cartao" | "cheque" | "outro";

export type Importacao = { 
/**
 * Lançamentos novos.
 */
novos: number, 
/**
 * Os que já tinham sido importados (ficaram de fora).
 */
repetidos: number, 
/**
 * O período do arquivo.
 */
de: string | null, 
/**
 * Até.
 */
ate: string | null, 
/**
 * O saldo final que o banco informa.
 */
saldo_final: string | null, };

export type ImpostoApurado = { 
/**
 * `simples` (o DAS) ou o código do tributo.
 */
codigo: string, 
/**
 * O nome.
 */
nome: string, 
/**
 * A base de cálculo.
 */
base: string, 
/**
 * A alíquota aplicada (no Simples, a efetiva).
 */
aliquota: string, 
/**
 * O valor.
 */
valor: string, 
/**
 * O vencimento.
 */
vencimento: string, 
/**
 * Como se chegou ao valor.
 */
memoria: string, };

export type ImpostosLancados = { 
/**
 * A apuração usada.
 */
apuracao: Apuracao, 
/**
 * Contas a pagar novas.
 */
criados: number, 
/**
 * Contas a pagar acertadas (o valor ou o vencimento mudou e ainda não foram pagas).
 */
atualizados: number, };

export type ItemConciliacao = { 
/**
 * O lançamento.
 */
item: ItemExtrato, 
/**
 * Títulos em aberto que batem.
 */
titulos: Array<CandidatoTitulo>, 
/**
 * Baixas já lançadas que batem.
 */
baixas: Array<CandidatoBaixa>, };

export type ItemExtrato = { 
/**
 * Id.
 */
id: number, 
/**
 * A conta.
 */
conta_id: number, 
/**
 * O dia.
 */
data: string, 
/**
 * O valor (positivo entra, negativo sai).
 */
valor: string, 
/**
 * A descrição do banco.
 */
descricao: string, 
/**
 * A baixa ligada (conciliado).
 */
baixa_id: number | null, 
/**
 * O título da baixa ligada.
 */
titulo_id: number | null, 
/**
 * O código do título da baixa ligada.
 */
titulo_codigo: string | null, 
/**
 * Quando foi posto de lado.
 */
ignorado_em: string | null, 
/**
 * Por quê.
 */
ignorado_motivo: string | null, };

export type LinhaDre = { 
/**
 * O texto.
 */
rotulo: string, 
/**
 * 0 = resultado (total), 1 = linha do plano, 2 = categoria.
 */
nivel: number, 
/**
 * O grupo (nas linhas 1 e 2).
 */
grupo: string | null, 
/**
 * No mês.
 */
mes: string, 
/**
 * No ano até o mês.
 */
ano: string, };

export type MesFluxo = { 
/**
 * O mês (dia 1).
 */
mes: string, 
/**
 * O que entrou (baixas a receber, com juros e multa).
 */
entradas: string, 
/**
 * O que saiu.
 */
saidas: string, 
/**
 * O que ainda deve entrar (saldo dos títulos a receber que vencem no mês; no mês de hoje,
 * também os atrasados).
 */
entradas_previstas: string, 
/**
 * O que ainda deve sair.
 */
saidas_previstas: string, 
/**
 * O saldo no fim do mês (realizado nos meses que passaram; projetado daqui para frente).
 */
saldo: string, };

export type Motivo = { 
/**
 * O motivo (obrigatório).
 */
motivo: string, 
/**
 * Quando (vazio = hoje).
 */
em: string | null, };

export type NovaBaixa = { 
/**
 * A conta por onde passou (vazia = a padrão).
 */
conta_id: number | null, 
/**
 * O dia (vazio = hoje).
 */
data: string | null, 
/**
 * O que abate do título (vazio = o saldo inteiro).
 */
valor: string | null, 
/**
 * Juros cobrados ou pagos.
 */
juros: string, 
/**
 * Multa.
 */
multa: string, 
/**
 * Desconto dado ou recebido (abate do título sem entrar dinheiro).
 */
desconto: string, 
/**
 * Como.
 */
forma: FormaPagamento, 
/**
 * Observação.
 */
obs: string | null, };

export type NovoContato = { 
/**
 * Os títulos cobrados.
 */
titulos: Array<number>, 
/**
 * `whatsapp`, `email`, `telefone` ou `outro`.
 */
canal: string, 
/**
 * O que ficou combinado.
 */
obs: string | null, 
/**
 * Quando cobrar de novo.
 */
proximo_contato: string | null, };

export type NovoDoExtrato = { 
/**
 * Cliente ou fornecedor (vazio = a descrição do banco).
 */
pessoa: string | null, 
/**
 * O que é (vazio = a descrição do banco).
 */
descricao: string | null, 
/**
 * A categoria.
 */
categoria_id: number | null, };

export type Origem = { 
/**
 * A chave que não muda (`parcela:12`, `os:5`).
 */
chave: string, 
/**
 * O código no ERP para mostrar (CTR-2026-0001, OS-2026-0003).
 */
referencia: string, 
/**
 * O que é ("PMOC do bloco B — nov/2026").
 */
descricao: string, 
/**
 * O cliente.
 */
cliente: ClienteOrigem, 
/**
 * O vencimento.
 */
vencimento: string, 
/**
 * O valor.
 */
valor: string, 
/**
 * O % retido na nota pelo cliente (do contrato), para o líquido previsto.
 */
retencoes_percentual: string, 
/**
 * O mês do serviço (dia 1), quando a origem sabe (a parcela do contrato, ERP 0.7). Sem ele, o
 * Financeiro usa o mês do vencimento. Campo novo opcional: o Financeiro 1.1 o ignora.
 */
competencia?: string, };

export type Pacote = { 
/**
 * A pasta do mês.
 */
pasta: string, 
/**
 * O .zip com tudo (o arquivo para mandar).
 */
zip: string, 
/**
 * Os arquivos, pelo nome.
 */
arquivos: Array<string>, };

export type Painel = { 
/**
 * A soma dos saldos das contas.
 */
saldo_contas: string, 
/**
 * A receber já vencido.
 */
receber_vencido: string, 
/**
 * A receber nos próximos 30 dias.
 */
receber_30: string, 
/**
 * A pagar já vencido.
 */
pagar_vencido: string, 
/**
 * A pagar nos próximos 30 dias.
 */
pagar_30: string, 
/**
 * Quantas contas ativas (sem nenhuma, a baixa pede para cadastrar).
 */
contas: number, 
/**
 * Títulos atrasados que precisam de contato de cobrança hoje (Financeiro 1.1).
 */
cobrar_hoje: number, };

export type ReceitaAnterior = { 
/**
 * O mês.
 */
mes: string, 
/**
 * A receita.
 */
receita: string, 
/**
 * A folha.
 */
folha: string, };

export type Recorrencia = { 
/**
 * Id.
 */
id: number, 
/**
 * O que é.
 */
descricao: string, 
/**
 * A quem se paga.
 */
pessoa: string | null, 
/**
 * A categoria.
 */
categoria_id: number | null, 
/**
 * O valor do mês.
 */
valor: string, 
/**
 * O dia do vencimento.
 */
dia_vencimento: number, 
/**
 * O primeiro mês.
 */
inicio: string, 
/**
 * O último.
 */
fim: string | null, };

export type Regime = { 
/**
 * Id.
 */
id: number, 
/**
 * A partir de quando.
 */
vigente_desde: string, 
/**
 * `simples` ou `presumido`.
 */
regime: string, 
/**
 * O anexo do Simples.
 */
anexo: string | null, 
/**
 * Sujeito ao fator R.
 */
fator_r: boolean, 
/**
 * `competencia` ou `caixa`.
 */
apuracao: string, 
/**
 * Início da atividade.
 */
inicio_atividade: string | null, 
/**
 * Observações.
 */
observacoes: string | null, };

export type RegimeTributario = "simples" | "presumido";

export type ResultadoSincronizacao = { 
/**
 * Títulos novos.
 */
criados: number, 
/**
 * Títulos acertados (valor, vencimento ou descrição mudaram).
 */
atualizados: number, 
/**
 * Títulos cancelados.
 */
cancelados: number, };

export type Retencao = { 
/**
 * Id.
 */
id: number, 
/**
 * Código.
 */
codigo: string, 
/**
 * Nome.
 */
nome: string, 
/**
 * Alíquota (%).
 */
aliquota: string, 
/**
 * Dispensada até.
 */
minimo: string, 
/**
 * Vale no Simples.
 */
no_simples: boolean, 
/**
 * A partir de quando.
 */
vigente_desde: string, 
/**
 * Observações.
 */
observacoes: string | null, };

export type RetencaoCalculada = { 
/**
 * `iss`, `inss`, `irrf` ou `pcc`.
 */
codigo: string, 
/**
 * O nome.
 */
nome: string, 
/**
 * A alíquota.
 */
aliquota: string, 
/**
 * O valor retido (zero se dispensada ou se não se aplica).
 */
valor: string, 
/**
 * Por que ficou zero, se ficou.
 */
nota: string | null, };

export type Retencoes = { 
/**
 * Cada retenção pedida.
 */
itens: Array<RetencaoCalculada>, 
/**
 * A soma.
 */
total: string, 
/**
 * O detalhe para gravar no título (`{"iss": "25.00"}`), só as que têm valor.
 */
detalhe: Record<string, string>, };

export type Sincronizacao = { 
/**
 * As origens que valem.
 */
origens: Array<Origem>, 
/**
 * As chaves das que deixaram de valer.
 */
canceladas: Array<string>, };

export type SituacaoOrigem = { 
/**
 * A chave da origem.
 */
chave: string, 
/**
 * `aberto`, `parcial`, `pago` ou `cancelado`.
 */
status: string, 
/**
 * Quanto já entrou.
 */
recebido: string, 
/**
 * Quando entrou a última baixa.
 */
recebido_em: string | null, };

export type TabelasFiscais = { 
/**
 * O regime, do mais novo ao mais velho.
 */
regimes: Array<Regime>, 
/**
 * As faixas do Simples.
 */
faixas: Array<Faixa>, 
/**
 * Os tributos sobre a receita.
 */
tributos: Array<Tributo>, 
/**
 * As retenções.
 */
retencoes: Array<Retencao>, 
/**
 * A receita de antes do programa.
 */
receitas_anteriores: Array<ReceitaAnterior>, };

export type TipoTitulo = "receber" | "pagar";

export type Titulo = { 
/**
 * Id.
 */
id: number, 
/**
 * REC-2026-0001 / PAG-2026-0001.
 */
codigo: string, 
/**
 * `receber` ou `pagar`.
 */
tipo: string, 
/**
 * `aberto`, `parcial`, `pago` ou `cancelado`.
 */
status: string, 
/**
 * A chave do que gerou o título (vazia = lançado à mão).
 */
origem: string | null, 
/**
 * O código no ERP.
 */
referencia: string | null, 
/**
 * O cliente ou o fornecedor.
 */
pessoa: string, 
/**
 * CNPJ ou CPF.
 */
pessoa_documento: string | null, 
/**
 * O que é.
 */
descricao: string, 
/**
 * A categoria.
 */
categoria_id: number | null, 
/**
 * Nome da categoria.
 */
categoria_nome: string | null, 
/**
 * O mês a que se refere.
 */
competencia: string, 
/**
 * O vencimento.
 */
vencimento: string, 
/**
 * O valor.
 */
valor: string, 
/**
 * O que o cliente retém.
 */
retencoes: string, 
/**
 * O detalhe das retenções, quando calculadas aqui.
 */
retencoes_detalhe: Record<string, string> | null, 
/**
 * O que já foi quitado (baixas + descontos).
 */
quitado: string, 
/**
 * A última baixa.
 */
ultima_baixa: string | null, 
/**
 * A nota fiscal.
 */
documento_fiscal: string | null, 
/**
 * Observações.
 */
observacoes: string | null, 
/**
 * Por que foi cancelado.
 */
cancelamento: { motivo: string, em: string | null } | null, 
/**
 * O projeto do ERP (1.3).
 */
projeto_id: number | null, 
/**
 * O nome do projeto para mostrar.
 */
projeto: string | null, };

export type TituloCompleto = { 
/**
 * O título.
 */
titulo: Titulo, 
/**
 * Valor − retenções.
 */
liquido: string, 
/**
 * O que falta.
 */
saldo: string, 
/**
 * Em aberto e com o vencimento já passado.
 */
vencido: boolean, 
/**
 * As baixas (as estornadas também).
 */
baixas: Array<Baixa>, 
/**
 * As notas e documentos anexados (Financeiro 1.1).
 */
anexos: Array<Anexo>, };

export type TituloDoProjeto = { 
/**
 * O id no Financeiro.
 */
id: number, 
/**
 * REC-2026-0001 / PAG-2026-0001.
 */
codigo: string, 
/**
 * `receber` ou `pagar`.
 */
tipo: string, 
/**
 * `aberto`, `parcial` ou `pago`.
 */
status: string, 
/**
 * O que é.
 */
descricao: string, 
/**
 * O cliente ou o fornecedor.
 */
pessoa: string, 
/**
 * O vencimento.
 */
vencimento: string, 
/**
 * O valor líquido (valor − retenções).
 */
valor: string, 
/**
 * O que já foi quitado.
 */
quitado: string, 
/**
 * Veio do ERP (parcela, OS); vazio = lançado no projeto.
 */
origem: string | null, };

export type Tributo = { 
/**
 * Id.
 */
id: number, 
/**
 * Código.
 */
codigo: string, 
/**
 * Nome.
 */
nome: string, 
/**
 * `simples`, `presumido` ou `todos`.
 */
regime: string, 
/**
 * `mensal` ou `trimestral`.
 */
periodo: string, 
/**
 * Alíquota (%).
 */
aliquota: string, 
/**
 * Presunção (%).
 */
presuncao: string, 
/**
 * Só a receita acima deste valor.
 */
receita_acima: string, 
/**
 * Base que não paga.
 */
base_isenta: string, 
/**
 * Dia do vencimento.
 */
vence_dia: number, 
/**
 * A partir de quando.
 */
vigente_desde: string, 
/**
 * Observações.
 */
observacoes: string | null, };

/** Cada comando tipado: o que a tela manda e o que volta. */
export interface Comandos {
  fin_anexar: { entrada: FinAnexar; saida: Array<Anexo> };
  fin_anexo_abrir: { entrada: FinAnexoAbrir; saida: ConteudoAnexo };
  fin_anexo_arquivar: { entrada: FinAnexoArquivar; saida: null };
  fin_apuracao: { entrada: FinApuracao; saida: Apuracao };
  fin_baixar: { entrada: FinBaixar; saida: TituloCompleto };
  fin_cancelar: { entrada: FinCancelar; saida: TituloCompleto };
  fin_categoria_arquivar: { entrada: FinCategoriaArquivar; saida: null };
  fin_categoria_salvar: { entrada: FinCategoriaSalvar; saida: Array<Categoria> };
  fin_categorias: { entrada: FinCategorias; saida: Array<Categoria> };
  fin_cobranca: { entrada: FinCobranca; saida: Array<Devedor> };
  fin_cobranca_contatos: { entrada: FinCobrancaContatos; saida: Array<ContatoCobranca> };
  fin_cobranca_registrar: { entrada: FinCobrancaRegistrar; saida: Array<Devedor> };
  fin_conciliacao: { entrada: FinConciliacao; saida: Conciliacao };
  fin_conciliar_baixa: { entrada: FinConciliarBaixa; saida: Conciliacao };
  fin_conciliar_novo: { entrada: FinConciliarNovo; saida: Conciliacao };
  fin_conciliar_titulo: { entrada: FinConciliarTitulo; saida: Conciliacao };
  fin_conta_arquivar: { entrada: FinContaArquivar; saida: null };
  fin_conta_salvar: { entrada: FinContaSalvar; saida: Array<Conta> };
  fin_contas: { entrada: FinContas; saida: Array<Conta> };
  fin_dre: { entrada: FinDre; saida: Dre };
  fin_estornar: { entrada: FinEstornar; saida: TituloCompleto };
  fin_extrato_desfazer: { entrada: FinExtratoDesfazer; saida: Conciliacao };
  fin_extrato_ignorar: { entrada: FinExtratoIgnorar; saida: Conciliacao };
  fin_faixa_salvar: { entrada: FinFaixaSalvar; saida: TabelasFiscais };
  fin_fiscal_arquivar: { entrada: FinFiscalArquivar; saida: TabelasFiscais };
  fin_fiscal_tabelas: { entrada: FinFiscalTabelas; saida: TabelasFiscais };
  fin_fluxo: { entrada: FinFluxo; saida: Array<MesFluxo> };
  fin_impostos_lancar: { entrada: FinImpostosLancar; saida: ImpostosLancados };
  fin_ofx_importar: { entrada: FinOfxImportar; saida: Importacao };
  fin_pacote_contador: { entrada: FinPacoteContador; saida: Pacote };
  fin_painel: { entrada: FinPainel; saida: Painel };
  fin_projeto: { entrada: FinProjeto; saida: FinanceiroProjeto };
  fin_receita_anterior_salvar: { entrada: FinReceitaAnteriorSalvar; saida: TabelasFiscais };
  fin_recorrencia_arquivar: { entrada: FinRecorrenciaArquivar; saida: null };
  fin_recorrencia_salvar: { entrada: FinRecorrenciaSalvar; saida: Array<Recorrencia> };
  fin_recorrencias: { entrada: FinRecorrencias; saida: Array<Recorrencia> };
  fin_regime_salvar: { entrada: FinRegimeSalvar; saida: TabelasFiscais };
  fin_retencao_salvar: { entrada: FinRetencaoSalvar; saida: TabelasFiscais };
  fin_retencoes_calcular: { entrada: FinRetencoesCalcular; saida: Retencoes };
  fin_sincronizar: { entrada: FinSincronizar; saida: ResultadoSincronizacao };
  fin_situacao_origens: { entrada: FinSituacaoOrigens; saida: Array<SituacaoOrigem> };
  fin_titulo_salvar: { entrada: FinTituloSalvar; saida: TituloCompleto };
  fin_titulo_ver: { entrada: FinTituloVer; saida: TituloCompleto };
  fin_titulos: { entrada: FinTitulos; saida: Array<Titulo> };
  fin_tributo_salvar: { entrada: FinTributoSalvar; saida: TabelasFiscais };
}
