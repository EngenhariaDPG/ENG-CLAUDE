import type {
  AgendaHoje,
  ArquivoBackup,
  CanalPersona,
  Correcao,
  DadosPersona,
  ManualVendas,
  Persona,
  AvisoRecebido,
  ConfigIntegracao,
  EstadoPorta,
  IntegracaoTela,
  SituacaoIntegracao,
  ArquivoHf,
  EstadoFuncao,
  FuncaoLigada,
  BasePublica,
  Atividade,
  BuscaRadar,
  Calculo,
  Campanha,
  Canal,
  Classificacao,
  ExigenciaCnae,
  Depoimento,
  NumerosCanalVenda,
  ObjecaoLigacao,
  PassoCadencia,
  RoteiroLigacao,
  OpcaoProposta,
  PassoInicio,
  TotalOpcao,
  PainelEditais,
  ConfigEditais,
  Edital,
  TipoParceiro,
  Parceiro,
  Verba,
  TipoObjecao,
  PassoRoteiro,
  MotivoCompra,
  FichaQualificacao,
  DadosEntrada,
  CustoCanal,
  NumerosCanal,
  ResultadoEntradas,
  PainelEntradas,
  FiltroEntrada,
  SituacaoEntrada,
  CanalEntrada,
  Entrada,
  ResumoCarteira,
  OfertaRelacionada,
  SituacaoItem,
  ResultadoCarteira,
  PainelCarteira,
  FiltroCarteira,
  ItemCarteira,
  ListaExportada,
  GrupoDeErro,
  ResultadoDoLote,
  AcaoLote,
  FiltroLead,
  ColunaFunil,
  Composicao,
  ConfigAgenda,
  ConfigAtualizacao,
  ConfigBackup,
  ConfigCampanhas,
  ConfigEmail,
  ConfigIa,
  ConfigReceita,
  ConfigValidacao,
  ConfigVendas,
  ConfiguracaoRadar,
  ConsultaCnpj,
  ContagemCampanha,
  ContagemOrigem,
  Contato,
  ContatoLead,
  Contatos,
  ContatosValidos,
  DadosReceita,
  DecisaoPiloto,
  EmailPublico,
  Empresa,
  EmpresaLista,
  Envio,
  Escritorio,
  Estagio,
  EtapaLead,
  Evidencia,
  ExecucaoPrumo,
  FichaEmpresa,
  Filtros,
  FonteContato,
  FonteRadar,
  Hipotese,
  HistoricoUso,
  InfoMaps,
  ItemMercado,
  ItemProposta,
  ItemSupervisor,
  ItemRelatorio,
  SecaoRelatorio,
  RelatorioFuncionamento,
  SituacaoRelatorio,
  JanelaPrevisao,
  Lead,
  LeadLista,
  LeadVer,
  LugarMaps,
  Manifesto,
  Mensagem,
  MensagemPrumo,
  MetaMes,
  Modelo,
  RepoHf,
  ModeloMensagem,
  ModeloProposta,
  ModeloTarefa,
  Motivo,
  MotivoPerda,
  NoticiaRadar,
  Numeros,
  Oportunidade,
  OrigemComercial,
  Pacote,
  PainelHoje,
  ParcelaProposta,
  PassoPrumo,
  Piloto,
  Placar,
  Precificacao,
  Preferencias,
  Previa,
  Progresso,
  Proposta,
  PropostaCompleta,
  RaioX,
  RaioXGravado,
  Rascunho,
  RespostaUso,
  ResultadoBusca,
  ResumoRadar,
  Revisao,
  Ritmo,
  Secao,
  Segmento,
  Servico,
  Setor,
  SituacaoHipotese,
  StatusAtualizacao,
  StatusCampanha,
  StatusEmail,
  StatusFila,
  StatusIa,
  StatusProposta,
  StatusReceita,
  StatusBasesPublicas,
  PainelSetores,
  Faixa,
  ListaDaBase,
  EmpresaDaBase,
  SetorDaCidade,
  CidadeDoPainel,
  StatusSistema,
  StatusValidacao,
  SugestaoRadar,
  TamanhoSetor,
  Tarefa,
  Taxas,
  TesteIa,
  TipoAtividade,
  TipoEvidencia,
  TipoMotivo,
  TomCampanha,
  UfImportada,
  Validacao,
  ValidacaoPublica,
} from './gerado/api';
// Tipos espelhados das structs do crate eng-core (Rust).
// Decimal chega como string ("1234.50"); datas como "AAAA-MM-DD"; data-hora como "AAAA-MM-DDTHH:MM:SS".

export type Decimal = string;
export type Data = string;
export type DataHora = string;

export interface ErroApi {
  tipo: string;
  mensagem: string;
  campo?: string;
}

// ------------------------------------------------------------ campanhas

// ------------------------------------------------------------------ agenda

// ------------------------------------------------------------------ vendas

export interface HipoteseLinha {
  id: number;
  codigo: string;
  nome: string;
  servico_id: number;
  servico_nome: string;
  preco_base: Decimal;
  segmento_id: number;
  segmento_nome: string;
  ticket: Decimal | null;
  situacao: string;
  tamanho: number | null;
  tamanho_em: DataHora | null;
  taxa_real: Decimal | null;
  notas: string | null;
  decisao: string | null;
  origem: string;
  criado_em: DataHora;
}

// ------------------------------------------------------------- manutenção

// ------------------------------------------------------------------ e-mail (1.4)

export interface RespostaEmail {
  id: number;
  de: string;
  nome_de: string | null;
  assunto: string | null;
  texto: string | null;
  recebido_em: DataHora | null;
  envio_id: number | null;
  lead_id: number | null;
  lead_nome: string | null;
  classificacao: string;
  classificado_por: string;
  estado: 'pendente' | 'confirmado' | 'ignorado';
  tarefa_id: number | null;
  criado_em: DataHora;
}

// ---------------------------------------------------------------- cadastros (1.6)

export interface CnaeOficial {
  codigo: number;
  descricao: string;
  classe: string;
  classe_descricao: string;
  secao: string;
  secao_descricao: string;
}

export interface MunicipioOficial {
  codigo_ibge: number;
  nome: string;
  uf: string;
  codigo_receita: number | null;
  ddd: number | null;
}

// ---------------------------------------------------------------- contratos

// ---------------------------------------------------------------- obrigações

// ---------------------------------------------------------------- próximos meses

// ---------------------------------------------------------------- Raio-X do cliente

// ------------------------------------------------------------------ Prumo, o assistente (2.8)
export interface AcaoPrumo {
  ferramenta: string;
  args: Record<string, unknown>;
}

// ------------------------------------------------------------------ gerados do Rust (ADR 0022)
// Estes tipos vêm de app/src/lib/gerado/api.ts; não declare de novo aqui.
export type {
  AgendaHoje,
  ArquivoBackup,
  EstadoFuncao,
  FuncaoLigada,
  CanalPersona,
  Correcao,
  DadosPersona,
  ManualVendas,
  Persona,
  AvisoRecebido,
  ConfigIntegracao,
  EstadoPorta,
  IntegracaoTela,
  SituacaoIntegracao,
  ArquivoHf,
  BasePublica,
  Atividade,
  BuscaRadar,
  Calculo,
  Campanha,
  Canal,
  Classificacao,
  ExigenciaCnae,
  Depoimento,
  NumerosCanalVenda,
  ObjecaoLigacao,
  PassoCadencia,
  RoteiroLigacao,
  OpcaoProposta,
  PassoInicio,
  TotalOpcao,
  PainelEditais,
  CidadeCno,
  ConfigObrasCno,
  ObraNaLista,
  PainelObrasCno,
  SituacaoCno,
  ConfigEditais,
  Edital,
  TipoParceiro,
  Parceiro,
  Verba,
  TipoObjecao,
  PassoRoteiro,
  MotivoCompra,
  FichaQualificacao,
  DadosEntrada,
  CustoCanal,
  NumerosCanal,
  ResultadoEntradas,
  PainelEntradas,
  FiltroEntrada,
  SituacaoEntrada,
  CanalEntrada,
  Entrada,
  ResumoCarteira,
  OfertaRelacionada,
  SituacaoItem,
  ResultadoCarteira,
  PainelCarteira,
  FiltroCarteira,
  ItemCarteira,
  ListaExportada,
  GrupoDeErro,
  ResultadoDoLote,
  AcaoLote,
  FiltroLead,
  ColunaFunil,
  Composicao,
  ConfigAgenda,
  ConfigAtualizacao,
  ConfigBackup,
  ConfigCampanhas,
  ConfigEmail,
  ConfigIa,
  ConfigReceita,
  ConfigValidacao,
  ConfigVendas,
  ConfiguracaoRadar,
  ConsultaCnpj,
  ContagemCampanha,
  ContagemOrigem,
  Contato,
  ContatoLead,
  Contatos,
  ContatosValidos,
  DadosReceita,
  DecisaoPiloto,
  EmailPublico,
  Empresa,
  EmpresaLista,
  Envio,
  Escritorio,
  Estagio,
  EtapaLead,
  Evidencia,
  ExecucaoPrumo,
  FichaEmpresa,
  Filtros,
  FonteContato,
  FonteRadar,
  Hipotese,
  HistoricoUso,
  InfoMaps,
  ItemMercado,
  ItemProposta,
  ItemSupervisor,
  ItemRelatorio,
  SecaoRelatorio,
  RelatorioFuncionamento,
  SituacaoRelatorio,
  JanelaPrevisao,
  Lead,
  LeadLista,
  LeadVer,
  LugarMaps,
  Manifesto,
  Mensagem,
  MensagemPrumo,
  MetaMes,
  Modelo,
  RepoHf,
  ModeloMensagem,
  ModeloProposta,
  ModeloTarefa,
  Motivo,
  MotivoPerda,
  NoticiaRadar,
  Numeros,
  Oportunidade,
  OrigemComercial,
  Pacote,
  PainelHoje,
  ParcelaProposta,
  PassoPrumo,
  Piloto,
  Placar,
  Precificacao,
  Preferencias,
  Previa,
  Progresso,
  Proposta,
  PropostaCompleta,
  RaioX,
  RaioXGravado,
  Rascunho,
  RespostaUso,
  ResultadoBusca,
  ResumoRadar,
  Revisao,
  Ritmo,
  Secao,
  Segmento,
  Servico,
  Setor,
  SituacaoHipotese,
  StatusAtualizacao,
  StatusCampanha,
  StatusEmail,
  StatusFila,
  StatusIa,
  StatusProposta,
  StatusReceita,
  StatusBasesPublicas,
  PainelSetores,
  Faixa,
  ListaDaBase,
  EmpresaDaBase,
  SetorDaCidade,
  CidadeDoPainel,
  StatusSistema,
  StatusValidacao,
  SugestaoRadar,
  TamanhoSetor,
  Tarefa,
  Taxas,
  TesteIa,
  TipoAtividade,
  TipoEvidencia,
  TipoMotivo,
  TomCampanha,
  UfImportada,
  Validacao,
  ValidacaoPublica,
} from './gerado/api';
