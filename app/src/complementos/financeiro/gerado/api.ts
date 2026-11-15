// Gerado de `eng-erp-financeiro` (comandos tipados, ADR 0022). NÃO EDITE À MÃO:
// ENG_GERAR_TIPOS=1 cargo test -p eng-erp-financeiro tipos_das_telas_em_dia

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
grupo: string, };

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
grupo: string, };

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
 * O número da nota fiscal emitida fora.
 */
documento_fiscal: string | null, 
/**
 * Observações.
 */
observacoes: string | null, };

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

export type FinEstornar = { 
/**
 * Id da baixa.
 */
baixa_id: number, 
/**
 * Por quê.
 */
motivo: Motivo, };

export type FinFluxo = { 
/**
 * O primeiro mês (vazio = dois meses atrás).
 */
de?: string | null, 
/**
 * Quantos meses (vazio = 6).
 */
meses?: number | null, };

export type FinPainel = Record<symbol, never>;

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

export type FormaPagamento = "pix" | "boleto" | "transferencia" | "dinheiro" | "cartao" | "cheque" | "outro";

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
retencoes_percentual: string, };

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
contas: number, };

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
cancelamento: { motivo: string, em: string | null } | null, };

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
baixas: Array<Baixa>, };

/** Cada comando tipado: o que a tela manda e o que volta. */
export interface Comandos {
  fin_baixar: { entrada: FinBaixar; saida: TituloCompleto };
  fin_cancelar: { entrada: FinCancelar; saida: TituloCompleto };
  fin_categoria_arquivar: { entrada: FinCategoriaArquivar; saida: null };
  fin_categoria_salvar: { entrada: FinCategoriaSalvar; saida: Array<Categoria> };
  fin_categorias: { entrada: FinCategorias; saida: Array<Categoria> };
  fin_conta_arquivar: { entrada: FinContaArquivar; saida: null };
  fin_conta_salvar: { entrada: FinContaSalvar; saida: Array<Conta> };
  fin_contas: { entrada: FinContas; saida: Array<Conta> };
  fin_estornar: { entrada: FinEstornar; saida: TituloCompleto };
  fin_fluxo: { entrada: FinFluxo; saida: Array<MesFluxo> };
  fin_painel: { entrada: FinPainel; saida: Painel };
  fin_recorrencia_arquivar: { entrada: FinRecorrenciaArquivar; saida: null };
  fin_recorrencia_salvar: { entrada: FinRecorrenciaSalvar; saida: Array<Recorrencia> };
  fin_recorrencias: { entrada: FinRecorrencias; saida: Array<Recorrencia> };
  fin_sincronizar: { entrada: FinSincronizar; saida: ResultadoSincronizacao };
  fin_situacao_origens: { entrada: FinSituacaoOrigens; saida: Array<SituacaoOrigem> };
  fin_titulo_salvar: { entrada: FinTituloSalvar; saida: TituloCompleto };
  fin_titulo_ver: { entrada: FinTituloVer; saida: TituloCompleto };
  fin_titulos: { entrada: FinTitulos; saida: Array<Titulo> };
}
