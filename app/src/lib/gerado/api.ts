// Gerado de `eng-core` (comandos tipados, ADR 0022). NÃO EDITE À MÃO:
// ENG_GERAR_TIPOS=1 cargo test -p eng-core tipos_das_telas_em_dia

export type Acao = { 
/**
 * Nome da ferramenta.
 */
ferramenta: string, 
/**
 * Argumentos.
 */
args: { [key in string]: JsonValue }, };

export type AcaoLote = "repesquisar" | "gerar_mensagens" | "aprovar" | "descartar" | "priorizar" | "tirar_prioridade" | "registrar_contato";

export type Aceite = { 
/**
 * Como o cliente aceitou (assinatura, whatsapp, email, verbal, pedido_compra, contrato, outro).
 */
canal?: string | null, 
/**
 * Data do aceite (padrão: hoje)
 */
em?: string | null, 
/**
 * Quem aceitou pelo cliente.
 */
por?: string | null, 
/**
 * Nº do pedido de compra ou do contrato.
 */
referencia?: string | null, 
/**
 * Valor fechado (se o cliente fechou por outro valor na conversa).
 */
valor?: string | number | null, 
/**
 * Observação sobre o aceite.
 */
obs?: string | null, 
/**
 * Caminho do comprovante (print do WhatsApp, PDF assinado…).
 */
arquivo?: string | null, 
/**
 * A opção que o cliente fechou (obrigatória na proposta com opções).
 */
opcao?: number | null, };

export type AgendaHoje = { 
/**
 * A data de hoje (do servidor)
 */
hoje: string, 
/**
 * Hoje é dia útil?
 */
dia_util: boolean, 
/**
 * Pendentes com data passada.
 */
atrasadas: Array<Tarefa>, 
/**
 * Pendentes para hoje.
 */
de_hoje: Array<Tarefa>, 
/**
 * Pendentes dos próximos dias.
 */
proximas: Array<Tarefa>, 
/**
 * Quantas foram concluídas hoje.
 */
concluidas_hoje: number, 
/**
 * Frases curtas do resumo do dia.
 */
resumo: Array<string>, };

export type AgendaHojeConsultar = Record<symbol, never>;

export type AgendaVarrer = Record<symbol, never>;

export type ArquivoBackup = { 
/**
 * Nome do arquivo.
 */
nome: string, 
/**
 * Caminho completo.
 */
caminho: string, 
/**
 * Tamanho em bytes.
 */
bytes: number, 
/**
 * Feito pelo backup automático.
 */
automatico: boolean, 
/**
 * Dia do backup (pelo nome do arquivo)
 */
data: string | null, };

export type ArquivoGerado = { 
/**
 * caminho completo do arquivo
 */
arquivo: string, };

export type ArquivoHf = { 
/**
 * Caminho no repositório.
 */
arquivo: string, 
/**
 * Tamanho.
 */
tamanho_bytes: number, 
/**
 * Quantização (Q4_K_M, Q8_0…), quando o nome diz.
 */
quantizacao: string | null, 
/**
 * Memória para rodar (GB).
 */
memoria_gb: number, 
/**
 * É o equilíbrio de tamanho e qualidade que o Eng sugere (Q4_K_M).
 */
sugerido: boolean, };

export type AssistenteExecutar = { 
/**
 * a ação proposta
 */
acao: Acao, };

export type AssistentePasso = { 
/**
 * a conversa até aqui
 */
historico: Array<MensagemPrumo>, };

export type Atividade = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Empresa (id).
 */
empresa_id: number, 
/**
 * Nome da empresa (para mostrar).
 */
empresa_nome: string | null, 
/**
 * Oportunidade (id).
 */
oportunidade_id: number | null, 
/**
 * Código da oportunidade (para mostrar).
 */
oportunidade_codigo: string | null, 
/**
 * Projeto (id).
 */
projeto_id: number | null, 
/**
 * Código do projeto (para mostrar).
 */
projeto_codigo: string | null, 
/**
 * Ligação, e-mail, WhatsApp, visita, reunião ou nota.
 */
tipo: TipoAtividade, 
/**
 * O que aconteceu.
 */
descricao: string, 
/**
 * Quando.
 */
data: string, 
/**
 * Já aconteceu (ou ainda está marcada)
 */
concluida: boolean, };

export type AtividadeArquivar = { 
/**
 * id do registro
 */
id: number, };

export type AtividadeConcluir = { 
/**
 * id do registro
 */
id: number, };

export type AtividadeListar = { 
/**
 * filtros da lista
 */
filtro?: FiltroAtividade | null, };

export type AtividadeRegistrar = { 
/**
 * empresa, oportunidade, tipo, texto e data
 */
dados: NovaAtividade, };

export type AtualizacaoBaixar = Record<symbol, never>;

export type AtualizacaoInstalar = Record<symbol, never>;

export type AtualizacaoStatus = Record<symbol, never>;

export type AtualizacaoVerificar = Record<symbol, never>;

export type AvisoRecebido = { 
/**
 * Identificador.
 */
id: number, 
/**
 * Id do aviso no ERP.
 */
aviso_id: string, 
/**
 * Tipo.
 */
tipo: string, 
/**
 * Quando aconteceu no ERP.
 */
ocorrido_em: string | null, 
/**
 * Os dados como vieram.
 */
dados: unknown, 
/**
 * Quando chegou.
 */
recebido_em: string, 
/**
 * Quando o Comercial aplicou.
 */
processado_em: string | null, 
/**
 * O que fez.
 */
resultado: string | null, 
/**
 * O erro, se não conseguiu.
 */
erro: string | null, 
/**
 * Cliente.
 */
empresa_id: number | null, 
/**
 * Nome do cliente.
 */
empresa_nome: string | null, };

export type Backups = { 
/**
 * pasta dos backups
 */
pasta: string, 
/**
 * arquivos, do mais novo para o mais velho
 */
arquivos: Array<ArquivoBackup>, 
/**
 * configuração do backup
 */
config: ConfigBackup, };

export type BaseExportada = { 
/**
 * O caminho completo do arquivo.
 */
arquivo: string, 
/**
 * As empresas no arquivo.
 */
linhas: number, };

export type BasePublica = { 
/**
 * Código ("pgfn", "sif", "semad").
 */
fonte: string, 
/**
 * Nome para a tela.
 */
nome: string, 
/**
 * O que ela diz sobre a empresa e que serviço indica.
 */
descricao: string, 
/**
 * Tamanho aproximado do download.
 */
download_bytes: number, 
/**
 * Quando foi importada (`None` = nunca).
 */
importado_em: string | null, 
/**
 * Registros guardados.
 */
registros: number, 
/**
 * Versão importada (trimestre, data do arquivo).
 */
referencia: string | null, 
/**
 * [F27-R05] O erro da última importação que falhou (só quando é mais nova que a que deu certo).
 */
falha: string | null, 
/**
 * [F27-R05] Quando a importação falhou.
 */
falhou_em: string | null, };

export type BasesCancelar = Record<symbol, never>;

export type BasesImportar = { 
/**
 * bases a importar ("pgfn", "sif", "semad")
 */
fontes: Array<string>, 
/**
 * incluir a dívida não previdenciária da PGFN (1,4 GB de download)
 */
nao_previdenciaria: boolean, };

export type BasesSancoes = { 
/**
 * O CNPJ da empresa (com ou sem a máscara).
 */
cnpj: string, };

export type BasesSetores = { 
/**
 * O código do IBGE da cidade, com 6 algarismos.
 */
municipio?: number | null, };

export type BasesStatus = Record<symbol, never>;

export type BuscaGlobal = { 
/**
 * o que procurar (sem acento e sem caixa)
 */
texto?: string | null, };

export type BuscaRadar = { 
/**
 * As palavras da busca.
 */
texto: string, 
/**
 * por que esta busca existe ("catálogo: PMOC", "cliente", "cadastrada")
 */
motivo: string, 
/**
 * rss: endereço do feed; busca: vai para o Google Notícias
 */
rss: string | null, };

export type Calculo = { 
/**
 * Maior força entre os motivos.
 */
forca_max: number, 
/**
 * Taxa de resposta esperada, pela força dos motivos (%)
 */
taxa_esperada_pct: number, 
/**
 * Taxa usada no potencial: a real (de piloto) se houver, senão a esperada.
 */
taxa_usada_pct: number, 
/**
 * A taxa usada é a real.
 */
taxa_e_real: boolean, 
/**
 * Ticket usado.
 */
ticket: string, 
/**
 * Empresas do segmento.
 */
tamanho: number | null, 
/**
 * Potencial (tamanho × taxa × ticket)
 */
potencial: string, 
/**
 * Confiança na hipótese (0–100, pelas evidências)
 */
confianca: number, 
/**
 * Prioridade (maior = mais urgente).
 */
prioridade: string, 
/**
 * Explicação em frases curtas.
 */
explicacao: Array<string>, };

export type Campanha = { 
/**
 * Os números.
 */
numeros: Numeros, 
/**
 * Nota mínima efetiva (da campanha ou de Configurações).
 */
nota_minima_efetiva: number, 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Código legível (o que aparece nas telas e documentos).
 */
codigo: string, 
/**
 * Nome da campanha.
 */
nome: string, 
/**
 * Ativa, pausada ou concluída.
 */
status: StatusCampanha, 
/**
 * O público na base da Receita.
 */
filtros: Filtros, 
/**
 * Serviço do catálogo (id).
 */
servico_id: number | null, 
/**
 * Nome do serviço (para mostrar).
 */
servico_nome: string | null, 
/**
 * O que está sendo oferecido (complementa o serviço do catálogo)
 */
oferta: string | null, 
/**
 * Canais de abordagem.
 */
canais: Array<Canal>, 
/**
 * Tom das mensagens.
 */
tom: TomCampanha, 
/**
 * Gancho da abordagem.
 */
gancho: string | null, 
/**
 * Nota mínima para escrever as mensagens (vazio = a da configuração)
 */
nota_minima: number | null, 
/**
 * Modelos de mensagem do engenheiro por canal (usados sem IA, ou como base para a IA).
 */
modelos: { [key in string]: ModeloMensagem } | null, 
/**
 * A IA lê a pesquisa e dá a nota.
 */
usar_ia_pesquisa: boolean, 
/**
 * A IA escreve as mensagens.
 */
usar_ia_mensagens: boolean, 
/**
 * Piloto: amostra pequena para testar uma hipótese antes de escalar.
 */
piloto: boolean, 
/**
 * Hipótese (id).
 */
hipotese_id: number | null, 
/**
 * Código da hipótese testada (piloto)
 */
hipotese_codigo: string | null, 
/**
 * Segmento (id).
 */
segmento_id: number | null, 
/**
 * Tamanho da amostra (piloto)
 */
amostra: number | null, 
/**
 * Meta de taxa de resposta, em % (piloto)
 */
meta_resposta_pct: number | null, 
/**
 * Meta de propostas (piloto)
 */
meta_propostas: number | null, 
/**
 * Prazo do piloto.
 */
prazo: string | null, 
/**
 * Quando foi concluída.
 */
concluida_em: string | null, 
/**
 * Quando foi criado.
 */
criado_em: string, 
/**
 * Quando foi arquivado (`None` = ativo).
 */
arquivado_em: string | null, 
/**
 * Os toques depois do primeiro contato (ADR 0035).
 */
cadencia: Array<PassoCadencia>, 
/**
 * Para quem a campanha fala (ADR 0038).
 */
persona_id: number | null, 
/**
 * Nome da persona.
 */
persona_nome: string | null, };

export type CampanhaArquivar = { 
/**
 * id do registro
 */
id: number, };

export type CampanhaAtualizarLeads = { 
/**
 * id da campanha
 */
id: number, };

export type CampanhaBaseExportar = { 
/**
 * Os filtros.
 */
filtros: Filtros, 
/**
 * A ordem (a mesma da lista).
 */
ordem?: string | null, };

export type CampanhaBaseListar = { 
/**
 * Os filtros (os mesmos da campanha nova; o setor não é obrigatório, as UFs são).
 */
filtros: Filtros, 
/**
 * "prioridade" (padrão), "capital_maior", "capital_menor", "mais_antiga", "mais_nova", "estabelecimentos" ou
 * "nome".
 */
ordem?: string | null, 
/**
 * A página (a primeira é 1).
 */
pagina?: number | null, };

export type CampanhaCadenciaSalvar = { 
/**
 * id da campanha
 */
id: number, 
/**
 * os toques (dia e canal), em dias crescentes
 */
passos: Array<PassoCadencia>, };

export type CampanhaCamposModelo = Record<symbol, never>;

export type CampanhaContar = { 
/**
 * público da campanha (UFs, setores, porte…)
 */
filtros: Filtros, };

export type CampanhaCriar = { 
/**
 * nome, público (filtros), canal, modelos e, no piloto, a hipótese testada
 */
dados: DadosCampanha, };

export type CampanhaDetalhar = { 
/**
 * id da campanha
 */
id: number, };

export type CampanhaDoLead = { 
/**
 * id da campanha
 */
id: number, 
/**
 * código (CAM-…)
 */
codigo: string, 
/**
 * nome da campanha
 */
nome: string, 
/**
 * canais em que a campanha fala com o lead
 */
canais: Array<Canal>, };

export type CampanhaEditar = { 
/**
 * id do registro
 */
id: number, 
/**
 * nome, público, canal e modelos de mensagem
 */
dados: DadosCampanha, };

export type CampanhaErros = { 
/**
 * id da campanha
 */
id: number, };

export type CampanhaExportar = { 
/**
 * id da campanha
 */
id: number, 
/**
 * quais leads (a seleção vai em `ids`)
 */
filtro?: FiltroLead | null, };

export type CampanhaFaixasCapital = Record<symbol, never>;

export type CampanhaFaixasCapitalSalvar = { 
/**
 * As faixas, da menor para a maior (a última fica sem limite).
 */
faixas: Array<Faixa>, };

export type CampanhaLeads = { 
/**
 * filtros da lista
 */
filtro?: FiltroLead | null, };

export type CampanhaListar = { 
/**
 * filtros da lista
 */
filtro?: FiltroCampanha | null, };

export type CampanhaLote = { 
/**
 * id da campanha
 */
id: number, 
/**
 * quais leads (a seleção vai em `ids`; sem `ids`, todos os que casam com o filtro)
 */
filtro?: FiltroLead | null, 
/**
 * a ação e o que ela precisa
 */
dados: DadosLote, };

export type CampanhaPersona = { 
/**
 * id da campanha
 */
id: number, 
/**
 * persona; vazio = sem persona
 */
persona_id?: number | null, };

export type CampanhaStatus = { 
/**
 * id da campanha
 */
id: number, 
/**
 * novo status
 */
status: StatusCampanha, };

export type CampanhaValidar = { 
/**
 * id da campanha
 */
id: number, 
/**
 * `true` valida de novo os já validados
 */
todos?: boolean | null, 
/**
 * consultar o Maps (padrão: o das Configurações)
 */
maps?: boolean | null, 
/**
 * só os leads deste filtro (o lote escolhido na tela); vazio = a campanha toda
 */
filtro?: FiltroLead | null, };

export type CampanhaValidarCancelar = Record<symbol, never>;

export type CampanhaValidarStatus = Record<symbol, never>;

export type CampoDeTexto = { 
/**
 * o marcador, com as chaves
 */
campo: string, 
/**
 * o que ele vira no texto
 */
descricao: string, };

export type Canal = "whatsapp" | "email" | "ligacao" | "visita";

export type CanalEntrada = "site" | "whatsapp" | "telefone" | "email" | "instagram" | "google" | "indicacao" | "outro";

export type CanalPersona = "whatsapp" | "email" | "ligacao" | "visita";

export type CarteiraArquivar = { 
/**
 * id do item
 */
id: number, };

export type CarteiraAvaliar = { 
/**
 * id do item
 */
id: number, 
/**
 * nota de 0 a 10
 */
nota: number, 
/**
 * o que o cliente disse
 */
obs?: string | null, 
/**
 * o cliente autorizou usar o que disse como depoimento
 */
depoimento?: boolean | null, };

export type CarteiraEditar = { 
/**
 * id do item
 */
id: number, 
/**
 * o que mudou
 */
dados: DadosItemCarteira, };

export type CarteiraEntregar = { 
/**
 * quais itens
 */
filtro: FiltroCarteira, 
/**
 * data da entrega
 */
em: string, };

export type CarteiraIndicacao = { 
/**
 * quais itens
 */
filtro: FiltroCarteira, };

export type CarteiraListar = { 
/**
 * filtro (aba, empresa, serviço, texto)
 */
filtro?: FiltroCarteira | null, };

export type CarteiraNaoRenova = { 
/**
 * quais itens
 */
filtro: FiltroCarteira, 
/**
 * por quê
 */
motivo?: string | null, };

export type CarteiraOfertas = { 
/**
 * só este cliente
 */
empresa_id?: number | null, };

export type CarteiraPainel = { 
/**
 * janela de "vencendo" em dias (padrão 90)
 */
dias?: number | null, };

export type CarteiraReabrir = { 
/**
 * id do item
 */
id: number, };

export type CarteiraRenovar = { 
/**
 * quais itens
 */
filtro: FiltroCarteira, };

export type CatalogoConferencia = Record<symbol, never>;

export type CatalogoJuntar = { 
/**
 * o serviço do CRM
 */
crm: number, 
/**
 * a cópia do serviço do ERP
 */
erp: number, };

export type CidadeCno = { 
/**
 * A UF.
 */
uf: string, 
/**
 * O nome do município, como o Denys escreve ("Juiz de Fora"); a comparação é sem acento e sem maiúsculas.
 */
nome: string, };

export type CidadeDoPainel = { 
/**
 * O código do IBGE com 6 algarismos.
 */
codigo: number, 
/**
 * O nome.
 */
nome: string, 
/**
 * A UF.
 */
uf: string, };

export type Classificacao = "interessado" | "retornar" | "sem_interesse" | "sair" | "auto_resposta" | "outro";

export type Cnae = { 
/**
 * Código legível (o que aparece nas telas e documentos).
 */
codigo: number, 
/**
 * Descrição da subclasse.
 */
descricao: string, 
/**
 * Classe a que pertence (4 dígitos)
 */
classe: string, 
/**
 * Descrição da classe.
 */
classe_descricao: string, 
/**
 * Seção (letra)
 */
secao: string, 
/**
 * Descrição da seção.
 */
secao_descricao: string, };

export type CnaeBuscar = { 
/**
 * código ou parte da descrição
 */
texto?: string | null, };

export type CnpjConsultar = { 
/**
 * CNPJ, com ou sem pontuação
 */
cnpj: string, };

export type ColunaFunil = { 
/**
 * O estágio.
 */
estagio: Estagio, 
/**
 * Quantas oportunidades.
 */
quantidade: number, 
/**
 * Soma dos valores estimados.
 */
total: string, 
/**
 * Soma dos valores pela probabilidade.
 */
ponderado: string, 
/**
 * As oportunidades do estágio.
 */
itens: Array<Oportunidade>, };

export type Composicao = { 
/**
 * Horas por etapa.
 */
horas: Array<HorasEtapa>, 
/**
 * Custo da hora desta proposta; vazio = o do escritório (Configurações).
 */
custo_hora: string | number | null, 
/**
 * Despesas diretas.
 */
despesas: Array<Despesa>, 
/**
 * % de impostos sobre o valor da nota (ex.: Simples Nacional).
 */
impostos_pct: string | number, 
/**
 * % de margem desejada sobre o preço.
 */
margem_pct: string | number, };

export type ConexaoPublica = { 
/**
 * servidor
 */
host: string, 
/**
 * porta
 */
porta: number, 
/**
 * usuário
 */
usuario: string, 
/**
 * nome do banco
 */
banco: string, };

export type ConferenciaCatalogo = { 
/**
 * O ERP é o dono do catálogo agora.
 */
erp_e_dono: boolean, 
/**
 * Os pares de mesmo nome, para confirmar um a um.
 */
pares: Array<ParDoCatalogo>, 
/**
 * Os serviços do CRM ainda sem par no ERP (continuam valendo nas oportunidades antigas).
 */
sem_par: Array<ServicoNaConferencia>, };

export type ConfigAgenda = { 
/**
 * Máximo de tarefas automáticas por dia (as urgentes não contam).
 */
limite_diario: number, 
/**
 * Dias depois do envio da proposta para cobrar retorno.
 */
followup_dias: Array<number>, 
/**
 * Dias de atraso para cobrar um título (sem uso desde a 2.22; o valor fica guardado).
 */
cobranca_dias: Array<number>, 
/**
 * Dias antes do vencimento de um item da carteira para lembrar da renovação (60 e 30).
 */
renovacao_dias: Array<number>, 
/**
 * Dias depois da entrega para pedir a avaliação e uma indicação.
 */
indicacao_dias: number, 
/**
 * Dias depois da entrega para oferecer os serviços relacionados ao que foi comprado.
 */
relacionado_dias: number, 
/**
 * Lembrete semanal do questionário de uso (sexta-feira).
 */
questionario_semanal: boolean, 
/**
 * Dias sem resposta para o follow-up do lead (sem uso desde a 2.32: cada campanha tem a sua
 * cadência de toques, ADR 0035; o valor fica guardado).
 */
followup_lead_dias: number, };

export type ConfigAtualizacao = { 
/**
 * Procurar versão nova ao abrir o app.
 */
verificar: boolean, 
/**
 * Endereço do manifesto de versões (JSON). Vazio = não procura.
 */
url: string, };

export type ConfigBackup = { 
/**
 * Faz o backup sozinho uma vez por dia.
 */
automatico: boolean, 
/**
 * Backups diários mantidos.
 */
manter_diarios: number, 
/**
 * Backups mensais mantidos (o primeiro de cada mês).
 */
manter_mensais: number, };

export type ConfigCampanhas = { 
/**
 * Nota mínima (0–100) para gerar mensagens de contato.
 */
nota_minima: number, 
/**
 * Fila pausada (nenhuma campanha é processada).
 */
fila_pausada: boolean, 
/**
 * Usar navegador sem janela (Edge/Chrome). Desligado = só download simples das páginas.
 */
usar_navegador: boolean, 
/**
 * Caminho do navegador (vazio = procura Edge e Chrome).
 */
navegador: string | null, 
/**
 * Segundos mínimos entre dois acessos ao mesmo site.
 */
intervalo_site_s: number, 
/**
 * Páginas lidas por site (início + sobre/serviços/contato).
 */
paginas_por_site: number, 
/**
 * Busca na web: modelo de URL com `{q}` (vazio = o buscador escolhido).
 */
url_busca: string | null, 
/**
 * Buscador: "google" (padrão, lido da página no navegador; sem navegador cai no DuckDuckGo),
 * "duckduckgo" ou "bing".
 */
buscador: string, 
/**
 * Mostrar a janela do navegador enquanto pesquisa (vê a busca e resolve verificações).
 */
mostrar_navegador: boolean, 
/**
 * Quantos dos primeiros resultados da busca abrir, além do site da empresa (0 a 5).
 */
resultados_lidos: number, 
/**
 * Ler o Google Maps pela página (sem a API) durante a pesquisa.
 */
ler_maps: boolean, 
/**
 * Pesquisar na internet. Desligado = resumo só com os dados da Receita.
 */
pesquisar_web: boolean, 
/**
 * Ler o Instagram e o Facebook da empresa no Raio-X com a conta do escritório (o login é
 * feito por você no perfil de navegador das redes). Desligado = só o link.
 */
redes_com_login: boolean, };

export type ConfigConexao = { 
/**
 * Endereço do servidor do banco.
 */
host: string, 
/**
 * Porta.
 */
porta: number, 
/**
 * Usuário.
 */
usuario: string, 
/**
 * Senha (vazia no banco embutido, que confia na conexão local)
 */
senha: string, 
/**
 * Nome do banco.
 */
banco: string, };

export type ConfigEditais = { 
/**
 * UFs (siglas).
 */
ufs: Array<string>, 
/**
 * Modalidades do PNCP: 4 concorrência eletrônica, 5 concorrência presencial, 6 pregão
 * eletrônico, 7 pregão presencial, 8 dispensa, 9 inexigibilidade.
 */
modalidades: Array<number>, 
/**
 * Palavras no objeto (sem acento, sem diferença de maiúsculas).
 */
palavras: Array<string>, 
/**
 * Propostas que encerram até tantos dias à frente.
 */
dias: number, };

export type ConfigEmail = { 
/**
 * Envio e leitura ligados.
 */
ativo: boolean, 
/**
 * Endereço que envia e recebe (ex.: fulano@gmail.com).
 */
endereco: string, 
/**
 * Senha de app do Google (16 letras), não a senha da conta.
 */
senha_app: string, 
/**
 * Nome que aparece para quem recebe (vazio = responsável do escritório).
 */
nome_remetente: string | null, 
/**
 * Servidor SMTP (envio)
 */
smtp_host: string, 
/**
 * Porta do SMTP.
 */
smtp_porta: number, 
/**
 * Servidor IMAP (leitura)
 */
imap_host: string, 
/**
 * Porta do IMAP.
 */
imap_porta: number, 
/**
 * "tls" (padrão do Gmail), "starttls" ou "nenhuma" (só para testes locais).
 */
seguranca: string, 
/**
 * Primeiros contatos por dia no começo; sobe `aumento_semanal` por semana até `limite_maximo`.
 */
limite_inicial: number, 
/**
 * Teto de primeiros contatos por dia.
 */
limite_maximo: number, 
/**
 * Quanto o limite sobe por semana.
 */
aumento_semanal: number, 
/**
 * Janela de envio (horas, dias úteis).
 */
hora_inicio: number, 
/**
 * Hora em que os envios param (exclusiva)
 */
hora_fim: number, 
/**
 * Segundos mínimos entre dois envios.
 */
intervalo_min_s: number, 
/**
 * Acrescenta "responda SAIR" no primeiro contato.
 */
rodape_sair: boolean, 
/**
 * Lê a caixa de entrada atrás de respostas aos e-mails enviados pelo Eng.
 */
ler_respostas: boolean, 
/**
 * Remetentes dos e-mails do formulário do site (ex.: "wordpress@meusite.com.br"): cada e-mail
 * deles vira um contato que chegou.
 */
formulario_remetentes: Array<string>, 
/**
 * Trecho do assunto que marca o e-mail do formulário (ex.: "Novo contato"); vazio = só pelo
 * remetente.
 */
formulario_assunto: string, };

export type ConfigIa = { 
/**
 * Id do modelo instalado (ver `ia::modelos`). `None` = ainda não instalado.
 */
modelo: string | null, 
/**
 * "cpu", "vulkan" ou "cuda".
 */
backend: string | null, 
/**
 * Threads de CPU (0 = automático: metade dos núcleos).
 */
threads: number, 
/**
 * Tamanho do contexto em tokens.
 */
contexto: number, 
/**
 * Servidor compatível com OpenAI já existente (Ollama, LM Studio…). Se preenchido, não usa o llama.cpp embutido.
 */
url_externa: string | null, 
/**
 * Nome do modelo no servidor externo.
 */
modelo_externo: string | null, 
/**
 * Versão do llama.cpp a baixar.
 */
versao_llama: string, 
/**
 * Onde baixar o llama.cpp (releases do GitHub)
 */
url_llama: string, 
/**
 * Onde baixar os modelos (Hugging Face)
 */
url_modelos: string, 
/**
 * Modelos que você achou na busca do Hugging Face e adicionou (além da lista do Eng).
 */
modelos_hf: Array<ModeloHf>, 
/**
 * Usar o modelo e o motor que o outro produto (Eng Comercial ou Eng ERP) já baixou, em vez de
 * baixar de novo (ADR 0040). Ligado por padrão.
 */
aproveitar_outros: boolean, };

export type ConfigIntegracao = { 
/**
 * A porta de integração está aberta.
 */
ativo: boolean, 
/**
 * Porta TCP.
 */
porta: number, 
/**
 * Aceita o ERP de outro computador da rede (senão, só deste computador).
 */
na_rede: boolean, 
/**
 * A chave que o ERP manda em `Authorization: Bearer …` (gerada ao ligar).
 */
chave: string, };

export type ConfigObrasCno = { 
/**
 * As cidades (até 30).
 */
cidades: Array<CidadeCno>, 
/**
 * As situações (padrão: só as ativas).
 */
situacoes: Array<SituacaoCno>, 
/**
 * Só as obras que começaram nos últimos tantos meses (0 = todas, o padrão desde a fase 30).
 */
meses: number, 
/**
 * [F25-R01] As faixas de tamanho pela área (m²), da menor para a maior; a última não tem limite.
 */
faixas: Array<Faixa>, };

export type ConfigPrimeiraAbertura = { 
/**
 * O assistente foi feito ou pulado.
 */
feita: boolean, };

export type ConfigReceita = { 
/**
 * Espaço máximo que a base local pode ocupar no banco (GB).
 */
limite_disco_gb: number, 
/**
 * Endereço WebDAV dos dados abertos.
 */
url: string, 
/**
 * Endereço de download (`{token}`, `{mes}` e `{arquivo}` são substituídos).
 */
url_download: string, 
/**
 * Código de compartilhamento da pasta pública da Receita.
 */
token: string, 
/**
 * Mês fixo ("2026-09"). Vazio = o mais recente.
 */
mes: string | null, 
/**
 * Manter os .zip baixados (acelera importar outra UF no mesmo mês).
 */
manter_arquivos: boolean, 
/**
 * Arquivos baixados ao mesmo tempo (1 a 6).
 */
downloads_simultaneos: number, };

export type ConfigValidacao = { 
/**
 * Chave da API do Google (Places API New). Vazio = valida sem o Maps.
 */
maps_chave: string, 
/**
 * Endereço da API (trocado só em testes).
 */
maps_url: string, 
/**
 * Consultas ao Maps por mês (o Google dá 1.000 grátis por mês nesta faixa).
 */
maps_limite_mes: number, 
/**
 * Consulta o Maps sozinho para os leads que passam da nota mínima.
 */
maps_automatico: boolean, 
/**
 * Telefone/e-mail em mais empresas que isto = provável contador ou escritório.
 */
limite_compartilhado: number, 
/**
 * Confere se o domínio do e-mail recebe e-mail (registro MX).
 */
verificar_email_dominio: boolean, 
/**
 * Serviço de DNS por HTTPS usado para o MX.
 */
dns_url: string, 
/**
 * A chave gratuita do Portal da Transparência (fase 24, F24-R01): os contratos federais no Raio-X.
 * Vazio = o Raio-X pula essa fonte. Como a do Google: em branco mantém, "-" apaga, não vai para a tela.
 */
transparencia_chave: string, };

export type ConfigVendas = { 
/**
 * Taxa esperada de fechamento (%) pela força do melhor motivo: [força 1, 2, 3, 4, 5].
 */
taxa_por_forca: [number, number, number, number, number], 
/**
 * Amostra padrão do piloto.
 */
amostra_piloto: number, 
/**
 * Meta de resposta do piloto (%).
 */
meta_resposta_pct: number, 
/**
 * Meta de propostas do piloto.
 */
meta_propostas: number, 
/**
 * Prazo do piloto (dias).
 */
prazo_piloto_dias: number, 
/**
 * Abaixo desta taxa de resposta (%), sugere abandonar.
 */
abandonar_abaixo_pct: number, 
/**
 * Margem mínima do escritório (% do preço): a composição do preço avisa quando a proposta fica
 * abaixo.
 */
margem_minima_pct: number, };

export type ConfiguracaoRadar = { 
/**
 * buscas que a próxima rodada vai fazer (automáticas e cadastradas)
 */
buscas: Array<BuscaRadar>, 
/**
 * fontes cadastradas pelo engenheiro
 */
fontes: Array<FonteRadar>, 
/**
 * quando rodou pela última vez (texto do parâmetro)
 */
ultima_rodada: string | null, 
/**
 * notícias guardadas
 */
noticias: number, 
/**
 * notícias coletadas nos últimos 7 dias
 */
noticias_semana: number, };

export type Consulta = { 
/**
 * Fonte consultada.
 */
fonte: string, 
/**
 * ok, nada, falhou, bloqueado, pulado.
 */
situacao: string, 
/**
 * Detalhe para a tela (o que achou, o erro, por que pulou).
 */
detalhe: string, 
/**
 * Quando foi feita.
 */
em: string | null, };

export type ConsultaCnpj = { 
/**
 * o que a Receita devolveu
 */
dados: DadosReceita, 
/**
 * empresa já cadastrada com o mesmo CNPJ
 */
empresa_existente: EmpresaExistente | null, };

export type ContagemCampanha = { 
/**
 * Empresas encontradas.
 */
total: number, 
/**
 * Com telefone.
 */
com_telefone: number, 
/**
 * Com celular.
 */
com_celular: number, 
/**
 * Com e-mail.
 */
com_email: number, 
/**
 * Amostra para a tela.
 */
amostra: Array<EmpresaDaAmostra>, 
/**
 * UFs dos filtros que ainda não foram importadas.
 */
ufs_faltando: Array<string>, };

export type ContagemEmail = { 
/**
 * Na fila.
 */
fila: number, 
/**
 * Enviados hoje.
 */
enviados_hoje: number, 
/**
 * Primeiros contatos enviados hoje.
 */
primeiros_hoje: number, 
/**
 * Limite de primeiros contatos hoje.
 */
limite_hoje: number, 
/**
 * Com erro.
 */
erros: number, 
/**
 * Respostas esperando a confirmação do engenheiro.
 */
respostas_pendentes: number, };

export type ContagemOrigem = { 
/**
 * A origem (ou o motivo)
 */
chave: string | null, 
/**
 * Quantas.
 */
quantidade: number, 
/**
 * Valor somado.
 */
valor: string | null, };

export type Contato = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Empresa (id).
 */
empresa_id: number, 
/**
 * Nome.
 */
nome: string, 
/**
 * Cargo ou função.
 */
cargo: string | null, 
/**
 * Telefone.
 */
telefone: string | null, 
/**
 * WhatsApp.
 */
whatsapp: string | null, 
/**
 * E-mail.
 */
email: string | null, 
/**
 * É o contato principal da empresa.
 */
principal: boolean, };

export type ContatoArquivar = { 
/**
 * id do registro
 */
id: number, };

export type ContatoLead = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Lead (id).
 */
lead_id: number, 
/**
 * Telefone, WhatsApp ou e-mail.
 */
tipo: string, 
/**
 * O número ou o endereço.
 */
valor: string, 
/**
 * Veio da Receita.
 */
da_receita: boolean, 
/**
 * Onde o contato apareceu.
 */
fontes: Array<FonteContato> | null, 
/**
 * Confirmado, achado fora da Receita, só na Receita, provável contador, inválido….
 */
status: string, 
/**
 * Observação livre.
 */
observacao: string | null, 
/**
 * Quando foi alterado pela última vez.
 */
atualizado_em: string, };

export type ContatoSalvar = { 
/**
 * contato a editar; vazio cria um novo
 */
id?: number | null, 
/**
 * empresa, nome, cargo, e-mail e telefones
 */
dados: DadosContato, };

export type Contatos = { 
/**
 * Telefones.
 */
telefones: Array<string>, 
/**
 * E-mails.
 */
emails: Array<string>, 
/**
 * WhatsApp.
 */
whatsapp: Array<string>, 
/**
 * Perfis em redes sociais.
 */
redes: Array<string>, };

export type ContatosValidos = { 
/**
 * Telefone.
 */
telefone: string | null, 
/**
 * WhatsApp.
 */
whatsapp: string | null, 
/**
 * E-mail.
 */
email: string | null, 
/**
 * Valores que não devem ser usados (contador, inválido, errado).
 */
descartados: Array<string>, };

export type ContratoDoErp = { 
/**
 * Id no ERP (o atalho "Abrir no Eng ERP" usa).
 */
id_erp: number, 
/**
 * Número do contrato.
 */
numero: string, 
/**
 * Empresa no CRM (vazio: o CNPJ não está cadastrado aqui).
 */
empresa_id: number | null, 
/**
 * Nome da empresa.
 */
empresa_nome: string | null, 
/**
 * O objeto do contrato.
 */
descricao: string | null, 
/**
 * Início.
 */
inicio: string | null, 
/**
 * Fim (renovação).
 */
fim: string | null, 
/**
 * Valor mensal.
 */
valor_mensal: string | null, 
/**
 * Valor total.
 */
valor_total: string | null, };

export type Conversao = { 
/**
 * Empresa (id).
 */
empresa_id: number, 
/**
 * Oportunidade (id).
 */
oportunidade_id: number, 
/**
 * A empresa já existia no CRM (só ligou o lead a ela)
 */
empresa_existente: boolean, };

export type Correcao = { 
/**
 * Identificador.
 */
id: number, 
/**
 * Canal (whatsapp, email, ligacao, visita).
 */
canal: string, 
/**
 * Campanha da mensagem.
 */
campanha_id: number | null, 
/**
 * Nome da campanha.
 */
campanha_nome: string | null, 
/**
 * Lead da mensagem.
 */
lead_id: number | null, 
/**
 * Assunto que a IA escreveu (e-mail).
 */
assunto_antes: string | null, 
/**
 * O texto da IA.
 */
antes: string, 
/**
 * O assunto corrigido.
 */
assunto_depois: string | null, 
/**
 * O texto corrigido.
 */
depois: string, 
/**
 * Quando corrigiu pela primeira vez.
 */
criado_em: string, 
/**
 * Última correção.
 */
atualizado_em: string, 
/**
 * Esquecida em (nada é apagado).
 */
arquivado_em: string | null, };

export type CorrecaoEsquecer = { 
/**
 * id da correção
 */
id: number, };

export type CorrecaoListar = Record<symbol, never>;

export type CustoCanal = { 
/**
 * Mês (o primeiro dia).
 */
mes: string, 
/**
 * Canal.
 */
canal: string, 
/**
 * Anúncio ou campanha (vazio = o canal todo).
 */
anuncio: string, 
/**
 * Quanto gastou.
 */
valor: string, };

export type DadosCampanha = { 
/**
 * Nome da campanha.
 */
nome?: string | null, 
/**
 * O público na base da Receita.
 */
filtros?: Filtros | null, 
/**
 * Serviço do catálogo (id).
 */
servico_id?: number | null, 
/**
 * O que está sendo oferecido (texto livre; complementa o serviço do catálogo).
 */
oferta?: string | null, 
/**
 * Canais de abordagem.
 */
canais?: Array<Canal> | null, 
/**
 * Tom das mensagens (padrão: consultivo)
 */
tom?: TomCampanha | null, 
/**
 * Gancho/argumento da abordagem ("NR-12 com fiscalização intensificada…").
 */
gancho?: string | null, 
/**
 * Nota mínima para escrever as mensagens.
 */
nota_minima?: number | null, 
/**
 * Modelos de mensagem por canal ("email", "whatsapp", "ligacao", "visita"...).
 */
modelos?: { [key in string]: ModeloMensagem } | null, 
/**
 * None = sim (padrão).
 */
usar_ia_pesquisa?: boolean | null, 
/**
 * A IA escreve as mensagens (padrão: sim)
 */
usar_ia_mensagens?: boolean | null, 
/**
 * Campanha piloto (amostra aleatória de uma hipótese).
 */
piloto?: boolean | null, 
/**
 * Hipótese (id).
 */
hipotese_id?: number | null, 
/**
 * Segmento (id).
 */
segmento_id?: number | null, 
/**
 * Tamanho da amostra do piloto (padrão 25).
 */
amostra?: number | null, 
/**
 * Meta de taxa de resposta, em % (piloto)
 */
meta_resposta_pct?: number | null, 
/**
 * Meta de propostas (piloto)
 */
meta_propostas?: number | null, 
/**
 * Prazo do piloto.
 */
prazo?: string | null, };

export type DadosContato = { 
/**
 * Empresa (id).
 */
empresa_id?: number | null, 
/**
 * Nome.
 */
nome?: string | null, 
/**
 * Cargo ou função.
 */
cargo?: string | null, 
/**
 * Telefone.
 */
telefone?: string | null, 
/**
 * WhatsApp.
 */
whatsapp?: string | null, 
/**
 * E-mail.
 */
email?: string | null, 
/**
 * É o contato principal da empresa.
 */
principal?: boolean | null, };

export type DadosContatoLead = { 
/**
 * Canal do contato.
 */
canal?: Canal | null, 
/**
 * "enviado", "sem_resposta", "interessado", "sem_interesse", "retornar", "nao_contatar"
 */
resultado?: string | null, 
/**
 * O que aconteceu.
 */
descricao?: string | null, 
/**
 * Quando retornar (resultado "retornar"); vira tarefa na agenda.
 */
retornar_em?: string | null, };

export type DadosConversao = { 
/**
 * Serviço do catálogo (id).
 */
servico_id?: number | null, 
/**
 * Valor estimado da oportunidade.
 */
valor_estimado?: string | number | null, 
/**
 * Título da oportunidade (padrão: o serviço e a empresa)
 */
titulo?: string | null, 
/**
 * Estágio inicial da oportunidade (padrão: qualificação)
 */
estagio?: Estagio | null, 
/**
 * Cadastrar sócios como contatos.
 */
incluir_socios?: boolean | null, };

export type DadosConversaoEntrada = { 
/**
 * Serviço do catálogo (vazio: o que o contato pediu).
 */
servico_id?: number | null, 
/**
 * Valor estimado.
 */
valor_estimado: string | null, 
/**
 * Título (vazio: serviço — quem).
 */
titulo?: string | null, 
/**
 * Empresa já cadastrada (vazio: acha pelo CNPJ ou cadastra).
 */
empresa_id?: number | null, };

export type DadosEmpresa = { 
/**
 * Razão social.
 */
razao_social: string, 
/**
 * Nome fantasia.
 */
nome_fantasia: string | null, 
/**
 * CNPJ.
 */
cnpj: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * UF (sigla do estado).
 */
uf: string | null, 
/**
 * Endereço (rua, número, complemento).
 */
endereco: string | null, 
/**
 * Bairro.
 */
bairro: string | null, 
/**
 * CEP.
 */
cep: string | null, 
/**
 * Texto do setor (preenchido pelo Eng a partir de `setor_id`; não aceita texto solto).
 */
segmento: string | null, 
/**
 * Setor cadastrado (Campanhas → Setores).
 */
setor_id: number | null, 
/**
 * É cliente (padrão) e/ou fornecedor (contas a pagar).
 */
cliente: boolean | null, 
/**
 * É fornecedor (contas a pagar)
 */
fornecedor: boolean, 
/**
 * CNAE principal.
 */
cnae: string | null, 
/**
 * Porte da empresa na Receita.
 */
porte: string | null, 
/**
 * Data de abertura na Receita.
 */
data_abertura: string | null, 
/**
 * Situação na Receita.
 */
situacao_receita: string | null, 
/**
 * `true` quando os dados vieram da consulta à Receita agora.
 */
consultado_receita: boolean, 
/**
 * De onde veio o contato.
 */
origem: string | null, 
/**
 * Telefone.
 */
telefone: string | null, 
/**
 * E-mail.
 */
email: string | null, 
/**
 * Observações livres.
 */
observacoes: string | null, };

export type DadosEntrada = { 
/**
 * Por onde chegou.
 */
canal?: CanalEntrada | null, 
/**
 * Quando chegou (padrão: agora).
 */
recebido_em?: string | null, 
/**
 * Anúncio ou campanha que trouxe.
 */
anuncio?: string | null, 
/**
 * Quem.
 */
nome?: string | null, 
/**
 * A empresa dela.
 */
empresa_nome?: string | null, 
/**
 * CNPJ.
 */
cnpj?: string | null, 
/**
 * Telefone ou WhatsApp.
 */
telefone?: string | null, 
/**
 * E-mail.
 */
email?: string | null, 
/**
 * Cidade.
 */
cidade?: string | null, 
/**
 * O que pediu.
 */
mensagem?: string | null, 
/**
 * Serviço do catálogo.
 */
servico_id?: number | null, };

export type DadosEvidencia = { 
/**
 * Tipo da evidência.
 */
tipo?: TipoEvidencia | null, 
/**
 * O que foi visto.
 */
descricao?: string | null, 
/**
 * Endereço para abrir na tela.
 */
link?: string | null, 
/**
 * Padrão: os pontos do tipo. "Contra" aceita de -10 a -25.
 */
pontos?: number | null, 
/**
 * De onde veio (padrão: engenheiro)
 */
origem?: string | null, };

export type DadosExigencia = { 
/**
 * Começo do CNAE (2 a 7 dígitos; pontos, traço e barra são ignorados).
 */
cnae_prefixo: string, 
/**
 * Código do tema.
 */
tema: string, 
/**
 * O que a empresa é obrigada a ter ou fazer.
 */
exigencia: string, 
/**
 * Norma ou lei.
 */
norma?: string | null, 
/**
 * O serviço do Eng ERP que atende, pelo código lá (2.44, F5-R03).
 */
servico_codigo_erp?: string | null, };

export type DadosFonte = { 
/**
 * Nome da fonte.
 */
nome: string, 
/**
 * `rss` ou `busca`
 */
tipo: string, 
/**
 * Endereço (rua, número, complemento).
 */
endereco: string, 
/**
 * Ligada (padrão: sim)
 */
ativo?: boolean | null | null, };

export type DadosHipotese = { 
/**
 * Nome (vazio = o serviço e o segmento)
 */
nome?: string | null, 
/**
 * Serviço do catálogo (id).
 */
servico_id?: number | null, 
/**
 * Segmento (id).
 */
segmento_id?: number | null, 
/**
 * Ticket esperado.
 */
ticket?: string | number | null, 
/**
 * Motivos de compra (ids)
 */
motivos?: Array<number> | null, 
/**
 * Anotações livres.
 */
notas?: string | null, 
/**
 * De onde veio (padrão: engenheiro)
 */
origem?: string | null, };

export type DadosInteresse = { 
/**
 * Serviço do catálogo.
 */
servico_id?: number | null, 
/**
 * Valor da sua proposta (vazio: o estimado do edital).
 */
valor_estimado: string | null, };

export type DadosInteresseObra = { 
/**
 * O serviço do catálogo.
 */
servico_id?: number | null, 
/**
 * O valor estimado da proposta.
 */
valor_estimado: string | null, };

export type DadosItemCarteira = { 
/**
 * O que foi vendido.
 */
descricao?: string | null, 
/**
 * Serviço recorrente.
 */
recorrente?: boolean | null, 
/**
 * Quanto o contrato recorrente rende por mês.
 */
valor_mensal: string | null, 
/**
 * Meses de validade.
 */
validade_meses?: number | null, 
/**
 * Quando foi entregue.
 */
entregue_em?: string | null, 
/**
 * Quando vence (vazio: a entrega mais a validade).
 */
vence_em?: string | null, };

export type DadosItemProposta = { 
/**
 * Serviço do catálogo (id).
 */
servico_id?: number | null, 
/**
 * Descrição do item (padrão: a do serviço)
 */
descricao?: string | null, 
/**
 * Quantidade (padrão: 1)
 */
qtd?: string | number | null, 
/**
 * Valor unitário (padrão: o preço base do serviço)
 */
valor_unitario?: string | number | null, 
/**
 * A opção do item (vazio: comum a todas).
 */
opcao?: number | null, };

export type DadosLote = { 
/**
 * O que fazer.
 */
acao: AcaoLote, 
/**
 * Por que descartou (ação "descartar").
 */
motivo?: string | null, 
/**
 * Põe as empresas na lista de não contatar (ação "descartar").
 */
nao_contatar?: boolean | null, 
/**
 * O contato feito (ação "registrar_contato").
 */
contato?: DadosContatoLead | null, };

export type DadosMensagem = { 
/**
 * Canal da mensagem.
 */
canal?: Canal | null, 
/**
 * Assunto (e-mail)
 */
assunto?: string | null, 
/**
 * Texto da mensagem.
 */
conteudo?: string | null, };

export type DadosModeloProposta = { 
/**
 * Nome do modelo.
 */
nome?: string | null, 
/**
 * Serviço do catálogo (id).
 */
servico_id?: number | null, 
/**
 * Seções do documento.
 */
secoes?: Array<Secao> | null, 
/**
 * Parcelas combinadas.
 */
parcelas?: Array<ParcelaProposta> | null, 
/**
 * Condições de pagamento.
 */
condicoes_pagamento?: string | null, 
/**
 * Prazo de execução.
 */
prazo_execucao?: string | null, 
/**
 * Observações livres.
 */
observacoes?: string | null, 
/**
 * É o modelo padrão.
 */
padrao?: boolean | null, };

export type DadosMotivo = { 
/**
 * Tipo do motivo.
 */
tipo?: TipoMotivo | null, 
/**
 * O motivo.
 */
descricao?: string | null, 
/**
 * Referência.
 */
referencia?: string | null, 
/**
 * Padrão: a força do tipo. Pode ser menor, nunca maior.
 */
forca?: number | null, 
/**
 * Serviços do catálogo (ids)
 */
servicos?: Array<number> | null, 
/**
 * "engenheiro" (padrão) ou "ia".
 */
origem?: string | null, };

export type DadosOportunidade = { 
/**
 * Empresa (id).
 */
empresa_id?: number | null, 
/**
 * Título da oportunidade.
 */
titulo?: string | null, 
/**
 * Serviço do catálogo (id).
 */
servico_id?: number | null, 
/**
 * Valor estimado do negócio.
 */
valor_estimado?: string | number | null, 
/**
 * Só na criação; depois use `op_mover`.
 */
estagio?: Estagio | null, 
/**
 * Data da próxima atividade combinada.
 */
proxima_atividade_em?: string | null, 
/**
 * Obrigatória na criação.
 */
origem_comercial?: OrigemComercial | null, 
/**
 * Quem indicou, qual parceiro, etc.
 */
origem_detalhe?: string | null, 
/**
 * Campanha (id).
 */
campanha_id?: number | null, 
/**
 * Hipótese (id).
 */
hipotese_id?: number | null, 
/**
 * Parceiro que indicou (vazio na edição mantém o atual).
 */
parceiro_id?: number | null, };

export type DadosPacote = { 
/**
 * nome do pacote (básico, completo…)
 */
nome?: string | null, 
/**
 * o que está incluído
 */
escopo?: string | null, 
/**
 * prazo de entrega em dias
 */
prazo_dias?: number | null, 
/**
 * preço fechado
 */
preco?: string | number | null, };

export type DadosParceiro = { 
/**
 * Nome.
 */
nome?: string | null, 
/**
 * Tipo.
 */
tipo?: TipoParceiro | null, 
/**
 * Empresa cadastrada.
 */
empresa_id?: number | null, 
/**
 * Pessoa de contato.
 */
contato?: string | null, 
/**
 * Telefone.
 */
telefone?: string | null, 
/**
 * E-mail.
 */
email?: string | null, 
/**
 * Cidade.
 */
cidade?: string | null, 
/**
 * Comissão (% do valor vendido).
 */
comissao_pct: string | null, 
/**
 * Observações.
 */
obs?: string | null, };

export type DadosPersona = { 
/**
 * Nome curto.
 */
nome?: string | null, 
/**
 * Cargo.
 */
cargo?: string | null, 
/**
 * Que empresa é.
 */
empresa?: string | null, 
/**
 * Dores (uma por linha).
 */
dores?: string | null, 
/**
 * Ganhos (um por linha).
 */
ganhos?: string | null, 
/**
 * Objeções ("objeção: resposta", uma por linha).
 */
objecoes?: string | null, 
/**
 * Como falar com ela.
 */
como_falar?: string | null, 
/**
 * Canal preferido.
 */
canal_preferido?: CanalPersona | null, };

export type DadosPesquisaLead = { 
/**
 * Site.
 */
site?: string | null, 
/**
 * O que a empresa faz, em poucas linhas.
 */
resumo?: string | null, 
/**
 * Anotações livres.
 */
notas?: string | null, 
/**
 * Nota 0–100 dada pelo engenheiro (substitui a da IA).
 */
nota?: number | null, 
/**
 * Quem decide a compra (nome e cargo)
 */
decisor?: string | null, 
/**
 * Telefones achados.
 */
telefones?: Array<string> | null, 
/**
 * E-mails achados.
 */
emails?: Array<string> | null, 
/**
 * WhatsApp.
 */
whatsapp?: Array<string> | null, };

export type DadosProposta = { 
/**
 * Validade da proposta.
 */
validade?: string | null, 
/**
 * Condições de pagamento.
 */
condicoes_pagamento?: string | null, 
/**
 * Prazo de execução.
 */
prazo_execucao?: string | null, 
/**
 * Observações livres.
 */
observacoes?: string | null, 
/**
 * 2.9 — ausentes mantêm o que está.
 */
secoes?: Array<Secao> | null, 
/**
 * Parcelas combinadas.
 */
parcelas?: Array<ParcelaProposta> | null, 
/**
 * O documento mostra os itens com preço.
 */
mostrar_itens?: boolean | null, 
/**
 * Desconto em reais.
 */
desconto?: string | number | null, 
/**
 * As opções (duas ou três; lista vazia tira as opções).
 */
opcoes?: Array<OpcaoProposta> | null, };

export type DadosQualificacao = { 
/**
 * Por que compra agora.
 */
motivo_compra?: MotivoCompra | null, 
/**
 * Detalhe do motivo.
 */
motivo_detalhe?: string | null, 
/**
 * Até quando precisa.
 */
prazo?: string | null, 
/**
 * Quem decide.
 */
decisor?: string | null, 
/**
 * Já falou com quem decide.
 */
falou_com_decisor?: boolean | null, 
/**
 * Verba.
 */
verba?: Verba | null, 
/**
 * Concorrentes.
 */
concorrentes?: string | null, 
/**
 * Tamanho.
 */
tamanho?: string | null, 
/**
 * Data da visita técnica.
 */
visita_em?: string | null, 
/**
 * O que ficou da visita.
 */
visita_obs?: string | null, 
/**
 * O roteiro marcado.
 */
roteiro?: Array<PassoRoteiro> | null, };

export type DadosReceita = { 
/**
 * CNPJ.
 */
cnpj: string, 
/**
 * Razão social.
 */
razao_social: string, 
/**
 * Nome fantasia.
 */
nome_fantasia: string | null, 
/**
 * "ATIVA", "BAIXADA", "INAPTA", "SUSPENSA", "NULA"
 */
situacao: string | null, 
/**
 * Data da última mudança de situação.
 */
data_situacao: string | null, 
/**
 * Data de abertura na Receita.
 */
data_abertura: string | null, 
/**
 * "6422-1/00 — Bancos múltiplos, com carteira comercial"
 */
cnae: string | null, 
/**
 * Natureza jurídica (ex.: "206-2 — Sociedade Empresária Limitada")
 */
natureza_juridica: string | null, 
/**
 * Porte da empresa na Receita.
 */
porte: string | null, 
/**
 * Endereço (rua, número, complemento).
 */
endereco: string | null, 
/**
 * Bairro.
 */
bairro: string | null, 
/**
 * CEP.
 */
cep: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * UF (sigla do estado).
 */
uf: string | null, 
/**
 * Telefone.
 */
telefone: string | null, 
/**
 * E-mail.
 */
email: string | null, 
/**
 * Sócios e administradores.
 */
socios: Array<Socio>, 
/**
 * Qual API respondeu.
 */
fonte: string, };

export type DadosSegmento = { 
/**
 * Nome do segmento.
 */
nome?: string | null, 
/**
 * O público na base da Receita.
 */
filtros?: Filtros | null, };

export type DadosServico = { 
/**
 * Nome do serviço.
 */
nome?: string | null, 
/**
 * Unidade de venda (padrão: serviço)
 */
unidade?: string | null, 
/**
 * Preço base por unidade.
 */
preco_base?: string | number | null, 
/**
 * O serviço exige ART.
 */
exige_art?: boolean | null, 
/**
 * É serviço recorrente.
 */
recorrente?: boolean | null, 
/**
 * Itens do checklist da OS.
 */
checklist_padrao?: Array<string> | null, 
/**
 * Documentos que todo projeto deste serviço deve ter.
 */
docs_obrigatorios?: Array<string> | null, 
/**
 * Texto padrão do item na proposta.
 */
descricao_padrao?: string | null, 
/**
 * Validade em meses (o serviço vence e gera o próximo: inspeção, laudo)
 */
validade_meses?: number | null, 
/**
 * `None` = não mexe; lista = substitui.
 */
pacotes?: Array<DadosPacote> | null, 
/**
 * Serviços relacionados (ids), para sugerir junto.
 */
relacionados?: Array<number> | null, 
/**
 * Motivos de compra (ids) que o serviço atende.
 */
motivos?: Array<number> | null, 
/**
 * Temas do Raio-X que o serviço atende (`None` = não mexe; códigos desconhecidos são descartados).
 */
temas?: Array<string> | null, };

export type DadosSetor = { 
/**
 * Nome do setor.
 */
nome?: string | null, 
/**
 * Observação livre.
 */
observacao?: string | null, 
/**
 * Códigos de 7 dígitos (aceita "4120-4/00").
 */
cnaes?: Array<JsonValue> | null, 
/**
 * Lista ("construtora, incorporadora") ou vazio.
 */
palavras?: string | null, 
/**
 * Inclui empresas que têm o CNAE como atividade secundária.
 */
incluir_secundarios?: boolean | null, 
/**
 * De onde veio (`engenheiro` se vazio)
 */
origem?: string | null, };

export type DadosTarefa = { 
/**
 * O que fazer, numa linha.
 */
titulo?: string | null, 
/**
 * Detalhes.
 */
descricao?: string | null, 
/**
 * Dia em que vence (vazio = hoje)
 */
data?: string | null, 
/**
 * Prioridade (maior = mais urgente).
 */
prioridade?: number | null, 
/**
 * Empresa (id).
 */
empresa_id?: number | null, 
/**
 * Oportunidade (id).
 */
oportunidade_id?: number | null, };

export type DadosUso = { 
/**
 * Horas na semana gastas com o que não é engenharia (comercial, cobrança, papelada).
 */
horas_fora_engenharia?: string | number | null, 
/**
 * Horas de engenharia na semana.
 */
horas_engenharia?: string | number | null, 
/**
 * O que mais atrapalhou na semana.
 */
maior_dor?: string | null, 
/**
 * Semana da resposta (padrão: esta)
 */
data?: string | null, };

export type DecisaoPiloto = "escalar" | "ajustar" | "abandonar";

export type DecisorReceita = { 
/**
 * nome do sócio
 */
nome: string, 
/**
 * qualificação na Receita (Sócio-Administrador, Diretor…)
 */
qualificacao: string, };

export type Demanda = { 
/**
 * Como o pedido chegou.
 */
canal?: string | null, 
/**
 * Quando o pedido chegou.
 */
data?: string | null, 
/**
 * O que o cliente pediu.
 */
resumo?: string | null, };

export type Depoimento = { 
/**
 * Item da carteira (id).
 */
item_id: number, 
/**
 * Empresa.
 */
empresa_nome: string, 
/**
 * O serviço.
 */
descricao: string, 
/**
 * Nota (0 a 10).
 */
nota: number, 
/**
 * O que disse.
 */
texto: string, 
/**
 * Quando.
 */
em: string, };

export type Despesa = { 
/**
 * O que é.
 */
descricao: string, 
/**
 * Valor.
 */
valor: string | number, };

export type Edital = { 
/**
 * Número de controle do PNCP.
 */
numero: string, 
/**
 * CNPJ do órgão.
 */
orgao_cnpj: string, 
/**
 * Órgão.
 */
orgao: string, 
/**
 * Município.
 */
municipio: string | null, 
/**
 * UF.
 */
uf: string | null, 
/**
 * Modalidade.
 */
modalidade: string, 
/**
 * Objeto.
 */
objeto: string, 
/**
 * Valor estimado.
 */
valor: string | null, 
/**
 * Encerramento das propostas.
 */
encerra_em: string | null, 
/**
 * Onde abrir.
 */
link: string | null, 
/**
 * As palavras que casaram.
 */
palavras: Array<string>, 
/**
 * novo, interesse, descartado.
 */
situacao: string, 
/**
 * Oportunidade criada (id).
 */
oportunidade_id: number | null, 
/**
 * Código da oportunidade.
 */
oportunidade_codigo: string | null, 
/**
 * Por que descartou.
 */
motivo: string | null, 
/**
 * Quando o Eng achou.
 */
encontrado_em: string, };

export type EditalBusca = { 
/**
 * pede para parar
 */
cancelar: boolean, };

export type EditalBuscar = Record<symbol, never>;

export type EditalConfigSalvar = { 
/**
 * a configuração
 */
config: ConfigEditais, };

export type EditalDescartar = { 
/**
 * números de controle
 */
numeros: Array<string>, 
/**
 * por quê
 */
motivo?: string | null, };

export type EditalInteresse = { 
/**
 * número de controle do PNCP
 */
numero: string, 
/**
 * serviço e valor
 */
dados: DadosInteresse, };

export type EditalPainel = { 
/**
 * situação, texto, encerrados
 */
filtro?: FiltroEditais | null, };

export type EditalReabrir = { 
/**
 * número de controle
 */
numero: string, };

export type EmailCancelar = { 
/**
 * id do registro
 */
id: number, };

export type EmailEnfileirarCampanha = { 
/**
 * id da campanha
 */
id: number, };

export type EmailEnfileirarLead = { 
/**
 * id do lead
 */
id: number, };

export type EmailEnviar = { 
/**
 * destinatário, assunto, texto e o registro ligado
 */
dados: NovoEnvio, };

export type EmailEnvios = { 
/**
 * filtros da lista
 */
filtro?: FiltroEnvio | null, };

export type EmailLerAgora = Record<symbol, never>;

export type EmailPublico = { 
/**
 * há uma senha de app salva
 */
tem_senha: boolean, 
/**
 * Envio e leitura ligados.
 */
ativo: boolean, 
/**
 * Endereço que envia e recebe (ex.: fulano@gmail.com).
 */
endereco: string, 
/**
 * Senha de app do Google (16 letras), não a senha da conta.
 */
senha_app: string, 
/**
 * Nome que aparece para quem recebe (vazio = responsável do escritório).
 */
nome_remetente: string | null, 
/**
 * Servidor SMTP (envio)
 */
smtp_host: string, 
/**
 * Porta do SMTP.
 */
smtp_porta: number, 
/**
 * Servidor IMAP (leitura)
 */
imap_host: string, 
/**
 * Porta do IMAP.
 */
imap_porta: number, 
/**
 * "tls" (padrão do Gmail), "starttls" ou "nenhuma" (só para testes locais).
 */
seguranca: string, 
/**
 * Primeiros contatos por dia no começo; sobe `aumento_semanal` por semana até `limite_maximo`.
 */
limite_inicial: number, 
/**
 * Teto de primeiros contatos por dia.
 */
limite_maximo: number, 
/**
 * Quanto o limite sobe por semana.
 */
aumento_semanal: number, 
/**
 * Janela de envio (horas, dias úteis).
 */
hora_inicio: number, 
/**
 * Hora em que os envios param (exclusiva)
 */
hora_fim: number, 
/**
 * Segundos mínimos entre dois envios.
 */
intervalo_min_s: number, 
/**
 * Acrescenta "responda SAIR" no primeiro contato.
 */
rodape_sair: boolean, 
/**
 * Lê a caixa de entrada atrás de respostas aos e-mails enviados pelo Eng.
 */
ler_respostas: boolean, 
/**
 * Remetentes dos e-mails do formulário do site (ex.: "wordpress@meusite.com.br"): cada e-mail
 * deles vira um contato que chegou.
 */
formulario_remetentes: Array<string>, 
/**
 * Trecho do assunto que marca o e-mail do formulário (ex.: "Novo contato"); vazio = só pelo
 * remetente.
 */
formulario_assunto: string, };

export type EmailReenviar = { 
/**
 * id do envio
 */
id: number, };

export type EmailRespostaConfirmar = { 
/**
 * id do registro
 */
id: number, 
/**
 * classificação certa da resposta (interessado, sem interesse, fora…)
 */
classificacao: Classificacao, };

export type EmailRespostas = { 
/**
 * só as deste estado (`pendente`, `confirmada`…)
 */
estado?: string | null, };

export type EmailStatus = Record<symbol, never>;

export type EmailTestar = { 
/**
 * configuração ainda não salva (senha vazia = a salva)
 */
email?: ConfigEmail | null, };

export type Empresa = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Código legível (o que aparece nas telas e documentos).
 */
codigo: string, 
/**
 * Razão social.
 */
razao_social: string, 
/**
 * Nome fantasia.
 */
nome_fantasia: string | null, 
/**
 * CNPJ.
 */
cnpj: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * UF (sigla do estado).
 */
uf: string | null, 
/**
 * Endereço (rua, número, complemento).
 */
endereco: string | null, 
/**
 * Bairro.
 */
bairro: string | null, 
/**
 * CEP.
 */
cep: string | null, 
/**
 * Segmento antigo (texto livre), de antes dos setores.
 */
segmento: string | null, 
/**
 * Setor (id).
 */
setor_id: number | null, 
/**
 * Código IBGE do município.
 */
municipio_ibge: number | null, 
/**
 * É cliente (já comprou do escritório)
 */
cliente: boolean, 
/**
 * É fornecedor (contas a pagar)
 */
fornecedor: boolean, 
/**
 * CNAE principal.
 */
cnae: string | null, 
/**
 * Porte da empresa na Receita.
 */
porte: string | null, 
/**
 * Data de abertura na Receita.
 */
data_abertura: string | null, 
/**
 * Situação na Receita na última consulta (ATIVA, BAIXADA…)
 */
situacao_receita: string | null, 
/**
 * Quando os dados da Receita foram consultados.
 */
consultado_receita_em: string | null, 
/**
 * De onde veio o contato (indicação, site, campanha…)
 */
origem: string | null, 
/**
 * Telefone.
 */
telefone: string | null, 
/**
 * E-mail.
 */
email: string | null, 
/**
 * Observações livres.
 */
observacoes: string | null, 
/**
 * Quando foi criado.
 */
criado_em: string, 
/**
 * Quando foi arquivado (`None` = ativo).
 */
arquivado_em: string | null, };

export type EmpresaArquivar = { 
/**
 * id do registro
 */
id: number, 
/**
 * `false` desarquiva (padrão `true`)
 */
arquivar?: boolean | null, };

export type EmpresaCriar = { 
/**
 * razão social, CNPJ, endereço, contatos e classificação
 */
dados: DadosEmpresa, };

export type EmpresaDaAmostra = { 
/**
 * CNPJ (só dígitos)
 */
cnpj: string, 
/**
 * nome fantasia, ou a razão social
 */
nome: string, 
/**
 * município
 */
cidade: string | null, 
/**
 * UF
 */
uf: string, 
/**
 * atividade principal
 */
cnae: string | null, 
/**
 * prioridade calculada (maior aborda antes)
 */
prioridade: number, };

export type EmpresaDaBase = { 
/**
 * O CNPJ (só algarismos).
 */
cnpj: string, 
/**
 * A razão social.
 */
razao_social: string, 
/**
 * O nome fantasia.
 */
nome_fantasia?: string | null, 
/**
 * O município.
 */
cidade?: string | null, 
/**
 * A UF.
 */
uf: string, 
/**
 * O bairro.
 */
bairro?: string | null, 
/**
 * A atividade principal.
 */
cnae?: string | null, 
/**
 * O porte ("01" ME, "03" EPP, "05" demais).
 */
porte?: string | null, 
/**
 * O capital social.
 */
capital?: number | null, 
/**
 * A natureza jurídica (código da Receita, sem o traço).
 */
natureza_juridica?: number | null, 
/**
 * A data de abertura.
 */
abertura?: string | null, 
/**
 * Os estabelecimentos da empresa na base (matriz e filiais).
 */
estabelecimentos: number, 
/**
 * É a matriz.
 */
matriz: boolean, 
/**
 * Telefone 1.
 */
telefone1?: string | null, 
/**
 * Telefone 2.
 */
telefone2?: string | null, 
/**
 * E-mail.
 */
email?: string | null, 
/**
 * A prioridade (0 a 100, só com os dados da Receita).
 */
prioridade: number, };

export type EmpresaEditar = { 
/**
 * id do registro
 */
id: number, 
/**
 * razão social, CNPJ, endereço, contatos e classificação
 */
dados: DadosEmpresa, };

export type EmpresaExistente = { 
/**
 * id da empresa
 */
id: number, 
/**
 * nome fantasia, ou a razão social
 */
nome: string, };

export type EmpresaFicha = { 
/**
 * id do registro
 */
id: number, };

export type EmpresaLista = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Código legível (o que aparece nas telas e documentos).
 */
codigo: string, 
/**
 * Razão social.
 */
razao_social: string, 
/**
 * Nome fantasia.
 */
nome_fantasia: string | null, 
/**
 * CNPJ.
 */
cnpj: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * UF (sigla do estado).
 */
uf: string | null, 
/**
 * Segmento antigo (texto livre)
 */
segmento: string | null, 
/**
 * Telefone.
 */
telefone: string | null, 
/**
 * Nome do contato principal.
 */
contato_principal: string | null, 
/**
 * Oportunidades em aberto no funil.
 */
oportunidades_abertas: number, 
/**
 * Quando foi arquivado (`None` = ativo).
 */
arquivado_em: string | null, };

export type EmpresaListar = { 
/**
 * filtros da lista
 */
filtro?: FiltroEmpresa | null, };

export type EmpresaVer = { 
/**
 * id do registro
 */
id: number, };

export type EmpresasNaUf = { 
/**
 * sigla da UF
 */
uf: string, 
/**
 * quantas empresas
 */
empresas: number, };

export type Entrada = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Quando chegou.
 */
recebido_em: string, 
/**
 * Por onde chegou.
 */
canal: CanalEntrada, 
/**
 * Anúncio ou campanha que trouxe (ex.: "Google Ads PMOC").
 */
anuncio: string | null, 
/**
 * Quem escreveu ou ligou.
 */
nome: string | null, 
/**
 * A empresa dela.
 */
empresa_nome: string | null, 
/**
 * CNPJ, se informou.
 */
cnpj: string | null, 
/**
 * Telefone ou WhatsApp.
 */
telefone: string | null, 
/**
 * E-mail.
 */
email: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * O que pediu.
 */
mensagem: string | null, 
/**
 * Serviço do catálogo que pediu (id).
 */
servico_id: number | null, 
/**
 * Nome do serviço.
 */
servico_nome: string | null, 
/**
 * Situação.
 */
situacao: SituacaoEntrada, 
/**
 * Quando foi respondida.
 */
respondida_em: string | null, 
/**
 * Minutos até a resposta.
 */
minutos_resposta: number | null, 
/**
 * Empresa cadastrada (id).
 */
empresa_id: number | null, 
/**
 * Oportunidade criada (id).
 */
oportunidade_id: number | null, 
/**
 * Código da oportunidade.
 */
oportunidade_codigo: string | null, 
/**
 * Estágio da oportunidade.
 */
oportunidade_estagio: string | null, 
/**
 * Por que foi descartada.
 */
motivo: string | null, 
/**
 * A tarefa "responder" (id).
 */
tarefa_id: number | null, 
/**
 * Quando foi registrada.
 */
criado_em: string, };

export type EntradaArquivar = { 
/**
 * id do contato
 */
id: number, };

export type EntradaConverter = { 
/**
 * id do contato
 */
id: number, 
/**
 * serviço, valor, título e empresa (vazios: o que o contato trouxe)
 */
dados?: DadosConversaoEntrada | null, };

export type EntradaCustoSalvar = { 
/**
 * mês, canal, anúncio e valor
 */
custo: CustoCanal, };

export type EntradaDescartar = { 
/**
 * quais contatos
 */
filtro: FiltroEntrada, 
/**
 * por quê
 */
motivo?: string | null, };

export type EntradaListar = { 
/**
 * situação, canal, texto, período
 */
filtro?: FiltroEntrada | null, };

export type EntradaPainel = { 
/**
 * período em dias (padrão 90)
 */
dias?: number | null, };

export type EntradaReabrir = { 
/**
 * id do contato
 */
id: number, };

export type EntradaRegistrar = { 
/**
 * canal, quem, contato e o que pediu
 */
dados: DadosEntrada, };

export type EntradaResponder = { 
/**
 * quais contatos
 */
filtro: FiltroEntrada, };

export type Envio = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Tipo do envio.
 */
tipo: TipoEnvio, 
/**
 * Lead (id).
 */
lead_id: number | null, 
/**
 * Empresa (id).
 */
empresa_id: number | null, 
/**
 * Tarefa da agenda (id).
 */
tarefa_id: number | null, 
/**
 * Destinatário.
 */
para: string, 
/**
 * Nome do destinatário.
 */
nome_para: string | null, 
/**
 * Assunto.
 */
assunto: string, 
/**
 * Texto.
 */
corpo: string, 
/**
 * Message-ID do e-mail (para casar as respostas)
 */
message_id: string, 
/**
 * Message-ID do e-mail que este responde.
 */
em_resposta_a: string | null, 
/**
 * Na fila, enviado, erro ou cancelado.
 */
estado: string, 
/**
 * Tentativas de envio.
 */
tentativas: number, 
/**
 * O último erro de envio.
 */
erro: string | null, 
/**
 * A partir de quando pode sair.
 */
agendado_para: string, 
/**
 * Quando saiu.
 */
enviado_em: string | null, 
/**
 * Quando foi criado.
 */
criado_em: string, };

export type ErpAbrir = { 
/**
 * a tela do Eng ERP
 */
rota: string, };

export type ErpContratos = { 
/**
 * só os desta empresa
 */
empresa_id?: number | null, };

export type ErpOrcamento = { 
/**
 * a oportunidade
 */
oportunidade_id: number, };

export type Escritorio = { 
/**
 * Razão social.
 */
razao_social: string, 
/**
 * Nome fantasia.
 */
nome_fantasia: string | null, 
/**
 * CNPJ.
 */
cnpj: string | null, 
/**
 * Registro no CREA do responsável técnico.
 */
crea: string | null, 
/**
 * Engenheiro responsável (assina propostas e relatórios)
 */
responsavel: string | null, 
/**
 * Telefone.
 */
telefone: string | null, 
/**
 * E-mail.
 */
email: string | null, 
/**
 * Endereço (rua, número, complemento).
 */
endereco: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * UF (sigla do estado).
 */
uf: string | null, 
/**
 * Dados para pagamento (banco, agência, conta, PIX), impressos na proposta.
 */
dados_bancarios: string | null, 
/**
 * Texto padrão das condições da proposta.
 */
texto_padrao_proposta: string | null, 
/**
 * Custo da hora do escritório (para a composição do preço das propostas).
 */
custo_hora: string | null, };

export type EscritorioSalvar = { 
/**
 * todos os dados do escritório
 */
dados: Escritorio, };

export type EscritorioVer = Record<symbol, never>;

export type EstadoBanco = { 
/**
 * "ok", "religando", "falhou" (vazio = vigia ainda não olhou)
 */
situacao: string, 
/**
 * Mensagem para a faixa de aviso.
 */
mensagem: string | null, 
/**
 * Quedas do banco desde que o servidor ligou.
 */
quedas: number, 
/**
 * Quando o banco caiu pela última vez.
 */
ultima_queda: string | null, 
/**
 * Quando o banco voltou pela última vez.
 */
religado_em: string | null, };

export type EstadoCorreio = { 
/**
 * "desligado", "aguardando", "fora_do_horario", "pausado", "enviando", "lendo"
 */
situacao: string, 
/**
 * Último e-mail enviado.
 */
ultimo_envio: string | null, 
/**
 * Última leitura da caixa de entrada.
 */
ultima_leitura: string | null, 
/**
 * O último erro do correio.
 */
ultimo_erro: string | null, 
/**
 * Envios pausados até (depois de erro de login no Gmail)
 */
pausado_ate: string | null, 
/**
 * Respostas achadas na última leitura.
 */
respostas_na_ultima_leitura: number, };

export type EstadoFila = { 
/**
 * "parada", "aguardando", "trabalhando", "pausada", "sem_ia", "sem_banco"
 */
situacao: string, 
/**
 * Mensagem para a tela.
 */
mensagem: string | null, 
/**
 * Lead (id).
 */
lead_id: number | null, 
/**
 * Nome do lead (para mostrar).
 */
lead_nome: string | null, 
/**
 * Código da campanha do lead atual.
 */
campanha: string | null, 
/**
 * "pesquisando na internet", "analisando com a IA", "escrevendo mensagens"
 */
passo: string | null, 
/**
 * Leads processados nesta sessão.
 */
processados: number, 
/**
 * O último erro.
 */
ultimo_erro: string | null, 
/**
 * Média de segundos por lead nesta sessão.
 */
segundos_por_lead: number | null, 
/**
 * A pesquisa está usando o navegador (sites que só abrem com JavaScript)
 */
navegador: boolean, 
/**
 * O buscador em uso ("Google", "DuckDuckGo (o Google pediu verificação)"…); vazio = ainda
 * não pesquisou nesta sessão.
 */
buscador: string | null, 
/**
 * Quando um buscador pediu verificação ("não sou um robô") pela última vez nesta sessão.
 */
verificacao_em: string | null, };

export type EstadoFuncao = "ligado" | "atencao" | "desligado";

export type EstadoPorta = { 
/**
 * Endereço em que está ouvindo ("0.0.0.0:8794"); vazio = fechada.
 */
ouvindo: string | null, 
/**
 * Erro ao abrir (porta em uso…).
 */
erro: string | null, };

export type EstadoSupervisor = { 
/**
 * Última volta do supervisor.
 */
ultima_volta: string | null, 
/**
 * Último backup automático.
 */
ultimo_backup: string | null, 
/**
 * Arquivo do último backup.
 */
ultimo_backup_arquivo: string | null, 
/**
 * Erro do último backup.
 */
ultimo_backup_erro: string | null, 
/**
 * Última varredura da agenda.
 */
ultima_varredura: string | null, 
/**
 * Tarefas criadas na última varredura.
 */
ultima_varredura_criadas: number, 
/**
 * Erro da última varredura.
 */
ultima_varredura_erro: string | null, 
/**
 * Quando a fila das campanhas foi religada (depois de travar)
 */
fila_reiniciada_em: string | null, 
/**
 * Quando a atualização foi conferida.
 */
atualizacao_verificada_em: string | null, 
/**
 * A versão nova disponível, se houver.
 */
atualizacao_disponivel: Manifesto | null, 
/**
 * Erro da conferência da atualização.
 */
atualizacao_erro: string | null, 
/**
 * Instalador baixado e pronto para instalar.
 */
atualizacao_pronta: string | null, };

export type EstadoTarefa = "pendente" | "concluida" | "descartada";

export type Estagio = "prospeccao" | "qualificacao" | "visita_tecnica" | "proposta" | "negociacao" | "ganha" | "perdida";

export type EtapaLead = "novo" | "pesquisando" | "pesquisado" | "mensagens" | "aprovado" | "contatado" | "convertido" | "descartado";

export type EventoLead = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Tipo (pesquisa, mensagem, contato, nota, erro…)
 */
tipo: string, 
/**
 * Canal, quando é contato.
 */
canal: string | null, 
/**
 * O que aconteceu.
 */
descricao: string, 
/**
 * Quando foi criado.
 */
criado_em: string, };

export type Evidencia = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Hipótese (id).
 */
hipotese_id: number, 
/**
 * Tipo da evidência.
 */
tipo: TipoEvidencia, 
/**
 * O que foi visto.
 */
descricao: string, 
/**
 * Endereço para abrir na tela.
 */
link: string | null, 
/**
 * Pontos (quanto pesa; negativo = contra)
 */
pontos: number, 
/**
 * De onde veio: `engenheiro`, `piloto` ou `sistema`
 */
origem: string, 
/**
 * Quando foi criado.
 */
criado_em: string, };

export type EvidenciaAdicionar = { 
/**
 * hipótese que recebe a evidência
 */
hipotese_id: number, 
/**
 * tipo, texto e fonte da evidência
 */
dados: DadosEvidencia, };

export type EvidenciaRaioX = { 
/**
 * Número da evidência no Raio-X (E1, E2…); a IA cita por ele.
 */
numero: number, 
/**
 * Fonte: receita, site, busca, maps, cnes, autocompletar…
 */
fonte: string, 
/**
 * O fato, em uma frase curta.
 */
fato: string, 
/**
 * Tema do vocabulário que o fato indica, se indica.
 */
tema: string | null, 
/**
 * Endereço para conferir.
 */
url: string | null, 
/**
 * Data do fato, quando a fonte informa.
 */
data: string | null, 
/**
 * forte (registro oficial, categoria declarada), media (texto do site) ou fraca (busca).
 */
forca: string, 
/**
 * É um risco (dívida ativa, recuperação judicial), não uma necessidade: vai para "atenção"
 * e nunca indica serviço.
 */
risco: boolean, };

export type EvidenciaRemover = { 
/**
 * id do registro
 */
id: number, };

export type ExecucaoPrumo = { 
/**
 * o resultado em poucas palavras, para a conversa continuar
 */
texto: string, 
/**
 * tela que a conversa abre, quando a ação é abrir uma tela
 */
tela: string | null, 
/**
 * o que o comando devolveu (qualquer comando do Eng)
 */
valor: JsonValue | null, };

export type ExigenciaArquivar = { 
/**
 * id do registro
 */
id: number, };

export type ExigenciaCnae = { 
/**
 * Identificador.
 */
id: number, 
/**
 * Começo do CNAE (2 a 7 dígitos).
 */
cnae_prefixo: string, 
/**
 * Tema do vocabulário do Raio-X que a exigência indica.
 */
tema: string, 
/**
 * O que a empresa é obrigada a ter ou fazer.
 */
exigencia: string, 
/**
 * Norma ou lei.
 */
norma: string | null, 
/**
 * Arquivada em (nada é apagado).
 */
arquivado_em: string | null, 
/**
 * O serviço do catálogo do Eng ERP que atende, pelo código lá (2.44, F5-R03). Vazio: vale o
 * tema, como antes (e sempre, sem o ERP).
 */
servico_codigo_erp: string | null, };

export type ExigenciaListar = { 
/**
 * `true` inclui as arquivadas
 */
incluir_arquivadas?: boolean | null, };

export type ExigenciaSalvar = { 
/**
 * regra a editar; vazio cria uma nova
 */
id?: number | null, 
/**
 * começo do CNAE, necessidade, exigência e norma
 */
dados: DadosExigencia, };

export type Faixa = { 
/**
 * O nome ("Pequena", "Até R$ 100 mil").
 */
nome: string, 
/**
 * Até quanto (vazio = sem limite: a última faixa).
 */
ate?: number | null, };

export type Feito = { 
/**
 * sempre `true` (erro vem como erro)
 */
ok: boolean, };

export type Feriado = { 
/**
 * Dia do feriado.
 */
data: string, 
/**
 * Nome do feriado.
 */
nome: string, };

export type FeriadoListar = { 
/**
 * ano; vazio é o ano corrente
 */
ano?: number | null, };

export type FeriadoRemover = { 
/**
 * data do feriado
 */
data: string, };

export type FeriadoSalvar = { 
/**
 * data do feriado
 */
data: string, 
/**
 * nome do feriado
 */
nome: string, };

export type Feriados = { 
/**
 * Feriados nacionais (fixos e móveis)
 */
nacionais: Array<Feriado>, 
/**
 * Feriados locais cadastrados pelo engenheiro.
 */
locais: Array<Feriado>, };

export type FichaEmpresa = { 
/**
 * A empresa.
 */
empresa: Empresa, 
/**
 * Os contatos.
 */
contatos: Array<Contato>, 
/**
 * As oportunidades.
 */
oportunidades: Array<Oportunidade>, 
/**
 * As propostas.
 */
propostas: Array<Proposta>, 
/**
 * A linha do tempo (atividades)
 */
timeline: Array<Atividade>, };

export type FichaQualificacao = { 
/**
 * A ficha (o roteiro vem do catálogo quando ainda não foi marcado).
 */
ficha: Qualificacao, 
/**
 * Nota da qualificação (motivo, prazo, decisor e verba valem 25 cada).
 */
nota: number, 
/**
 * O que falta saber.
 */
falta: Array<string>, 
/**
 * Respostas sugeridas para cada tipo de objeção.
 */
respostas: Array<RespostaObjecao>, };

export type FilaLigar = Record<symbol, never>;

export type FilaPausar = { 
/**
 * `true` pausa; `false` retoma.
 */
pausada: boolean, };

export type FilaStatus = Record<symbol, never>;

export type FiltroAtividade = { 
/**
 * Empresa (id).
 */
empresa_id?: number | null, 
/**
 * Oportunidade (id).
 */
oportunidade_id?: number | null, 
/**
 * Projeto (id).
 */
projeto_id?: number | null, 
/**
 * Só agendadas não concluídas até esta data (inclusive).
 */
pendentes_ate?: string | null, 
/**
 * Máximo de linhas.
 */
limite?: number | null, };

export type FiltroCampanha = { 
/**
 * Inclui as arquivadas.
 */
incluir_arquivadas?: boolean | null, 
/**
 * Só as campanhas nesta situação.
 */
status?: StatusCampanha | null, };

export type FiltroCarteira = { 
/**
 * "a_entregar", "vencendo", "vencidos", "renovacao", "pos_entrega", "nao_renova", "renovados"
 * ou vazio (todos os ativos).
 */
visao?: string | null, 
/**
 * Janela de "vencendo" em dias (padrão 90).
 */
dias?: number | null, 
/**
 * Empresa (id).
 */
empresa_id?: number | null, 
/**
 * Serviço do catálogo (id).
 */
servico_id?: number | null, 
/**
 * Busca no nome da empresa ou na descrição.
 */
texto?: string | null, 
/**
 * Só estes itens (a seleção).
 */
ids?: Array<number> | null, 
/**
 * Mostra os arquivados.
 */
incluir_arquivados?: boolean | null, };

export type FiltroEditais = { 
/**
 * novo, interesse, descartado (vazio: novos e com interesse).
 */
situacao?: string | null, 
/**
 * Objeto, órgão ou município.
 */
texto?: string | null, 
/**
 * Também os que já encerraram.
 */
encerrados?: boolean | null, };

export type FiltroEmpresa = { 
/**
 * Busca por nome, CNPJ ou cidade.
 */
texto?: string | null, 
/**
 * "cliente" ou "fornecedor" (vazio = todas).
 */
papel?: string | null, 
/**
 * Cidade.
 */
cidade?: string | null, 
/**
 * Só deste segmento.
 */
segmento?: string | null, 
/**
 * Mostra as arquivadas em vez das ativas.
 */
arquivadas?: boolean | null, 
/**
 * Linhas por página.
 */
limite?: number | null, 
/**
 * Página (começa em 1)
 */
pagina?: number | null, };

export type FiltroEntrada = { 
/**
 * Situação (vazio = todas menos as descartadas).
 */
situacao?: SituacaoEntrada | null, 
/**
 * Canal.
 */
canal?: CanalEntrada | null, 
/**
 * Nome, empresa, telefone, e-mail ou mensagem.
 */
texto?: string | null, 
/**
 * Chegaram nos últimos tantos dias (padrão 90).
 */
dias?: number | null, 
/**
 * Só estes (a seleção).
 */
ids?: Array<number> | null, };

export type FiltroEnvio = { 
/**
 * Só os e-mails nesta situação.
 */
estado?: string | null, 
/**
 * Lead (id).
 */
lead_id?: number | null, 
/**
 * Máximo de linhas.
 */
limite?: number | null, };

export type FiltroLead = { 
/**
 * Campanha (id).
 */
campanha_id?: number | null, 
/**
 * Só os leads nesta etapa.
 */
etapa?: EtapaLead | null, 
/**
 * Nota mínima.
 */
nota_min?: number | null, 
/**
 * Busca na razão social, nome fantasia, CNPJ ou cidade.
 */
texto?: string | null, 
/**
 * "prioridade" (padrão), "nota", "recentes", "nome"
 */
ordem?: string | null, 
/**
 * Só os que deram erro na fila.
 */
com_erro?: boolean | null, 
/**
 * Situação da validação; "pendente" = ainda não validado.
 */
validacao?: string | null, 
/**
 * Só estes leads (a seleção feita na tela).
 */
ids?: Array<number> | null, 
/**
 * UFs (vazio = todas).
 */
ufs?: Array<string> | null, 
/**
 * Parte do nome da cidade.
 */
cidade?: string | null, 
/**
 * Portes da Receita ("01" ME, "03" EPP, "05" demais).
 */
portes?: Array<string> | null, 
/**
 * Nota máxima.
 */
nota_max?: number | null, 
/**
 * Contato que o lead tem: "whatsapp", "email", "telefone" ou "nenhum".
 */
contato?: string | null, 
/**
 * Tem site (`true`) ou não tem (`false`).
 */
com_site?: boolean | null, 
/**
 * Respondeu algum contato.
 */
respondeu?: boolean | null, 
/**
 * Resultado do último contato ("sem_resposta", "retornar"…).
 */
ultimo_resultado?: string | null, 
/**
 * Necessidade apontada no Raio-X (tema).
 */
tema?: string | null, 
/**
 * Serviço do catálogo indicado no Raio-X.
 */
servico_id?: number | null, 
/**
 * Raio-X: "com", "sem" ou "falhou" (alguma fonte não respondeu).
 */
raio_x?: string | null, 
/**
 * Tipo de erro da fila (o grupo de [`super::GrupoDeErro`]).
 */
erro_tipo?: string | null, 
/**
 * Pesquisados há mais de tantos dias.
 */
pesquisa_dias?: number | null, 
/**
 * Começo do CNAE principal (2 a 7 dígitos).
 */
cnae?: string | null, 
/**
 * Só os marcados como urgentes (vão na frente da fila).
 */
urgente?: boolean | null, 
/**
 * Linhas por página.
 */
limite?: number | null, 
/**
 * Página (começa em 1)
 */
pagina?: number | null, };

export type FiltroObrasCno = { 
/**
 * nova, interesse ou descartada (vazio = todas).
 */
marcacao?: string | null, 
/**
 * Um texto no nome, no responsável, no endereço, na cidade ou no número.
 */
texto?: string | null, 
/**
 * [F25-R01] Mais que tantos m² (vazio = sem limite; com limite, a obra sem área sai).
 */
acima_de?: number | null, 
/**
 * [F25-R01] Até tantos m².
 */
ate?: number | null, 
/**
 * [F25-R01] "juridica" (com CNPJ no CNO) ou "fisica" (sem); vazio = as duas.
 */
pessoa?: string | null, 
/**
 * [F25-R01] "novas", "maior_area", "menor_area", "inicio" (padrão), "responsavel", "juridica_primeiro" ou
 * "fisica_primeiro".
 */
ordem?: string | null, 
/**
 * [F30-R02] A página da lista (a primeira é 1; vazio = 1).
 */
pagina?: number | null, };

export type FiltroOportunidade = { 
/**
 * Empresa (id).
 */
empresa_id?: number | null, 
/**
 * Só as indicadas por este parceiro.
 */
parceiro_id?: number | null, 
/**
 * Só as oportunidades neste estágio.
 */
estagio?: Estagio | null, 
/**
 * Só as em aberto (nem ganhas nem perdidas)
 */
abertas?: boolean | null, 
/**
 * Busca no título, código ou cliente.
 */
texto?: string | null, 
/**
 * Máximo de linhas.
 */
limite?: number | null, };

export type FiltroProposta = { 
/**
 * Empresa (id).
 */
empresa_id?: number | null, 
/**
 * Oportunidade (id).
 */
oportunidade_id?: number | null, 
/**
 * Só as propostas nesta situação.
 */
status?: StatusProposta | null, 
/**
 * Busca no título, código ou cliente.
 */
texto?: string | null, 
/**
 * Máximo de linhas.
 */
limite?: number | null, };

export type FiltroTarefa = { 
/**
 * Só as tarefas neste estado.
 */
estado?: EstadoTarefa | null, 
/**
 * Só as tarefas deste tipo.
 */
tipo?: string | null, 
/**
 * A partir desta data.
 */
de?: string | null, 
/**
 * Até esta data.
 */
ate?: string | null, 
/**
 * Empresa (id).
 */
empresa_id?: number | null, 
/**
 * Oportunidade (id).
 */
oportunidade_id?: number | null, 
/**
 * Lead (id).
 */
lead_id?: number | null, 
/**
 * Máximo de linhas.
 */
limite?: number | null, };

export type Filtros = { 
/**
 * UFs (a base da Receita precisa delas importadas)
 */
ufs: Array<string>, 
/**
 * Setores cadastrados (Campanhas → Setores). É o jeito de definir o público.
 */
setores: Array<number>, 
/**
 * Códigos de município da Receita (vazio = todos das UFs).
 */
municipios: Array<number>, 
/**
 * CNAEs (subclasses de 7 dígitos).
 */
cnaes: Array<number>, 
/**
 * Também procura nos CNAEs secundários.
 */
incluir_secundarios: boolean, 
/**
 * Palavras no nome (razão social ou fantasia), ex.: "construtora".
 */
palavras: string | null, 
/**
 * "01" ME, "03" EPP, "05" demais (vazio = todos).
 */
portes: Array<string>, 
/**
 * Idade mínima da empresa (anos desde a abertura)
 */
idade_min_anos: number | null, 
/**
 * Idade máxima da empresa.
 */
idade_max_anos: number | null, 
/**
 * Capital social mínimo.
 */
capital_min: string | null, 
/**
 * "telefone", "celular", "email" ou "qualquer" (vazio = não exige).
 */
contato: string | null, 
/**
 * Só a matriz (sem filiais)
 */
so_matriz: boolean, 
/**
 * Tira empresários individuais/MEI.
 */
excluir_individual: boolean, 
/**
 * Tira quem já está cadastrado como empresa no Eng.
 */
excluir_clientes: boolean, 
/**
 * Tira quem já está em outra campanha.
 */
excluir_outras_campanhas: boolean, 
/**
 * [F10-R05] Só as empresas que estão em uma destas bases públicas (vazio = não filtra): "sif", "rntrc",
 * "cadastur", "cnes_equip" (com equipamento de engenharia) e "cno" (com obra ativa). [F27-R06] Também
 * "pgfn", "semad", "ibama_ctf" e "inep_escolas" ([`BASES_DO_FILTRO`]).
 */
bases: Array<string>, 
/**
 * [F27-R06] Tira as empresas que estão em qualquer uma destas bases (ex.: "pgfn", quem tem dívida ativa).
 */
fora_das_bases: Array<string>, 
/**
 * [F10-R05] Mantém as empresas punidas (CEIS e CNEP em vigor); por padrão elas saem do público.
 */
manter_punidas: boolean, 
/**
 * [F23-R07] Só os condomínios edilícios (natureza jurídica 308-5 na Receita). Sozinho já define o público:
 * dispensa o setor (o condomínio tem CNAE variado, e a natureza jurídica é que diz o que ele é).
 */
so_condominios: boolean, 
/**
 * [F25-R02] Capital social máximo.
 */
capital_max: string | null, 
/**
 * [F25-R02] Mínimo de estabelecimentos da empresa na base (a matriz e as filiais das UFs importadas).
 */
estabelecimentos_min: number | null, 
/**
 * [F25-R02] Máximo de estabelecimentos.
 */
estabelecimentos_max: number | null, 
/**
 * [F25-R02] Naturezas jurídicas ([`NATUREZAS`]: "limitada", "sa", "individual"…); vazio = todas.
 */
naturezas: Array<string>, 
/**
 * [F25-R02] Bairros, separados por vírgula (qualquer um serve; sem acento e sem maiúsculas).
 */
bairros: string | null, 
/**
 * [F25-R02] O começo do CEP (de 1 a 8 algarismos).
 */
cep_prefixo: string | null, };

export type FonteContato = { 
/**
 * receita, site, busca, rede_social, maps, diretorio, dominio, pesquisa, engenheiro
 */
tipo: string, 
/**
 * Endereço da fonte.
 */
url: string | null, 
/**
 * Título para a tela.
 */
titulo: string, };

export type FonteLead = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Posição na lista.
 */
ordem: number, 
/**
 * Site, busca ou rede social.
 */
tipo: string, 
/**
 * Endereço.
 */
url: string, 
/**
 * Título da página.
 */
titulo: string | null, 
/**
 * Texto lido.
 */
texto: string | null, 
/**
 * Quando foi lida.
 */
coletado_em: string, };

export type FonteRadar = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Nome da fonte.
 */
nome: string, 
/**
 * `rss` (feed) ou `busca` (palavras no Google Notícias)
 */
tipo: string, 
/**
 * Endereço (rua, número, complemento).
 */
endereco: string, 
/**
 * Ligada.
 */
ativo: boolean, };

export type FonteTexto = { 
/**
 * Site, busca ou rede social.
 */
tipo: string, 
/**
 * Endereço.
 */
url: string, 
/**
 * Título.
 */
titulo: string, 
/**
 * Texto.
 */
texto: string, };

export type FuncaoLigada = { 
/**
 * identificador
 */
id: string, 
/**
 * área (Base, Prospecção, Contato, Licitações)
 */
area: string, 
/**
 * nome para a tela
 */
nome: string, 
/**
 * situação
 */
estado: EstadoFuncao, 
/**
 * a situação em uma frase
 */
texto: string, 
/**
 * o que fica faltando sem ela (vazio quando ligada)
 */
sem_isso: string | null, 
/**
 * seção das Configurações onde se liga (âncora); vazio = sem ajuste
 */
secao: string | null, };

export type Funil = Record<symbol, never>;

export type Gpu = { 
/**
 * Nome da placa.
 */
nome: string, 
/**
 * "nvidia", "amd", "intel" ou "outro".
 */
fabricante: string, 
/**
 * Memória de vídeo (MB)
 */
vram_mb: number, };

export type GrupoDeErro = { 
/**
 * O motivo (o começo da mensagem de erro, sem números): é o filtro `erro_tipo`.
 */
grupo: string, 
/**
 * Uma mensagem inteira de exemplo.
 */
exemplo: string, 
/**
 * Leads com este erro.
 */
n: number, 
/**
 * Destes, os que a fila deixou de tentar (três tentativas).
 */
parados: number, };

export type Hardware = { 
/**
 * Memória RAM total (GB)
 */
ram_gb: number, 
/**
 * Memória RAM livre (GB)
 */
ram_livre_gb: number, 
/**
 * Núcleos físicos do processador.
 */
nucleos: number, 
/**
 * O processador tem AVX2 (variantes rápidas do llama.cpp)
 */
avx2: boolean, 
/**
 * Placas de vídeo.
 */
gpus: Array<Gpu>, 
/**
 * Sistema operacional.
 */
sistema: string, };

export type Hipotese = { 
/**
 * Os motivos de compra.
 */
motivos: Array<Motivo>, 
/**
 * As evidências.
 */
evidencias: Array<Evidencia>, 
/**
 * Os números.
 */
calculo: Calculo, 
/**
 * Os pilotos.
 */
pilotos: Array<Piloto>, 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Código legível (o que aparece nas telas e documentos).
 */
codigo: string, 
/**
 * Nome da hipótese.
 */
nome: string, 
/**
 * Serviço do catálogo (id).
 */
servico_id: number, 
/**
 * Nome do serviço (para mostrar).
 */
servico_nome: string, 
/**
 * Preço base do serviço.
 */
preco_base: string, 
/**
 * Segmento (id).
 */
segmento_id: number, 
/**
 * Nome do segmento.
 */
segmento_nome: string, 
/**
 * Ticket esperado (vazio = o preço base)
 */
ticket: string | null, 
/**
 * Situação da hipótese.
 */
situacao: SituacaoHipotese, 
/**
 * Empresas do segmento na base (última contagem)
 */
tamanho: number | null, 
/**
 * Quando foi contada.
 */
tamanho_em: string | null, 
/**
 * Taxa de resposta real (dos pilotos)
 */
taxa_real: string | null, 
/**
 * Anotações livres.
 */
notas: string | null, 
/**
 * Última decisão sobre a hipótese.
 */
decisao: string | null, 
/**
 * De onde veio: `engenheiro` ou `ia`
 */
origem: string, 
/**
 * Quando foi criado.
 */
criado_em: string, 
/**
 * Quando foi arquivado (`None` = ativo).
 */
arquivado_em: string | null, };

export type HipoteseAceitar = { 
/**
 * id do registro
 */
id: number, };

export type HipoteseArquivar = { 
/**
 * id do registro
 */
id: number, };

export type HipoteseMedir = { 
/**
 * id do registro
 */
id: number, };

export type HipoteseSalvar = { 
/**
 * hipótese a editar; vazio cria uma nova
 */
id?: number | null, 
/**
 * público, oferta, dor, canal e critério de sucesso
 */
dados: DadosHipotese, };

export type HipoteseSituacao = { 
/**
 * id do registro
 */
id: number, 
/**
 * nova situação
 */
situacao: SituacaoHipotese, 
/**
 * o que foi decidido e por quê (fica no histórico)
 */
decisao?: string | null, };

export type HipoteseVer = { 
/**
 * id do registro
 */
id: number, };

export type HistoricoUso = { 
/**
 * As respostas, da mais nova para a mais velha.
 */
respostas: Array<RespostaUso>, 
/**
 * Média das 4 primeiras respostas (ponto de partida).
 */
inicio_media: string | null, 
/**
 * Média das 4 últimas respostas.
 */
atual_media: string | null, 
/**
 * Já respondeu esta semana?
 */
respondeu_esta_semana: boolean, };

export type HorasEtapa = { 
/**
 * Nome da etapa.
 */
etapa: string, 
/**
 * Horas da etapa.
 */
horas: string | number, };

export type Html = { 
/**
 * a página completa
 */
html: string, };

export type IaCancelar = Record<symbol, never>;

export type IaDesligar = Record<symbol, never>;

export type IaHfAdicionar = { 
/**
 * repositório ("dono/nome")
 */
repo: string, 
/**
 * arquivo GGUF no repositório
 */
arquivo: string, };

export type IaHfArquivos = { 
/**
 * repositório ("dono/nome")
 */
repo: string, };

export type IaHfBuscar = { 
/**
 * o que procurar (ex.: "qwen3 8b")
 */
texto: string, };

export type IaInstalar = { 
/**
 * modelo a instalar; vazio = o recomendado
 */
modelo?: string | null, 
/**
 * motor (cpu, vulkan, cuda); vazio = o recomendado
 */
backend?: string | null, };

export type IaStatus = Record<symbol, never>;

export type IaTestar = Record<symbol, never>;

export type IaUsarDeOutro = { 
/**
 * id do modelo (um dos `de_outros` da situação da IA)
 */
modelo: string, };

export type ImportarEmpresas = { 
/**
 * conteúdo do arquivo CSV
 */
csv: string, };

export type InfoMaps = { 
/**
 * Identificador do lugar no Google Maps.
 */
place_id: string, 
/**
 * Nome no Google Maps.
 */
nome: string | null, 
/**
 * Endereço (rua, número, complemento).
 */
endereco: string | null, 
/**
 * Telefone.
 */
telefone: string | null, 
/**
 * Site.
 */
site: string | null, 
/**
 * OPERATIONAL, CLOSED_TEMPORARILY, CLOSED_PERMANENTLY
 */
situacao: string | null, 
/**
 * Quando o Maps foi consultado.
 */
consultado_em: string, 
/**
 * Nenhum resultado parecido com a empresa.
 */
nao_achou: boolean, };

export type Instalacao = { 
/**
 * Motor e modelo prontos para ligar.
 */
instalado: boolean, 
/**
 * Modelo instalado.
 */
modelo: Modelo | null, 
/**
 * Motor instalado.
 */
backend: string | null, 
/**
 * Usa um servidor externo (Ollama, LM Studio…)
 */
externo: boolean, 
/**
 * Caminho do arquivo do modelo.
 */
caminho_modelo: string | null, 
/**
 * O produto de onde vem o modelo, quando ele foi baixado por outro ("Eng", "Eng ERP").
 */
modelo_de: string | null, 
/**
 * Caminho do `llama-server`
 */
executavel: string | null, 
/**
 * O que falta, quando não está pronto.
 */
problema: string | null, };

export type InstalacaoIniciada = { 
/**
 * o instalador foi aberto
 */
ok: boolean, 
/**
 * a tela deve fechar o Eng
 */
fechar: boolean, };

export type IntegracaoNovaChave = Record<symbol, never>;

export type IntegracaoOrcar = { 
/**
 * a oportunidade
 */
oportunidade_id: number, };

export type IntegracaoRefazer = { 
/**
 * id do aviso (na lista da tela)
 */
id: number, };

export type IntegracaoSalvar = { 
/**
 * porta aberta
 */
ativo: boolean, 
/**
 * porta TCP (1024 a 65535)
 */
porta: number, 
/**
 * aceita o ERP de outro computador da rede
 */
na_rede: boolean, };

export type IntegracaoTela = { 
/**
 * A configuração (com a chave, para copiar no ERP).
 */
config: ConfigIntegracao, 
/**
 * A porta como está agora.
 */
porta: EstadoPorta, 
/**
 * Endereços para configurar no ERP.
 */
enderecos: Array<string>, 
/**
 * Avisos pendentes, último contato, avisos recebidos (vazio sem banco).
 */
situacao: SituacaoIntegracao | null, };

export type IntegracaoVer = Record<symbol, never>;

export type ItemCarteira = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Empresa (id).
 */
empresa_id: number, 
/**
 * Nome da empresa.
 */
empresa_nome: string, 
/**
 * A venda (oportunidade ganha).
 */
oportunidade_id: number, 
/**
 * Código da venda.
 */
oportunidade_codigo: string, 
/**
 * Proposta aceita (id).
 */
proposta_id: number | null, 
/**
 * Serviço do catálogo (id).
 */
servico_id: number | null, 
/**
 * Nome do serviço.
 */
servico_nome: string | null, 
/**
 * O que foi vendido.
 */
descricao: string, 
/**
 * Valor vendido.
 */
valor: string, 
/**
 * Serviço recorrente (PMOC, manutenção…).
 */
recorrente: boolean, 
/**
 * Quanto o contrato recorrente rende por mês.
 */
valor_mensal: string | null, 
/**
 * Meses de validade (laudo anual = 12).
 */
validade_meses: number | null, 
/**
 * Quando foi entregue.
 */
entregue_em: string | null, 
/**
 * Quando vence (renovação).
 */
vence_em: string | null, 
/**
 * Situação.
 */
situacao: SituacaoItem, 
/**
 * Oportunidade de renovação (id).
 */
renovacao_id: number | null, 
/**
 * Código da oportunidade de renovação.
 */
renovacao_codigo: string | null, 
/**
 * Estágio da oportunidade de renovação.
 */
renovacao_estagio: string | null, 
/**
 * Por que não renova.
 */
motivo: string | null, 
/**
 * Nota do cliente (0 a 10).
 */
avaliacao: number | null, 
/**
 * O que o cliente disse.
 */
avaliacao_obs: string | null, 
/**
 * Quando avaliou.
 */
avaliada_em: string | null, 
/**
 * O cliente autorizou usar o que disse como depoimento (ADR 0036).
 */
depoimento_autorizado: boolean, 
/**
 * Quando o pedido de indicação foi feito.
 */
indicacao_pedida_em: string | null, 
/**
 * Quando entrou na carteira.
 */
criado_em: string, 
/**
 * Arquivado em (nada é apagado).
 */
arquivado_em: string | null, };

export type ItemMercado = { 
/**
 * Os motivos (descrições)
 */
motivos: Array<string>, 
/**
 * Quantas evidências.
 */
evidencias: number, 
/**
 * Os números.
 */
calculo: Calculo, 
/**
 * Pilotos ativos.
 */
pilotos_ativos: number, 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Código legível (o que aparece nas telas e documentos).
 */
codigo: string, 
/**
 * Nome da hipótese.
 */
nome: string, 
/**
 * Serviço do catálogo (id).
 */
servico_id: number, 
/**
 * Nome do serviço (para mostrar).
 */
servico_nome: string, 
/**
 * Preço base do serviço.
 */
preco_base: string, 
/**
 * Segmento (id).
 */
segmento_id: number, 
/**
 * Nome do segmento.
 */
segmento_nome: string, 
/**
 * Ticket esperado (vazio = o preço base)
 */
ticket: string | null, 
/**
 * Situação da hipótese.
 */
situacao: SituacaoHipotese, 
/**
 * Empresas do segmento na base (última contagem)
 */
tamanho: number | null, 
/**
 * Quando foi contada.
 */
tamanho_em: string | null, 
/**
 * Taxa de resposta real (dos pilotos)
 */
taxa_real: string | null, 
/**
 * Anotações livres.
 */
notas: string | null, 
/**
 * Última decisão sobre a hipótese.
 */
decisao: string | null, 
/**
 * De onde veio: `engenheiro` ou `ia`
 */
origem: string, 
/**
 * Quando foi criado.
 */
criado_em: string, 
/**
 * Quando foi arquivado (`None` = ativo).
 */
arquivado_em: string | null, };

export type ItemProposta = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Proposta (id).
 */
proposta_id: number, 
/**
 * Serviço do catálogo (id).
 */
servico_id: number | null, 
/**
 * Nome do serviço (para mostrar).
 */
servico_nome: string | null, 
/**
 * Descrição do item.
 */
descricao: string, 
/**
 * Quantidade.
 */
qtd: string, 
/**
 * Valor unitário.
 */
valor_unitario: string, 
/**
 * Quantidade × valor unitário.
 */
subtotal: string, 
/**
 * Posição na lista.
 */
ordem: number, 
/**
 * A opção do item (vazio: comum a todas).
 */
opcao: number | null, };

export type ItemRelatorio = { 
/**
 * O que foi conferido ("Base da Receita — MG").
 */
nome: string, 
/**
 * ok, atencao, falha ou info.
 */
estado: string, 
/**
 * O número ou a situação em poucas palavras ("4.512.330 estabelecimentos").
 */
valor: string, 
/**
 * O porquê do estado, o erro ou o que fazer (pode ser vazio).
 */
detalhe: string, };

export type ItemSupervisor = { 
/**
 * identificador da peça
 */
id: string, 
/**
 * nome para a tela
 */
nome: string, 
/**
 * está funcionando
 */
ok: boolean, 
/**
 * situação em uma frase
 */
texto: string, };

export type JanelaPrevisao = { 
/**
 * Tamanho da janela em dias.
 */
dias: number, 
/**
 * Oportunidades abertas × chance do estágio, pela data provável de fechamento (venda nova).
 */
funil: string, 
/**
 * Renovações esperadas da carteira: o que vence na janela (ADR 0036), separado da venda nova.
 */
renovacoes: string, };

export type JsonValue = number | string | boolean | Array<JsonValue> | { [key in string]: JsonValue } | null;

export type Lead = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Campanha (id).
 */
campanha_id: number, 
/**
 * CNPJ.
 */
cnpj: string, 
/**
 * Razão social.
 */
razao_social: string, 
/**
 * Nome fantasia.
 */
nome_fantasia: string | null, 
/**
 * CNAE principal.
 */
cnae: number | null, 
/**
 * Descrição do CNAE principal.
 */
cnae_descricao: string | null, 
/**
 * Endereço (rua, número, complemento).
 */
endereco: string | null, 
/**
 * Bairro.
 */
bairro: string | null, 
/**
 * CEP.
 */
cep: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * UF (sigla do estado).
 */
uf: string | null, 
/**
 * Porte da empresa na Receita.
 */
porte: string | null, 
/**
 * Capital social.
 */
capital_social: string | null, 
/**
 * Data de abertura na Receita.
 */
data_abertura: string | null, 
/**
 * É a matriz.
 */
matriz: boolean, 
/**
 * Telefone 1 da Receita.
 */
telefone1: string | null, 
/**
 * Telefone 2 da Receita.
 */
telefone2: string | null, 
/**
 * E-mail.
 */
email: string | null, 
/**
 * Sócios na Receita.
 */
socios: Array<SocioLead> | null, 
/**
 * Prioridade (maior = mais urgente).
 */
prioridade: number, 
/**
 * Etapa na campanha.
 */
etapa: EtapaLead, 
/**
 * Nota final (0–100)
 */
nota: number | null, 
/**
 * Aderência dada pela IA (0–100)
 */
aderencia_ia: number | null, 
/**
 * O que a empresa faz, pela pesquisa.
 */
resumo: string | null, 
/**
 * Pontos que a pesquisa achou (ganchos para a abordagem)
 */
pontos: Array<string> | null, 
/**
 * Por que a nota.
 */
justificativa: string | null, 
/**
 * Serviços do catálogo que combinam com a empresa.
 */
servicos_sugeridos: Array<string> | null, 
/**
 * Quem decide a compra.
 */
decisor: string | null, 
/**
 * Site.
 */
site: string | null, 
/**
 * Contatos achados na pesquisa.
 */
contatos: Contatos | null, 
/**
 * O último erro da fila.
 */
erro: string | null, 
/**
 * Tentativas da fila.
 */
tentativas: number, 
/**
 * Vai na frente da fila.
 */
urgente: boolean, 
/**
 * Escreve as mensagens mesmo abaixo da nota mínima.
 */
forcar_mensagens: boolean, 
/**
 * Quando a pesquisa terminou.
 */
pesquisado_em: string | null, 
/**
 * Quando as mensagens ficaram prontas.
 */
mensagens_em: string | null, 
/**
 * Quando foi contatado pela primeira vez.
 */
contatado_em: string | null, 
/**
 * Por que foi descartado.
 */
motivo_descarte: string | null, 
/**
 * Empresa (id).
 */
empresa_id: number | null, 
/**
 * Oportunidade (id).
 */
oportunidade_id: number | null, 
/**
 * Anotações livres.
 */
notas: string | null, 
/**
 * Respondeu a algum contato.
 */
respondeu: boolean, 
/**
 * Resultado do último contato.
 */
ultimo_resultado: string | null, 
/**
 * Resultado da validação dos contatos (confirmado, divergente, sem_confirmacao, problema, fechada).
 */
validacao: string | null, 
/**
 * Os contatos escolhidos pela validação (telefone, WhatsApp, e-mail)
 */
contatos_validos: ContatosValidos | null, 
/**
 * Quando os contatos foram validados.
 */
validado_em: string | null, 
/**
 * Quando foi criado.
 */
criado_em: string, 
/**
 * Quando foi alterado pela última vez.
 */
atualizado_em: string, };

export type LeadAprovar = { 
/**
 * id do registro
 */
id: number, };

export type LeadContatoAdicionar = { 
/**
 * id do registro
 */
id: number, 
/**
 * `telefone`, `celular`, `email` ou `site`
 */
tipo: string, 
/**
 * o contato
 */
valor: string, };

export type LeadContatoMarcar = { 
/**
 * id do registro
 */
id: number, 
/**
 * `true` certo, `false` errado, vazio devolve à validação automática
 */
certo?: boolean | null, };

export type LeadConverter = { 
/**
 * id do registro
 */
id: number, 
/**
 * serviço e valor da oportunidade; vazio usa o da campanha
 */
dados?: DadosConversao | null, };

export type LeadDescartar = { 
/**
 * id do registro
 */
id: number, 
/**
 * por que descartou
 */
motivo?: string | null, 
/**
 * `true` põe a empresa na lista de não contatar
 */
nao_contatar?: boolean | null, };

export type LeadDetalhar = { 
/**
 * id do registro
 */
id: number, };

export type LeadEditarPesquisa = { 
/**
 * id do lead
 */
id: number, 
/**
 * site, contatos e resumo corrigidos
 */
dados: DadosPesquisaLead, };

export type LeadGerarMensagens = { 
/**
 * id do lead
 */
id: number, };

export type LeadLista = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Campanha (id).
 */
campanha_id: number, 
/**
 * CNPJ.
 */
cnpj: string, 
/**
 * Razão social.
 */
razao_social: string, 
/**
 * Nome fantasia.
 */
nome_fantasia: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * UF (sigla do estado).
 */
uf: string | null, 
/**
 * Descrição do CNAE principal.
 */
cnae_descricao: string | null, 
/**
 * Porte da empresa na Receita.
 */
porte: string | null, 
/**
 * Prioridade (maior = mais urgente).
 */
prioridade: number, 
/**
 * Etapa na campanha.
 */
etapa: EtapaLead, 
/**
 * Nota final.
 */
nota: number | null, 
/**
 * Telefone 1 da Receita.
 */
telefone1: string | null, 
/**
 * E-mail.
 */
email: string | null, 
/**
 * Site.
 */
site: string | null, 
/**
 * O último erro da fila.
 */
erro: string | null, 
/**
 * Tentativas da fila.
 */
tentativas: number, 
/**
 * Resultado da validação dos contatos.
 */
validacao: string | null, 
/**
 * Mensagens escritas.
 */
mensagens: number, 
/**
 * Vai na frente da fila.
 */
urgente: boolean, 
/**
 * Quando foi alterado pela última vez.
 */
atualizado_em: string, };

export type LeadMensagemSalvar = { 
/**
 * id do registro
 */
id: number, 
/**
 * canal, assunto e texto
 */
dados: DadosMensagem, };

export type LeadRegistrarContato = { 
/**
 * id do registro
 */
id: number, 
/**
 * canal, data e o que aconteceu
 */
dados: DadosContatoLead, };

export type LeadReprocessar = { 
/**
 * id do lead
 */
id: number, };

export type LeadRoteiro = { 
/**
 * id do lead
 */
id: number, };

export type LeadValidacao = { 
/**
 * id do registro
 */
id: number, };

export type LeadValidar = { 
/**
 * id do lead
 */
id: number, 
/**
 * consultar o Maps (padrão `true`, se configurado)
 */
maps?: boolean | null, 
/**
 * consultar o Maps mesmo com consulta recente
 */
de_novo?: boolean | null, };

export type LeadVer = { 
/**
 * validação dos contatos (Receita × site × busca × Maps)
 */
validacao: Validacao, 
/**
 * O lead.
 */
lead: Lead, 
/**
 * O nome para mostrar (fantasia ou razão social)
 */
nome: string, 
/**
 * Razão social.
 */
razao_social: string, 
/**
 * O sócio que provavelmente decide (pela Receita)
 */
decisor_receita: DecisorReceita | null, 
/**
 * Porte por extenso.
 */
porte_texto: string, 
/**
 * A campanha do lead.
 */
campanha: CampanhaDoLead, 
/**
 * Fontes lidas na pesquisa.
 */
fontes: Array<FonteLead>, 
/**
 * Mensagens por canal.
 */
mensagens: Array<Mensagem>, 
/**
 * Linha do tempo.
 */
eventos: Array<EventoLead>, 
/**
 * Links prontos (WhatsApp, e-mail) com a mensagem.
 */
links: LinksLead, 
/**
 * Lead anterior na lista da campanha.
 */
anterior: number | null, 
/**
 * Próximo lead na lista da campanha.
 */
proximo: number | null, };

export type LeadsNovos = { 
/**
 * leads acrescentados
 */
novos: number, };

export type LinkConsulta = { 
/**
 * O que é.
 */
rotulo: string, 
/**
 * Onde abrir.
 */
url: string, 
/**
 * Para que serve (o que olhar lá).
 */
motivo: string, };

export type LinksLead = { 
/**
 * wa.me com a mensagem de WhatsApp
 */
whatsapp: string | null, 
/**
 * mailto com o assunto e o texto do e-mail
 */
email: string | null, 
/**
 * telefones conhecidos (sem repetidos nem os descartados)
 */
telefones: Array<string>, 
/**
 * busca do endereço no Google Maps
 */
mapa: string | null, };

export type ListaDaBase = { 
/**
 * Quantas empresas os filtros acham.
 */
total: number, 
/**
 * A página (a primeira é 1).
 */
pagina: number, 
/**
 * Empresas por página.
 */
por_pagina: number, 
/**
 * As empresas da página.
 */
empresas: Array<EmpresaDaBase>, };

export type ListaExportada = { 
/**
 * caminho completo do arquivo
 */
arquivo: string, 
/**
 * leads na lista
 */
linhas: number, };

export type LocalizadosCrm = { 
/**
 * Endereços procurados nesta rodada.
 */
procurados: number, 
/**
 * Deles, achados (os outros ficam no centro da cidade).
 */
achados: number, 
/**
 * Quantos ainda faltam procurar.
 */
faltam: number, };

export type LugarMaps = { 
/**
 * nome do lugar
 */
nome: string | null, 
/**
 * endereço formatado
 */
endereco: string | null, 
/**
 * telefone, no formato nacional
 */
telefone: string | null, };

export type Manifesto = { 
/**
 * Número da versão.
 */
versao: string, 
/**
 * Data da versão.
 */
data: string | null, 
/**
 * Anotações livres.
 */
notas: string | null, 
/**
 * Endereço do instalador (Eng-x.y.z-setup.exe).
 */
url: string, 
/**
 * SHA-256 do instalador (hexadecimal).
 */
sha256: string, 
/**
 * Tamanho do instalador em bytes.
 */
tamanho: number | null, };

export type ManualVendas = { 
/**
 * O texto (markdown: seções com "## ").
 */
texto: string, 
/**
 * É o padrão do Eng (não foi editado).
 */
padrao: boolean, };

export type ManualVendasSalvar = { 
/**
 * o texto (seções com "## "); vazio = padrão
 */
texto?: string | null, };

export type ManualVendasVer = Record<symbol, never>;

export type Mapa = { 
/**
 * Os pontos.
 */
marcadores: Array<MarcadorMapa>, 
/**
 * Sem cidade/UF nem CEP: não dá para pôr no mapa.
 */
sem_endereco: Array<string>, 
/**
 * Endereços ainda não procurados (aparecem no centro da cidade até lá).
 */
a_procurar: number, };

export type MapaClientes = { 
/**
 * Todas as empresas (não só os clientes).
 */
todas?: boolean | null, 
/**
 * Mostrar também os contatos desta campanha.
 */
campanha_id?: number | null, };

export type MapaLocalizar = { 
/**
 * Todas as empresas (não só os clientes).
 */
todas?: boolean | null, 
/**
 * Com os contatos desta campanha.
 */
campanha_id?: number | null, 
/**
 * Quantos nesta rodada (padrão 5; a tela chama de novo até acabar).
 */
limite?: number | null, };

export type MarcadorMapa = { 
/**
 * O id do registro (cliente, fornecedor, contato da campanha).
 */
id: number, 
/**
 * O nome.
 */
nome: string, 
/**
 * Cidade/UF e o que mais ajudar ("Juiz de Fora/MG · 3 projetos").
 */
detalhe: string, 
/**
 * O grupo, para a cor e o filtro (`cliente`, `fornecedor`, `campanha`…).
 */
grupo: string, 
/**
 * A tela que abre ao clicar ("/clientes/12").
 */
rota: string, 
/**
 * Latitude.
 */
lat: number, 
/**
 * Longitude.
 */
lon: number, 
/**
 * Achado pelo endereço ou só o centro da cidade.
 */
precisao: Precisao, };

export type Mensagem = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Lead (id).
 */
lead_id: number, 
/**
 * Canal.
 */
canal: Canal, 
/**
 * Assunto (e-mail)
 */
assunto: string | null, 
/**
 * Texto da mensagem.
 */
conteudo: string, 
/**
 * Rascunho, aprovada ou enviada.
 */
status: string, 
/**
 * O engenheiro mudou o texto.
 */
editada: boolean, 
/**
 * A IA escreveu (corrigir ensina as próximas, ADR 0038).
 */
pela_ia: boolean, 
/**
 * Quando foi escrita.
 */
gerada_em: string, 
/**
 * Quando foi enviada.
 */
enviada_em: string | null, };

export type MensagemModeloRestaurar = { 
/**
 * tipo de tarefa
 */
tipo: string, };

export type MensagemModeloSalvar = { 
/**
 * tipo de tarefa
 */
tipo: string, 
/**
 * assunto do e-mail
 */
assunto?: string | null, 
/**
 * texto, com os campos `{…}`
 */
texto: string, };

export type MensagemModelos = Record<symbol, never>;

export type MensagemPrumo = { 
/**
 * `usuario`, `prumo` ou `resultado` (o que uma ferramenta devolveu, já resumido).
 */
papel: string, 
/**
 * O texto da mensagem.
 */
texto: string, };

export type Mercado = { 
/**
 * `true` inclui as hipóteses abandonadas
 */
incluir_abandonadas?: boolean | null, };

export type MercadoSugerir = { 
/**
 * serviços do catálogo a considerar; vazio = todos
 */
servicos?: Array<number> | null, };

export type MercadoSugerirCancelar = Record<symbol, never>;

export type MercadoSugerirStatus = Record<symbol, never>;

export type MetaDefinir = { 
/**
 * mês no formato AAAA-MM
 */
mes: string, 
/**
 * valor da meta (R$)
 */
valor: string | number, };

export type MetaMes = { 
/**
 * O mês (AAAA-MM)
 */
mes: string, 
/**
 * Meta do mês.
 */
meta: string | null, 
/**
 * Vendas fechadas (oportunidades ganhas) no mês.
 */
vendido: string, 
/**
 * Do vendido, o que veio da carteira (renovação, cliente antigo, recorrente).
 */
vendido_carteira: string, 
/**
 * Quanto falta para a meta.
 */
falta: string, 
/**
 * Percentual da meta já vendido.
 */
pct: number, 
/**
 * Dias úteis até o fim do mês.
 */
dias_uteis_restantes: number, 
/**
 * Meta reversa: quanto precisa acontecer para fechar o que falta.
 */
negocios_necessarios: number, 
/**
 * Propostas a enviar para bater a meta.
 */
propostas_necessarias: number, 
/**
 * Conversas a ter.
 */
conversas_necessarias: number, 
/**
 * Abordagens a fazer.
 */
abordagens_necessarias: number, 
/**
 * Como a conta foi feita, passo a passo.
 */
explicacao: Array<string>, };

export type MetaVer = { 
/**
 * mês no formato AAAA-MM; vazio é o corrente
 */
mes?: string | null, };

export type Modelo = { 
/**
 * Identificador no banco ("hf:dono/repositorio/arquivo.gguf" para os do Hugging Face).
 */
id: string, 
/**
 * Nome para a tela.
 */
nome: string, 
/**
 * Família (Llama, Qwen, Gemma…), para agrupar na tela.
 */
familia: string, 
/**
 * Repositório no Hugging Face.
 */
repo: string, 
/**
 * Arquivo GGUF no repositório.
 */
arquivo: string, 
/**
 * Tamanho aproximado do download.
 */
tamanho_bytes: number, 
/**
 * Memória livre necessária para rodar (GB).
 */
memoria_gb: number, 
/**
 * Para que computador ele serve.
 */
descricao: string, 
/**
 * "lista" (conferido pelo Eng) ou "hugging_face" (você adicionou).
 */
origem: string, };

export type ModeloDeOutro = { 
/**
 * O modelo (os do Hugging Face vêm com o id que este produto passa a usar).
 */
modelo: Modelo, 
/**
 * Nome do produto que baixou ("Eng", "Eng ERP").
 */
produto: string, 
/**
 * Caminho do arquivo.
 */
caminho: string, };

export type ModeloHf = { 
/**
 * Repositório ("dono/nome").
 */
repo: string, 
/**
 * Caminho do arquivo GGUF no repositório.
 */
arquivo: string, 
/**
 * Tamanho do arquivo (conferido no Hugging Face ao adicionar).
 */
tamanho_bytes: number, };

export type ModeloMensagem = { 
/**
 * Assunto (e-mail)
 */
assunto: string | null, 
/**
 * Texto, com campos como `{primeiro_nome}` e `{empresa}`
 */
texto: string, };

export type ModeloProposta = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Nome do modelo.
 */
nome: string, 
/**
 * Serviço do catálogo (id).
 */
servico_id: number | null, 
/**
 * Nome do serviço (para mostrar).
 */
servico_nome: string | null, 
/**
 * Seções do documento.
 */
secoes: Array<Secao>, 
/**
 * Parcelas combinadas.
 */
parcelas: Array<ParcelaProposta>, 
/**
 * Condições de pagamento.
 */
condicoes_pagamento: string | null, 
/**
 * Prazo de execução.
 */
prazo_execucao: string | null, 
/**
 * Observações livres.
 */
observacoes: string | null, 
/**
 * É o modelo padrão (quando o serviço não tem modelo próprio)
 */
padrao: boolean, };

export type ModeloTarefa = { 
/**
 * Tipo da tarefa.
 */
tipo: string, 
/**
 * Nome do tipo para a tela.
 */
rotulo: string, 
/**
 * Assunto.
 */
assunto: string, 
/**
 * Texto, com campos como `{primeiro_nome}`
 */
texto: string, 
/**
 * O engenheiro mudou o modelo padrão.
 */
personalizado: boolean, };

export type ModelosMensagem = { 
/**
 * um por tipo de tarefa (o do escritório, se houver; senão o padrão)
 */
modelos: Array<ModeloTarefa>, 
/**
 * campos aceitos nos textos
 */
campos: Array<CampoDeTexto>, };

export type Motivo = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Tipo do motivo (norma, fiscalização, dor, oportunidade…)
 */
tipo: TipoMotivo, 
/**
 * O motivo.
 */
descricao: string, 
/**
 * Referência (norma, artigo, notícia)
 */
referencia: string | null, 
/**
 * Força do motivo (1 fraco a 5 obrigatório)
 */
forca: number, 
/**
 * De onde veio: `engenheiro` ou `ia`
 */
origem: string, 
/**
 * Quando foi arquivado (`None` = ativo).
 */
arquivado_em: string | null, 
/**
 * Serviços do catálogo que atendem o motivo (ids)
 */
servicos: Array<number>, };

export type MotivoArquivar = { 
/**
 * id do registro
 */
id: number, };

export type MotivoCompra = "obrigacao_legal" | "fiscalizacao" | "acidente" | "cliente_exige" | "seguro" | "licitacao" | "melhoria" | "outro";

export type MotivoListar = { 
/**
 * `true` inclui os arquivados
 */
incluir_arquivados?: boolean | null, };

export type MotivoPerda = "preco" | "prazo" | "concorrente" | "desistencia" | "sem_retorno" | "outro";

export type MotivoSalvar = { 
/**
 * motivo a editar; vazio cria um novo
 */
id?: number | null, 
/**
 * nome do motivo
 */
dados: DadosMotivo, };

export type Municipio = { 
/**
 * Código do município no IBGE (7 dígitos)
 */
codigo_ibge: number, 
/**
 * Nome do município.
 */
nome: string, 
/**
 * UF (sigla do estado).
 */
uf: string, 
/**
 * Código do município na base da Receita Federal (diferente do IBGE)
 */
codigo_receita: number | null, 
/**
 * DDD dos telefones do município.
 */
ddd: number | null, };

export type MunicipioBuscar = { 
/**
 * parte do nome
 */
texto?: string | null, 
/**
 * só desta UF
 */
uf?: string | null, };

export type MunicipioReceita = { 
/**
 * código do município na Receita
 */
codigo: number, 
/**
 * nome
 */
nome: string, 
/**
 * UF
 */
uf: string, 
/**
 * estabelecimentos ativos
 */
estabelecimentos: number, };

export type Necessidade = { 
/**
 * Código do tema.
 */
tema: string, 
/**
 * Nome do tema.
 */
rotulo: string, 
/**
 * Norma ou lei ligada.
 */
norma: string, 
/**
 * Números das evidências que a sustentam.
 */
evidencias: Array<number>, 
/**
 * Por que (a IA explica; nas regras, as evidências bastam).
 */
motivo: string | null, };

export type NomeCnae = { 
/**
 * código do CNAE
 */
codigo: number, 
/**
 * descrição (ou o código formatado, se a tabela não tiver)
 */
nome: string, };

export type NomeMunicipio = { 
/**
 * código do município na Receita (não é o do IBGE)
 */
codigo: number, 
/**
 * nome (ou o código, se a tabela não tiver)
 */
nome: string, 
/**
 * UF, pela primeira empresa achada no município
 */
uf: string | null, };

export type NomesReceita = { 
/**
 * os CNAEs pedidos (até 200)
 */
cnaes: Array<NomeCnae>, 
/**
 * os municípios pedidos (até 500)
 */
municipios: Array<NomeMunicipio>, };

export type NoticiaRadar = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Endereço da notícia.
 */
url: string, 
/**
 * Título.
 */
titulo: string, 
/**
 * Resumo.
 */
resumo: string | null, 
/**
 * Veículo.
 */
veiculo: string | null, 
/**
 * Busca ou feed que trouxe a notícia.
 */
origem: string | null, 
/**
 * Data de publicação.
 */
publicada_em: string | null, 
/**
 * Quando foi coletada.
 */
coletada_em: string, 
/**
 * Quando foi analisada.
 */
analisada_em: string | null, 
/**
 * Temas encontrados.
 */
temas: Array<string>, 
/**
 * Pontuação (0–100)
 */
pontos: number, };

export type NovaAtividade = { 
/**
 * Empresa (id).
 */
empresa_id?: number | null, 
/**
 * Oportunidade (id).
 */
oportunidade_id?: number | null, 
/**
 * Projeto (id).
 */
projeto_id?: number | null, 
/**
 * Ligação, e-mail, WhatsApp, visita, reunião ou nota (padrão: nota)
 */
tipo?: TipoAtividade | null, 
/**
 * O que aconteceu.
 */
descricao?: string | null, 
/**
 * Padrão: agora.
 */
data?: string | null, 
/**
 * `false` = atividade agendada (follow-up). Padrão: `true`.
 */
concluida?: boolean | null, 
/**
 * Data do próximo follow-up da oportunidade (opcional).
 */
proxima_atividade_em?: string | null, };

export type NovoEnvio = { 
/**
 * Tipo do envio (padrão: manual)
 */
tipo?: TipoEnvio | null, 
/**
 * Lead (id).
 */
lead_id?: number | null, 
/**
 * Empresa (id).
 */
empresa_id?: number | null, 
/**
 * Tarefa da agenda (id).
 */
tarefa_id?: number | null, 
/**
 * Destinatário.
 */
para?: string | null, 
/**
 * Nome do destinatário.
 */
nome_para?: string | null, 
/**
 * Assunto.
 */
assunto?: string | null, 
/**
 * Texto.
 */
corpo?: string | null, 
/**
 * Message-ID do e-mail que este responde.
 */
em_resposta_a?: string | null, };

export type Numeros = { 
/**
 * Todos os leads.
 */
total: number, 
/**
 * Novos (na fila)
 */
novo: number, 
/**
 * Sendo pesquisados agora.
 */
pesquisando: number, 
/**
 * Pesquisados.
 */
pesquisado: number, 
/**
 * Com mensagens prontas.
 */
mensagens: number, 
/**
 * Aprovados para contato.
 */
aprovado: number, 
/**
 * Contatados.
 */
contatado: number, 
/**
 * Convertidos em empresa.
 */
convertido: number, 
/**
 * Descartados.
 */
descartado: number, 
/**
 * Com erro na fila.
 */
com_erro: number, 
/**
 * Pesquisados com nota abaixo da mínima.
 */
abaixo_nota: number, 
/**
 * Nota média dos pesquisados.
 */
nota_media: number | null, 
/**
 * Validação dos contatos.
 */
validados: number, 
/**
 * Contatos confirmados.
 */
val_confirmado: number, 
/**
 * Contatos divergentes (achados fora da Receita)
 */
val_divergente: number, 
/**
 * Sem confirmação.
 */
val_sem_confirmacao: number, 
/**
 * Com problema (inválido, empresa fechada)
 */
val_problema: number, };

export type NumerosCanal = { 
/**
 * Canal.
 */
canal: string, 
/**
 * Contatos que chegaram.
 */
entradas: number, 
/**
 * Respondidos.
 */
respondidas: number, 
/**
 * Respondidos em até 2 horas.
 */
rapidas: number, 
/**
 * Minutos médios até a resposta.
 */
minutos_medio: number | null, 
/**
 * Viraram oportunidade.
 */
oportunidades: number, 
/**
 * Vendas fechadas.
 */
ganhas: number, 
/**
 * Valor vendido.
 */
valor_ganho: string, 
/**
 * Custo dos anúncios do canal no período.
 */
custo: string, };

export type NumerosCanalVenda = { 
/**
 * Código do canal.
 */
canal: string, 
/**
 * Nome para a tela.
 */
rotulo: string, 
/**
 * Contatos: leads contatados (ativa), contatos que chegaram (inbound) ou oportunidades (os
 * outros canais).
 */
contatos: number, 
/**
 * Oportunidades criadas.
 */
oportunidades: number, 
/**
 * Oportunidades com proposta enviada.
 */
propostas: number, 
/**
 * Vendas (ganhas).
 */
ganhas: number, 
/**
 * Perdidas.
 */
perdidas: number, 
/**
 * Valor vendido.
 */
valor: string, 
/**
 * Ticket médio.
 */
ticket_medio: string | null, 
/**
 * Ganhas ÷ (ganhas + perdidas), em %.
 */
conversao_pct: number | null, 
/**
 * Média de dias da oportunidade criada ao ganho.
 */
dias_para_fechar: number | null, 
/**
 * Custo do canal no período (anúncios; só no inbound).
 */
custo: string | null, 
/**
 * Custo ÷ vendas.
 */
custo_por_venda: string | null, 
/**
 * Parte do valor vendido no período, em %.
 */
participacao_pct: number, 
/**
 * Quanto da meta do mês que falta sai deste canal, pela participação (revisão da semana).
 */
meta_mes: string | null, };

export type Objecao = { 
/**
 * Tipo.
 */
tipo: TipoObjecao, 
/**
 * O que o cliente disse.
 */
texto: string | null, 
/**
 * Quando.
 */
em: string, };

export type ObjecaoLigacao = { 
/**
 * O que a pessoa diz.
 */
rotulo: string, 
/**
 * Como responder.
 */
resposta: string, };

export type ObraCnoAtualizar = Record<symbol, never>;

export type ObraCnoConfigSalvar = { 
/**
 * A configuração.
 */
config: ConfigObrasCno, };

export type ObraCnoDescartar = { 
/**
 * Os números do CNO.
 */
cnos: Array<string>, 
/**
 * O motivo.
 */
motivo?: string | null, };

export type ObraCnoEmpresa = { 
/**
 * O número do CNO.
 */
cno: string, };

export type ObraCnoEstado = Record<symbol, never>;

export type ObraCnoInteresse = { 
/**
 * O número do CNO.
 */
cno: string, 
/**
 * O serviço e o valor.
 */
dados?: DadosInteresseObra | null, };

export type ObraCnoPainel = { 
/**
 * A aba (nova, interesse, descartada) e o texto.
 */
filtro?: FiltroObrasCno | null, };

export type ObraCnoParar = Record<symbol, never>;

export type ObraCnoRaioX = { 
/**
 * O número do CNO.
 */
cno: string, };

export type ObraCnoReabrir = { 
/**
 * O número do CNO.
 */
cno: string, };

export type ObraNaLista = { 
/**
 * O número do CNO (12 algarismos).
 */
cno: string, 
/**
 * O nome da obra.
 */
nome?: string | null, 
/**
 * ativa, suspensa, paralisada, encerrada, nula ou outra.
 */
situacao: string, 
/**
 * Desde quando está nesta situação.
 */
situacao_data?: string | null, 
/**
 * O início da obra.
 */
inicio?: string | null, 
/**
 * O CNPJ do responsável (vazio quando é pessoa física).
 */
cnpj_responsavel?: string | null, 
/**
 * A qualificação do responsável (código da Receita).
 */
qualificacao?: string | null, 
/**
 * O nome empresarial do responsável.
 */
nome_empresarial?: string | null, 
/**
 * O município.
 */
municipio?: string | null, 
/**
 * A UF.
 */
uf?: string | null, 
/**
 * O CEP.
 */
cep?: string | null, 
/**
 * O endereço numa linha.
 */
endereco?: string | null, 
/**
 * A área total.
 */
area?: number | null, 
/**
 * A unidade da área.
 */
unidade?: string | null, 
/**
 * Os CNAEs da obra.
 */
cnaes: string[], 
/**
 * nova, interesse ou descartada.
 */
marcacao: string, 
/**
 * A oportunidade criada pelo interesse.
 */
oportunidade_id?: number | null, 
/**
 * O motivo do descarte.
 */
motivo?: string | null, 
/**
 * Quando o Eng CRM viu a obra pela primeira vez.
 */
encontrada_em: string, 
/**
 * Sumiu do arquivo da Receita na última atualização.
 */
fora_do_arquivo: boolean, 
/**
 * O telefone do responsável na base da Receita (CNPJ).
 */
telefone1?: string | null, 
/**
 * O segundo telefone.
 */
telefone2?: string | null, 
/**
 * O e-mail do responsável na base da Receita.
 */
email?: string | null, 
/**
 * A empresa do responsável, se já está cadastrada no Eng CRM.
 */
empresa_id?: number | null, };

export type OfertaRelacionada = { 
/**
 * Empresa (id).
 */
empresa_id: number, 
/**
 * Nome da empresa.
 */
empresa_nome: string, 
/**
 * Serviço a oferecer (id).
 */
servico_id: number, 
/**
 * Nome do serviço a oferecer.
 */
servico_nome: string, 
/**
 * O que ela comprou que puxa este serviço.
 */
porque: string, 
/**
 * Preço de tabela do serviço.
 */
preco_base: string, };

export type OpcaoProposta = { 
/**
 * Nome (Básica, Completa…).
 */
nome: string, 
/**
 * O que a opção inclui ou a diferença para as outras.
 */
descricao: string | null, 
/**
 * A que você recomenda (o total da proposta é o dela).
 */
recomendada: boolean, };

export type Oportunidade = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Código legível (o que aparece nas telas e documentos).
 */
codigo: string, 
/**
 * Empresa (id).
 */
empresa_id: number, 
/**
 * Nome da empresa (para mostrar).
 */
empresa_nome: string | null, 
/**
 * Serviço do catálogo (id).
 */
servico_id: number | null, 
/**
 * Nome do serviço (para mostrar).
 */
servico_nome: string | null, 
/**
 * Título da oportunidade.
 */
titulo: string, 
/**
 * Como o cliente chegou (indicação, site, campanha, prospecção…)
 */
origem_comercial: OrigemComercial | null, 
/**
 * Detalhe da origem (quem indicou, qual campanha)
 */
origem_detalhe: string | null, 
/**
 * Campanha (id).
 */
campanha_id: number | null, 
/**
 * Hipótese (id).
 */
hipotese_id: number | null, 
/**
 * Parceiro que indicou (id).
 */
parceiro_id: number | null, 
/**
 * Nome do parceiro que indicou.
 */
parceiro_nome: string | null, 
/**
 * Valor estimado do negócio.
 */
valor_estimado: string, 
/**
 * Estágio no funil.
 */
estagio: Estagio, 
/**
 * Probabilidade de fechar (%)
 */
probabilidade: string, 
/**
 * Por que foi perdida.
 */
motivo_perda: string | null, 
/**
 * Data da próxima atividade combinada.
 */
proxima_atividade_em: string | null, 
/**
 * O próximo passo: a descrição da atividade aberta mais próxima (2.43, F4-R07: vai no cartão do
 * funil). Só leitura; vazio quando não há atividade aberta ou quando a consulta não traz a coluna.
 */
proximo_passo: string | null, 
/**
 * Quando foi ganha ou perdida.
 */
fechada_em: string | null, 
/**
 * Quando foi criado.
 */
criado_em: string, };

export type OportunidadeArquivar = { 
/**
 * id do registro
 */
id: number, };

export type OportunidadeCriar = { 
/**
 * empresa, serviço, título, valor estimado e origem
 */
dados: DadosOportunidade, };

export type OportunidadeEditar = { 
/**
 * id do registro
 */
id: number, 
/**
 * empresa, serviço, título, valor estimado e origem
 */
dados: DadosOportunidade, };

export type OportunidadeListar = { 
/**
 * filtros da lista
 */
filtro?: FiltroOportunidade | null, };

export type OportunidadeMover = { 
/**
 * id do registro
 */
id: number, 
/**
 * estágio de destino
 */
estagio: Estagio, };

export type OportunidadePerder = { 
/**
 * id do registro
 */
id: number, 
/**
 * motivo da perda
 */
motivo: MotivoPerda, };

export type OportunidadeReabrir = { 
/**
 * id do registro
 */
id: number, };

export type OportunidadeVer = { 
/**
 * id do registro
 */
id: number, };

export type OrcamentoDoErp = { 
/**
 * Número do orçamento no ERP.
 */
numero: string, 
/**
 * enviada, aceita ou recusada.
 */
status: string, 
/**
 * Valor.
 */
valor: string | null, 
/**
 * Quando o aviso chegou.
 */
recebido_em: string, };

export type OrigemComercial = "campanha" | "indicacao" | "parceiro" | "procura" | "cliente_antigo" | "renovacao" | "recorrente" | "licitacao" | "obra_cno" | "outro";

export type Pacote = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Serviço do catálogo (id).
 */
servico_id: number, 
/**
 * Nome do pacote.
 */
nome: string, 
/**
 * O que o pacote inclui.
 */
escopo: string | null, 
/**
 * Prazo de execução em dias.
 */
prazo_dias: number | null, 
/**
 * Preço fechado do pacote.
 */
preco: string, 
/**
 * Posição na lista.
 */
ordem: number, };

export type PaginaLeads = { 
/**
 * Os leads da página.
 */
itens: Array<LeadLista>, 
/**
 * Total com os filtros.
 */
total: number, };

export type PainelCarteira = { 
/**
 * Os números.
 */
resumo: ResumoCarteira, 
/**
 * Quantos itens em cada visão (`a_entregar`, `vencendo`…).
 */
visoes: Array<[string, number]>, 
/**
 * Serviços relacionados para oferecer.
 */
ofertas: Array<OfertaRelacionada>, 
/**
 * Depoimentos autorizados (para propostas e para o site).
 */
depoimentos: Array<Depoimento>, };

export type PainelEditais = { 
/**
 * O que buscar.
 */
config: ConfigEditais, 
/**
 * Quando buscou pela última vez.
 */
buscado_em: string | null, 
/**
 * Os editais.
 */
editais: Array<Edital>, };

export type PainelEntradas = { 
/**
 * Contatos novos sem resposta.
 */
sem_resposta: number, 
/**
 * Destes, os que esperam há mais de 2 horas.
 */
atrasados: number, 
/**
 * Os números de cada canal no período.
 */
canais: Array<NumerosCanal>, 
/**
 * Os custos de anúncio dos últimos 12 meses.
 */
custos: Array<CustoCanal>, };

export type PainelHoje = { 
/**
 * A data de hoje.
 */
hoje: string, 
/**
 * Atividades marcadas para hoje.
 */
atividades: Array<Atividade>, 
/**
 * Oportunidades com a próxima atividade vencida ou hoje.
 */
followups: Array<Oportunidade>, 
/**
 * Oportunidades em aberto sem próxima atividade.
 */
sem_followup: Array<Oportunidade>, 
/**
 * Respostas de clientes por e-mail esperando você conferir.
 */
emails_pendentes: Array<Resposta>, 
/**
 * Propostas que expiraram agora (passaram para expiradas)
 */
propostas_expiradas_agora: number, 
/**
 * Os totais.
 */
totais: Totais, 
/**
 * Tarefas do dia (agenda).
 */
agenda: AgendaHoje, 
/**
 * Obras novas do Cadastro Nacional de Obras desde a última vez que a lista foi aberta (fase 9, F9-R04).
 */
obras_cno_novas: number, };

export type PainelHojeConsultar = Record<symbol, never>;

export type PainelObrasCno = { 
/**
 * O que guardar.
 */
config: ConfigObrasCno, 
/**
 * O andamento da atualização (enquanto roda) ou o resultado da última.
 */
progresso: Progresso, 
/**
 * A última atualização que deu certo.
 */
atualizado_em?: string | null, 
/**
 * Quantas em cada aba.
 */
novas: number, 
/**
 * Com interesse.
 */
interesse: number, 
/**
 * Descartadas.
 */
descartadas: number, 
/**
 * [F30-R01] Todas as obras guardadas (a aba "Todas").
 */
todas: number, 
/**
 * [F30-R02] Quantas obras o filtro acha (todas as páginas).
 */
total: number, 
/**
 * [F30-R02] A página mostrada (a primeira é 1).
 */
pagina: number, 
/**
 * [F30-R02] Obras por página.
 */
por_pagina: number, 
/**
 * As obras da página.
 */
obras: Array<ObraNaLista>, };

export type PainelSetores = { 
/**
 * As cidades que têm dados (para escolher).
 */
cidades: Array<CidadeDoPainel>, 
/**
 * A cidade mostrada (código do IBGE de 6 algarismos; vazio quando nenhuma base foi importada).
 */
municipio: number | null, 
/**
 * Os setores da cidade, os com mais vínculos primeiro.
 */
setores: Array<SetorDaCidade>, 
/**
 * A versão importada dos empregos ("RAIS 2025, Caged 10/2025 a 09/2026"); vazio = não importada.
 */
referencia_emprego: string | null, 
/**
 * A versão importada das CAT; vazio = não importada.
 */
referencia_cat: string | null, };

export type ParDoCatalogo = { 
/**
 * O serviço do CRM (fica arquivado ao juntar).
 */
crm: ServicoNaConferencia, 
/**
 * A cópia do serviço do ERP (fica no lugar).
 */
erp: ServicoNaConferencia, };

export type Parceiro = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Nome (pessoa ou empresa).
 */
nome: string, 
/**
 * Tipo.
 */
tipo: TipoParceiro, 
/**
 * Empresa cadastrada (id), se for uma.
 */
empresa_id: number | null, 
/**
 * Pessoa de contato.
 */
contato: string | null, 
/**
 * Telefone ou WhatsApp.
 */
telefone: string | null, 
/**
 * E-mail.
 */
email: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * Comissão combinada (% do valor vendido).
 */
comissao_pct: string | null, 
/**
 * Observações.
 */
obs: string | null, 
/**
 * Oportunidades que ele indicou.
 */
indicacoes: number, 
/**
 * Destas, as abertas.
 */
abertas: number, 
/**
 * Destas, as vendas fechadas.
 */
ganhas: number, 
/**
 * Valor vendido pelas indicações.
 */
valor_ganho: string, 
/**
 * Última indicação.
 */
ultima_indicacao: string | null, 
/**
 * Arquivado em (nada é apagado).
 */
arquivado_em: string | null, };

export type ParceiroArquivar = { 
/**
 * id do parceiro
 */
id: number, };

export type ParceiroListar = { 
/**
 * `true` inclui os arquivados
 */
incluir_arquivados?: boolean | null, };

export type ParceiroSalvar = { 
/**
 * parceiro a editar; vazio cria um novo
 */
id?: number | null, 
/**
 * nome, tipo, contato, comissão
 */
dados: DadosParceiro, };

export type ParcelaProposta = { 
/**
 * O que a parcela paga.
 */
descricao: string, 
/**
 * Percentual do total (ou `valor`)
 */
percentual: string | number | null, 
/**
 * Valor fixo (ou `percentual`)
 */
valor: string | number | null, 
/**
 * Quando vence (texto livre)
 */
quando: string | null, };

export type ParteIa = { 
/**
 * O que a empresa faz, em poucas linhas.
 */
resumo: string, 
/**
 * Observações livres.
 */
observacoes: Array<string>, 
/**
 * Aderência ao escritório (0–100)
 */
aderencia: number | null, 
/**
 * Por que a aderência.
 */
justificativa: string | null, 
/**
 * Temas que a IA confirmou.
 */
temas: Array<string>, 
/**
 * Necessidades que a IA achou, cada uma com as evidências citadas (já conferidas).
 */
necessidades: Array<Necessidade>, 
/**
 * Serviços do catálogo ligados às necessidades da IA (id, motivo), pelo catálogo.
 */
servicos: Array<[number, string]>, 
/**
 * Perguntas para a conversa.
 */
perguntas: Array<string>, 
/**
 * Como abordar.
 */
abordagem: string | null, 
/**
 * Quem decide a compra.
 */
decisor: string | null, };

export type PassoCadencia = { 
/**
 * Dias depois do primeiro contato (1 a 90).
 */
dia: number, 
/**
 * E-mail, WhatsApp ou ligação.
 */
canal: Canal, };

export type PassoInicio = { 
/**
 * O que fazer.
 */
item: string, 
/**
 * Feito.
 */
feito: boolean, 
/**
 * Observação (nº da ART, data combinada…).
 */
obs: string | null, 
/**
 * Como pedir ao cliente (vazio: o passo é só seu, como a ART).
 */
para_cliente: string | null, };

export type PassoPrumo = { "tipo": "resposta", 
/**
 * O que o Prumo diz.
 */
texto: string, } | { "tipo": "acao", 
/**
 * O que o Prumo diz antes da ação.
 */
texto: string, 
/**
 * A ferramenta e os argumentos.
 */
acao: Acao, 
/**
 * Título do cartão de confirmação.
 */
titulo: string, 
/**
 * Os argumentos em linguagem de gente (rótulo, valor).
 */
resumo: Array<[string, string]>, 
/**
 * Se pede confirmação, e em que cor.
 */
perigo: Perigo, };

export type PassoRoteiro = { 
/**
 * O que levantar.
 */
item: string, 
/**
 * Feito na visita.
 */
feito: boolean, 
/**
 * O que achou (quantidades, medidas, observação).
 */
obs: string | null, };

export type Perfil = { 
/**
 * Nome para mostrar.
 */
nome: string, 
/**
 * Razão social.
 */
razao_social: string, 
/**
 * CNPJ.
 */
cnpj: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * UF (sigla do estado).
 */
uf: string | null, 
/**
 * Porte da empresa na Receita.
 */
porte: string | null, 
/**
 * Capital social.
 */
capital_social: string | null, 
/**
 * Data de abertura.
 */
abertura: string | null, 
/**
 * Idade em anos.
 */
idade_anos: number | null, 
/**
 * Atividade principal.
 */
atividade: string | null, 
/**
 * Atividades secundárias.
 */
atividades_secundarias: Array<string>, 
/**
 * Estabelecimentos ativos com a mesma raiz de CNPJ (matriz + filiais) na base local.
 */
estabelecimentos: number | null, 
/**
 * Sócios.
 */
socios: Array<string>, 
/**
 * Quem provavelmente decide a compra.
 */
decisor: string | null, };

export type Perigo = "consulta" | "grava" | "arquiva";

export type Persona = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Nome curto ("Gestor de manutenção da indústria").
 */
nome: string, 
/**
 * Cargo de quem decide ou influencia.
 */
cargo: string | null, 
/**
 * Que empresa é (ramo, porte, região).
 */
empresa: string | null, 
/**
 * Dores: o que a pressiona (uma por linha).
 */
dores: string | null, 
/**
 * O que ganha resolvendo (uma por linha).
 */
ganhos: string | null, 
/**
 * Objeções comuns, "objeção: resposta" (uma por linha).
 */
objecoes: string | null, 
/**
 * Como falar com ela (tom, palavras, o que evitar).
 */
como_falar: string | null, 
/**
 * Canal em que costuma responder.
 */
canal_preferido: CanalPersona | null, 
/**
 * Campanhas ativas com esta persona.
 */
campanhas: number, 
/**
 * Arquivada em (nada é apagado).
 */
arquivado_em: string | null, };

export type PersonaArquivar = { 
/**
 * id da persona
 */
id: number, };

export type PersonaListar = { 
/**
 * `true` inclui as arquivadas
 */
incluir_arquivadas?: boolean | null, };

export type PersonaSalvar = { 
/**
 * persona a editar; vazio cria uma nova
 */
id?: number | null, 
/**
 * nome, cargo, empresa, dores, ganhos, objeções, como falar
 */
dados: DadosPersona, };

export type Piloto = { 
/**
 * Campanha (id).
 */
campanha_id: number, 
/**
 * Código legível (o que aparece nas telas e documentos).
 */
codigo: string, 
/**
 * Nome da campanha.
 */
nome: string, 
/**
 * Situação da campanha.
 */
status: string, 
/**
 * Hipótese (id).
 */
hipotese_id: number | null, 
/**
 * Tamanho da amostra.
 */
amostra: number, 
/**
 * Meta de taxa de resposta (%)
 */
meta_resposta_pct: number, 
/**
 * Meta de propostas.
 */
meta_propostas: number, 
/**
 * Prazo.
 */
prazo: string | null, 
/**
 * O placar.
 */
placar: Placar, 
/**
 * "em_andamento", "escalar", "ajustar" ou "abandonar".
 */
sugestao: "em_andamento" | "escalar" | "ajustar" | "abandonar", 
/**
 * Por que a sugestão.
 */
motivo_sugestao: string, };

export type PilotoDecidir = { 
/**
 * id da campanha em piloto
 */
id: number, 
/**
 * o que fazer com a campanha
 */
decisao: DecisaoPiloto, 
/**
 * por que decidiu assim (fica no histórico da hipótese)
 */
notas?: string | null, };

export type PilotoVer = { 
/**
 * id do registro
 */
id: number, };

export type Placar = { 
/**
 * Leads do piloto.
 */
leads: number, 
/**
 * Abordados.
 */
abordadas: number, 
/**
 * Responderam.
 */
responderam: number, 
/**
 * Conversas.
 */
conversas: number, 
/**
 * Propostas.
 */
propostas: number, 
/**
 * Vendas fechadas.
 */
fechadas: number, 
/**
 * Recusas.
 */
recusas: number, 
/**
 * Valor vendido.
 */
valor_fechado: string, 
/**
 * Taxa de resposta (%)
 */
taxa_resposta_pct: number, };

export type Precificacao = { 
/**
 * Total de horas.
 */
horas: string, 
/**
 * Custo da hora do escritório.
 */
custo_hora: string, 
/**
 * Custo das horas (horas × custo da hora)
 */
custo_horas: string, 
/**
 * Total das despesas.
 */
despesas: string, 
/**
 * Custo total (horas mais despesas)
 */
custo_total: string, 
/**
 * Impostos (% sobre o preço)
 */
impostos_pct: string, 
/**
 * Margem de lucro (% sobre o preço)
 */
margem_pct: string, 
/**
 * Nulo quando impostos + margem ≥ 100%.
 */
preco_sugerido: string | null, 
/**
 * O preço que está na proposta.
 */
preco: string, 
/**
 * Impostos em reais.
 */
impostos: string, 
/**
 * Lucro em reais.
 */
lucro: string, 
/**
 * Lucro ÷ preço (nulo sem preço).
 */
margem_real_pct: string | null, 
/**
 * O preço não paga nem o custo e os impostos.
 */
prejuizo: boolean, };

export type Precisao = "endereco" | "cidade";

export type Preferencias = { 
/**
 * IA local
 */
ia: ConfigIa, 
/**
 * base da Receita
 */
receita: ConfigReceita, 
/**
 * campanhas e fila
 */
campanhas: ConfigCampanhas, 
/**
 * agenda e lembretes
 */
agenda: ConfigAgenda, 
/**
 * vendas (taxas, pilotos)
 */
vendas: ConfigVendas, 
/**
 * backup
 */
backup: ConfigBackup, 
/**
 * atualizações
 */
atualizacao: ConfigAtualizacao, 
/**
 * e-mail, sem a senha
 */
email: EmailPublico, 
/**
 * validação de contatos, sem a chave
 */
validacao: ValidacaoPublica, };

export type Presenca = { 
/**
 * Site.
 */
site: string | null, 
/**
 * Perfis em redes sociais.
 */
redes: Array<string>, 
/**
 * Endereço no Google Maps.
 */
maps: string | null, 
/**
 * Situação da validação dos contatos (confirmado, divergente, …).
 */
contatos: string | null, 
/**
 * Telefone.
 */
telefone: string | null, 
/**
 * WhatsApp.
 */
whatsapp: string | null, 
/**
 * E-mail.
 */
email: string | null, 
/**
 * Páginas lidas.
 */
paginas_lidas: number, };

export type Previa = { 
/**
 * Mês mais recente na Receita (vazio se a Receita não respondeu)
 */
mes: string | null, 
/**
 * Bytes que ainda faltam baixar (temporários, apagados ao final salvo configuração).
 */
download_bytes: number, 
/**
 * Quantos arquivos baixar.
 */
arquivos: number, 
/**
 * Quanto a base local deve crescer.
 */
banco_estimado_bytes: number, 
/**
 * Espaço que a base ocupa hoje no banco.
 */
banco_atual_bytes: number, 
/**
 * Limite de espaço configurado.
 */
limite_bytes: number, 
/**
 * Espaço livre no disco.
 */
disco_livre_bytes: number | null, 
/**
 * Cabe no limite e no disco.
 */
cabe: boolean, 
/**
 * Por que não cabe.
 */
motivo: string | null, 
/**
 * As UFs.
 */
ufs: Array<PreviaUf>, };

export type PreviaUf = { 
/**
 * UF (sigla do estado).
 */
uf: string, 
/**
 * Já está importada.
 */
importada: boolean, 
/**
 * Estabelecimentos ativos (real se já importada; senão estimativa).
 */
estabelecimentos: number, 
/**
 * O número é estimativa (ainda não importada)
 */
estimado: boolean, };

export type Previsao = Record<symbol, never>;

export type PrimeiraAberturaMarcar = { 
/**
 * `true` = feito ou pulado; `false` = abrir de novo.
 */
feita: boolean, };

export type PrimeiraAberturaVer = Record<symbol, never>;

export type Progresso = { 
/**
 * `true` enquanto o trabalho está rodando
 */
ativo: boolean, 
/**
 * o que está sendo feito ("Importando a base da Receita: MG")
 */
titulo: string, 
/**
 * etapa atual ("Baixando Estabelecimentos3.zip")
 */
etapa: string, 
/**
 * quanto da etapa já foi feito
 */
feito: number, 
/**
 * tamanho da etapa (0 = sem medida)
 */
total: number, 
/**
 * unidade de `feito` e `total` ("bytes", "linhas", "itens")
 */
unidade: string, 
/**
 * erro que interrompeu o último trabalho
 */
erro: string | null, 
/**
 * quando começou
 */
iniciado_em: string | null, 
/**
 * quando terminou
 */
concluido_em: string | null, 
/**
 * resumo final ("1.234.567 estabelecimentos importados")
 */
resultado: string | null, };

export type Proposta = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Código legível (o que aparece nas telas e documentos).
 */
codigo: string, 
/**
 * Número da revisão (0 = R00)
 */
revisao: number, 
/**
 * Oportunidade (id).
 */
oportunidade_id: number, 
/**
 * Código da oportunidade (para mostrar).
 */
oportunidade_codigo: string, 
/**
 * Título da proposta.
 */
titulo: string, 
/**
 * Empresa (id).
 */
empresa_id: number, 
/**
 * Nome da empresa (para mostrar).
 */
empresa_nome: string | null, 
/**
 * Rascunho, enviada, aceita, recusada ou substituída.
 */
status: string, 
/**
 * Validade da proposta.
 */
validade: string | null, 
/**
 * Condições de pagamento.
 */
condicoes_pagamento: string | null, 
/**
 * Prazo de execução.
 */
prazo_execucao: string | null, 
/**
 * Observações livres.
 */
observacoes: string | null, 
/**
 * Total (itens menos desconto)
 */
total: string, 
/**
 * Quando foi enviada ao cliente.
 */
enviada_em: string | null, 
/**
 * Quando o cliente respondeu.
 */
respondida_em: string | null, 
/**
 * Quando foi criado.
 */
criado_em: string, 
/**
 * Seções do documento.
 */
secoes: Array<Secao>, 
/**
 * Parcelas combinadas.
 */
parcelas: Array<ParcelaProposta>, 
/**
 * O documento mostra os itens com preço (ou só o total)
 */
mostrar_itens: boolean, 
/**
 * Desconto em reais.
 */
desconto: string, 
/**
 * Composição do preço (horas, despesas, impostos e margem)
 */
composicao: Composicao | null, 
/**
 * Por que foi revisada.
 */
motivo_revisao: string | null, 
/**
 * Nota da revisão para o cliente.
 */
nota_revisao: string | null, 
/**
 * Como o pedido chegou (e-mail, WhatsApp, visita…)
 */
demanda_canal: string | null, 
/**
 * Quando o pedido chegou.
 */
demanda_data: string | null, 
/**
 * O que o cliente pediu.
 */
demanda_resumo: string | null, 
/**
 * Como o cliente aceitou.
 */
aceite_canal: string | null, 
/**
 * Data do aceite.
 */
aceite_em: string | null, 
/**
 * Quem aceitou.
 */
aceite_por: string | null, 
/**
 * Referência do aceite (número do pedido, e-mail…)
 */
aceite_referencia: string | null, 
/**
 * Valor aceito.
 */
aceite_valor: string | null, 
/**
 * Observação sobre o aceite.
 */
aceite_obs: string | null, 
/**
 * Arquivo do aceite no cofre (id)
 */
aceite_arquivo_id: number | null, 
/**
 * As opções oferecidas (vazio: proposta sem opções).
 */
opcoes: Array<OpcaoProposta>, 
/**
 * A opção que o cliente escolheu no aceite.
 */
aceite_opcao: number | null, 
/**
 * O checklist de início, gravado (nasce no aceite).
 */
inicio: Array<PassoInicio> | null, };

export type PropostaAceitar = { 
/**
 * id da proposta
 */
id: number, 
/**
 * como e quando o cliente aceitou
 */
dados?: Aceite | null, };

export type PropostaAplicarModelo = { 
/**
 * id do registro
 */
id: number, 
/**
 * modelo cujas seções e condições entram no rascunho
 */
modelo_id: number, };

export type PropostaCompleta = { 
/**
 * A proposta.
 */
proposta: Proposta, 
/**
 * Os itens.
 */
itens: Array<ItemProposta>, 
/**
 * As revisões.
 */
revisoes: Array<RevisaoResumo>, 
/**
 * Ainda é rascunho (pode editar)
 */
editavel: boolean, 
/**
 * Soma dos itens (antes do desconto).
 */
soma_itens: string, 
/**
 * Composição do preço calculada (interna).
 */
preco: Precificacao | null, 
/**
 * O total de cada opção (vazio sem opções).
 */
opcoes: Array<TotalOpcao>, 
/**
 * O checklist de início (proposta aceita): o gravado ou os passos padrão.
 */
inicio: Array<PassoInicio> | null, };

export type PropostaComposicao = { 
/**
 * id do registro
 */
id: number, 
/**
 * horas, despesas, impostos e margem; vazio limpa
 */
composicao?: Composicao | null, };

export type PropostaCriar = { 
/**
 * oportunidade que recebe a proposta
 */
oportunidade_id: number, };

export type PropostaDemanda = { 
/**
 * id do registro
 */
id: number, 
/**
 * canal, data e quem pediu
 */
dados: Demanda, };

export type PropostaEditar = { 
/**
 * id do registro
 */
id: number, 
/**
 * título, validade, seções e condições
 */
dados: DadosProposta, };

export type PropostaEnviar = { 
/**
 * id do registro
 */
id: number, };

export type PropostaHtml = { 
/**
 * id da proposta
 */
id: number, };

export type PropostaInicioSalvar = { 
/**
 * id da proposta
 */
id: number, 
/**
 * os passos (texto, feito, observação)
 */
passos: Array<PassoInicio>, };

export type PropostaItemRemover = { 
/**
 * id do registro
 */
id: number, 
/**
 * item a tirar
 */
item_id: number, };

export type PropostaItemSalvar = { 
/**
 * id do registro
 */
id: number, 
/**
 * item a editar; vazio cria um novo
 */
item_id?: number | null, 
/**
 * serviço, descrição, quantidade e valor unitário
 */
dados: DadosItemProposta, };

export type PropostaListar = { 
/**
 * filtros da lista
 */
filtro?: FiltroProposta | null, };

export type PropostaModeloArquivar = { 
/**
 * id do registro
 */
id: number, };

export type PropostaModeloSalvar = { 
/**
 * modelo a editar; vazio cria um novo
 */
id?: number | null, 
/**
 * nome, serviço, seções e condições
 */
dados: DadosModeloProposta, };

export type PropostaModelos = Record<symbol, never>;

export type PropostaOpcoesDosPacotes = { 
/**
 * id da proposta
 */
id: number, 
/**
 * serviço do catálogo cujos pacotes viram as opções
 */
servico_id: number, };

export type PropostaRecusar = { 
/**
 * id do registro
 */
id: number, 
/**
 * motivo da recusa
 */
motivo?: MotivoPerda | null, };

export type PropostaRevisar = { 
/**
 * id do registro
 */
id: number, 
/**
 * desconto, escopo, prazo, pagamento, correcao ou outro
 */
motivo?: string | null, 
/**
 * o que mudou (fica no histórico da negociação)
 */
nota?: string | null, };

export type PropostaSalvarModelo = { 
/**
 * id do registro
 */
id: number, 
/**
 * nome do modelo novo
 */
nome: string, 
/**
 * serviço a que o modelo se aplica
 */
servico_id?: number | null, };

export type PropostaVer = { 
/**
 * id do registro
 */
id: number, };

export type PuladosDoLote = { 
/**
 * Por que ficaram de fora.
 */
motivo: string, 
/**
 * Quantos.
 */
n: number, };

export type Qualificacao = { 
/**
 * Oportunidade (id).
 */
oportunidade_id: number, 
/**
 * Por que compra agora.
 */
motivo_compra: MotivoCompra | null, 
/**
 * Detalhe do motivo (qual norma, qual fiscalização, qual cliente).
 */
motivo_detalhe: string | null, 
/**
 * Até quando precisa.
 */
prazo: string | null, 
/**
 * Quem decide (nome e cargo).
 */
decisor: string | null, 
/**
 * Já falou com quem decide.
 */
falou_com_decisor: boolean, 
/**
 * Verba.
 */
verba: Verba | null, 
/**
 * Concorrentes na disputa.
 */
concorrentes: string | null, 
/**
 * Tamanho (quantos equipamentos, área, pontos).
 */
tamanho: string | null, 
/**
 * Data da visita técnica.
 */
visita_em: string | null, 
/**
 * O que ficou da visita.
 */
visita_obs: string | null, 
/**
 * O roteiro da visita (do catálogo, marcado na visita).
 */
roteiro: Array<PassoRoteiro>, 
/**
 * As objeções do cliente.
 */
objecoes: Array<Objecao>, 
/**
 * Quando mudou.
 */
atualizado_em: string | null, };

export type QualificacaoObjecao = { 
/**
 * a oportunidade
 */
oportunidade_id: number, 
/**
 * o tipo da objeção
 */
tipo: TipoObjecao, 
/**
 * o que o cliente disse
 */
texto?: string | null, };

export type QualificacaoSalvar = { 
/**
 * a oportunidade
 */
oportunidade_id: number, 
/**
 * a ficha
 */
dados: DadosQualificacao, };

export type QualificacaoVer = { 
/**
 * a oportunidade
 */
oportunidade_id: number, };

export type RadarAceitar = { 
/**
 * id da sugestão
 */
id: number, 
/**
 * `oportunidade` ou `tarefa`
 */
acao: string, };

export type RadarAtualizar = { 
/**
 * `false` = só analisa o que já foi coletado (padrão `true`)
 */
noticias?: boolean | null, };

export type RadarConfiguracao = Record<symbol, never>;

export type RadarDescartar = { 
/**
 * id da sugestão
 */
id: number, 
/**
 * por que não interessa
 */
motivo?: string | null, };

export type RadarFonteArquivar = { 
/**
 * id da fonte
 */
id: number, };

export type RadarFonteSalvar = { 
/**
 * fonte a editar; ausente = nova
 */
id?: number | null, 
/**
 * nome, tipo, endereço
 */
dados: DadosFonte, };

export type RadarListar = { 
/**
 * `nova` (padrão), `aceita` ou `descartada`
 */
situacao?: string | null, 
/**
 * máximo de linhas (padrão 100, até 500)
 */
limite?: number | null, };

export type RadarNoticias = { 
/**
 * máximo de linhas (padrão 100)
 */
limite?: number | null, };

export type RadarVer = { 
/**
 * id da sugestão
 */
id: number, };

export type RaioX = { 
/**
 * O que a empresa faz.
 */
resumo: string, 
/**
 * "ia" ou "regras"
 */
resumo_origem: string, 
/**
 * Aderência ao escritório (0–100)
 */
aderencia: number | null, 
/**
 * Por que a aderência.
 */
justificativa: string | null, 
/**
 * Quem é.
 */
perfil: Perfil, 
/**
 * Onde aparece.
 */
presenca: Presenca, 
/**
 * Sinais achados nos textos.
 */
sinais: Array<Sinal>, 
/**
 * Temas (código, rótulo)
 */
temas: Array<[string, string]>, 
/**
 * Serviços indicados.
 */
servicos: Array<ServicoIndicado>, 
/**
 * Pontos de atenção (empresa fechada, contato de contador…)
 */
atencao: Array<string>, 
/**
 * Observações livres.
 */
observacoes: Array<string>, 
/**
 * Perguntas para a conversa.
 */
perguntas: Array<string>, 
/**
 * Como abordar.
 */
abordagem: string, 
/**
 * O que a IA acrescentou, quando foi usada.
 */
ia: ParteIa | null, 
/**
 * Evidências numeradas (E1, E2…) de todas as fontes (2.23; antes, `sinais`).
 */
evidencias: Array<EvidenciaRaioX>, 
/**
 * Necessidades: temas com evidência, com a norma e os números das evidências.
 */
necessidades: Array<Necessidade>, 
/**
 * O que foi consultado em cada fonte e como terminou.
 */
consultas: Array<Consulta>, 
/**
 * Consultas que você abre (captcha, login): Bombeiros, CNDT, CEAT, redes…
 */
links: Array<LinkConsulta>, };

export type RaioXDaEmpresa = { 
/**
 * o último Raio-X gerado, se houver
 */
raio_x: RaioXGravado | null, 
/**
 * geração em andamento (ou a última)
 */
tarefa: Progresso, };

export type RaioXEmpresa = { 
/**
 * id da empresa
 */
id: number, };

export type RaioXEmpresaGerar = { 
/**
 * id da empresa
 */
id: number, 
/**
 * usar a IA local (padrão `true`)
 */
ia?: boolean | null, 
/**
 * pesquisar na web (padrão `true`, se ligado nas Configurações)
 */
pesquisar?: boolean | null, };

export type RaioXGravado = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Feito por regras ou com IA.
 */
origem: string, 
/**
 * Quando foi gerado.
 */
gerado_em: string, 
/**
 * O Raio-X.
 */
dados: RaioX, 
/**
 * As páginas lidas.
 */
fontes: Array<FonteTexto>, };

export type RaioXLead = { 
/**
 * id do registro
 */
id: number, };

export type RaioXLeadGerar = { 
/**
 * id do lead
 */
id: number, 
/**
 * usar a IA local (padrão `true`)
 */
ia?: boolean | null, };

export type RaioXTemas = Record<symbol, never>;

export type Rascunho = { 
/**
 * Tarefa da agenda (id).
 */
tarefa_id: number, 
/**
 * O tipo da tarefa tem mensagem.
 */
tem_mensagem: boolean, 
/**
 * "email" ou "whatsapp" (o que existe para este contato).
 */
canal_sugerido: string | null, 
/**
 * Nome de quem recebe.
 */
para_nome: string | null, 
/**
 * E-mail de quem recebe.
 */
para_email: string | null, 
/**
 * WhatsApp.
 */
whatsapp: string | null, 
/**
 * Telefone.
 */
telefone: string | null, 
/**
 * Assunto.
 */
assunto: string, 
/**
 * Texto.
 */
texto: string, 
/**
 * Message-ID do e-mail anterior (para responder na mesma conversa)
 */
em_resposta_a: string | null, 
/**
 * Lead (id).
 */
lead_id: number | null, 
/**
 * Empresa (id).
 */
empresa_id: number | null, 
/**
 * Tipo do e-mail ao enviar: followup (lead), resposta ou tarefa.
 */
tipo_envio: TipoEnvio, 
/**
 * "modelo" ou "ia".
 */
origem: string, };

export type ReceitaCancelar = Record<symbol, never>;

export type ReceitaImportar = { 
/**
 * UFs a importar
 */
ufs: Array<string>, };

export type ReceitaMunicipios = { 
/**
 * UFs onde procurar
 */
ufs: Array<string>, 
/**
 * parte do nome
 */
texto?: string | null, };

export type ReceitaNomes = { 
/**
 * códigos de CNAE
 */
cnaes?: Array<number> | null, 
/**
 * códigos de município (da Receita)
 */
municipios?: Array<number> | null, };

export type ReceitaPrevia = { 
/**
 * UFs a importar
 */
ufs: Array<string>, };

export type ReceitaRemover = { 
/**
 * UF a tirar
 */
uf: string, };

export type ReceitaStatus = Record<symbol, never>;

export type Recomendacao = { 
/**
 * Id do modelo recomendado.
 */
modelo: string, 
/**
 * Motor: `cpu`, `vulkan` ou `cuda`
 */
backend: string, 
/**
 * Por que esta escolha, para a tela.
 */
motivo: string, };

export type RedesEntrar = Record<symbol, never>;

export type RelatorioFuncionamento = { 
/**
 * Versão do Eng CRM.
 */
versao: string, 
/**
 * Quando foi gerado.
 */
gerado_em: string, 
/**
 * O teste ao vivo das fontes foi feito.
 */
ao_vivo: boolean, 
/**
 * Quanto tempo levou.
 */
segundos: number, 
/**
 * Itens com falha.
 */
falhas: number, 
/**
 * Itens com atenção.
 */
atencoes: number, 
/**
 * As seções.
 */
secoes: Array<SecaoRelatorio>, 
/**
 * O arquivo gravado.
 */
arquivo: string | null, };

export type Removidos = { 
/**
 * estabelecimentos removidos
 */
removidos: number, };

export type RepoHf = { 
/**
 * "dono/nome"
 */
repo: string, 
/**
 * Downloads no último mês.
 */
downloads: number, 
/**
 * Curtidas.
 */
curtidas: number, 
/**
 * Última atualização (AAAA-MM-DD).
 */
atualizado: string | null, 
/**
 * O repositório é de modelo de imagem e texto (o Eng só usa o texto).
 */
imagem: boolean, };

export type Resposta = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Remetente.
 */
de: string, 
/**
 * Nome do remetente.
 */
nome_de: string | null, 
/**
 * Assunto.
 */
assunto: string | null, 
/**
 * Texto, sem a citação do e-mail original.
 */
texto: string | null, 
/**
 * Quando chegou.
 */
recebido_em: string | null, 
/**
 * E-mail enviado (id).
 */
envio_id: number | null, 
/**
 * Lead (id).
 */
lead_id: number | null, 
/**
 * Nome do lead (para mostrar).
 */
lead_nome: string | null, 
/**
 * Como o Eng entendeu a resposta.
 */
classificacao: Classificacao, 
/**
 * Quem classificou: `regra`, `ia` ou `engenheiro`
 */
classificado_por: string, 
/**
 * Pendente (espera o engenheiro), ignorado ou confirmado.
 */
estado: "pendente" | "ignorado" | "confirmado", 
/**
 * Tarefa da agenda (id).
 */
tarefa_id: number | null, 
/**
 * Quando foi criado.
 */
criado_em: string, };

export type RespostaObjecao = { 
/**
 * Tipo.
 */
tipo: TipoObjecao, 
/**
 * Nome para a tela.
 */
rotulo: string, 
/**
 * Como responder.
 */
resposta: string, };

export type RespostaUso = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Semana da resposta (segunda-feira)
 */
data: string, 
/**
 * Horas da semana gastas fora da engenharia (comercial, financeiro, papelada)
 */
horas_fora_engenharia: string, 
/**
 * Horas de engenharia na semana.
 */
horas_engenharia: string | null, 
/**
 * O que mais atrapalhou na semana.
 */
maior_dor: string | null, 
/**
 * Quando foi criado.
 */
criado_em: string, };

export type ResultadoBusca = { 
/**
 * `empresa`, `contato`, `oportunidade` ou `proposta`.
 */
tipo: string, 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * O que aparece na lista.
 */
titulo: string, 
/**
 * Detalhe (cliente, cidade, situação)
 */
subtitulo: string | null, };

export type ResultadoCarteira = { 
/**
 * Itens em que a ação foi feita.
 */
feitos: number, 
/**
 * Os que ficaram de fora, com o motivo.
 */
pulados: Array<string>, 
/**
 * Oportunidades criadas (renovações).
 */
oportunidades: Array<number>, };

export type ResultadoDecisao = { 
/**
 * O piloto.
 */
piloto: Piloto, 
/**
 * Campanha completa criada ao escalar.
 */
campanha_nova_id: number | null, };

export type ResultadoDoLote = { 
/**
 * A ação feita.
 */
acao: string, 
/**
 * Leads no grupo.
 */
total: number, 
/**
 * Leads em que a ação foi feita.
 */
feitos: number, 
/**
 * Os que ficaram de fora, por motivo.
 */
pulados: Array<PuladosDoLote>, 
/**
 * A ação mandou trabalho para a fila.
 */
usa_a_fila: boolean, };

export type ResultadoEntradas = { 
/**
 * Feitos.
 */
feitos: number, 
/**
 * De fora, com o motivo.
 */
pulados: Array<string>, };

export type ResultadoImportacao = { 
/**
 * Empresas cadastradas.
 */
importadas: number, 
/**
 * Linhas puladas (empresa já existente ou sem nome)
 */
ignoradas: number, 
/**
 * Erros por linha.
 */
erros: Array<string>, };

export type ResultadoLeitura = { 
/**
 * Mensagens olhadas.
 */
verificados: number, 
/**
 * Respostas a e-mails do Eng.
 */
respostas: number, 
/**
 * Respostas que esperam a confirmação do engenheiro.
 */
pendentes: number, 
/**
 * E-mails do formulário do site que viraram contatos que chegaram.
 */
formularios: number, };

export type ResultadoLote = { 
/**
 * E-mails postos na fila.
 */
enfileirados: number, 
/**
 * Leads sem e-mail.
 */
sem_email: number, 
/**
 * Leads sem a mensagem de e-mail escrita.
 */
sem_mensagem: number, 
/**
 * Já estavam na fila (ou já foram enviados)
 */
ja_na_fila: number, 
/**
 * Pediram para não ser contatados.
 */
bloqueados: number, 
/**
 * E-mail descartado na validação (contador, inválido) ou empresa fechada.
 */
contato_invalido: number, };

export type ResultadoVarredura = { 
/**
 * tarefas criadas, por tipo
 */
criadas: { [key in string]: number }, 
/**
 * tarefas automáticas fechadas porque a causa se resolveu
 */
fechadas: number, 
/**
 * propostas que passaram da validade
 */
propostas_expiradas: number, };

export type ResumoCarteira = { 
/**
 * Clientes com algo vendido.
 */
clientes: number, 
/**
 * Itens ainda não entregues.
 */
a_entregar: number, 
/**
 * Vencem nos próximos 90 dias (entregues, sem renovação aberta).
 */
vencendo: number, 
/**
 * Valor do que vence nos próximos 90 dias.
 */
valor_vencendo: string, 
/**
 * Já venceram e ninguém tratou.
 */
vencidos: number, 
/**
 * Valor do que venceu sem tratar.
 */
valor_vencidos: string, 
/**
 * Renovações abertas no funil.
 */
em_renovacao: number, 
/**
 * Receita recorrente por mês (contratos ativos).
 */
recorrente_mensal: string, 
/**
 * Renovável nos próximos 12 meses (valor).
 */
renovavel_12m: string, 
/**
 * Itens que venceram nos últimos 12 meses.
 */
venceram_12m: number, 
/**
 * Destes, os renovados.
 */
renovados_12m: number, 
/**
 * Entregues esperando avaliação e pedido de indicação.
 */
pos_entrega: number, 
/**
 * Nota média dos clientes (0 a 10).
 */
nota_media: number | null, 
/**
 * Quantas avaliações.
 */
avaliacoes: number, 
/**
 * Notas 9 e 10 (recomendam).
 */
promotores: number, 
/**
 * Notas de 0 a 6.
 */
detratores: number, 
/**
 * % de promotores − % de detratores (de −100 a 100), com ao menos uma avaliação.
 */
nps: number | null, };

export type ResumoRadar = { 
/**
 * Buscas feitas.
 */
buscas: number, 
/**
 * Notícias novas guardadas.
 */
noticias_novas: number, 
/**
 * Notícias analisadas.
 */
analisadas: number, 
/**
 * Sugestões novas.
 */
sugestoes_novas: number, 
/**
 * Notícias analisadas pela IA.
 */
com_ia: number, 
/**
 * Erros.
 */
erros: Array<string>, };

export type Revisao = { 
/**
 * A meta do mês.
 */
meta: MetaMes, 
/**
 * A previsão de entrada.
 */
previsao: Array<JanelaPrevisao>, 
/**
 * O ritmo da semana.
 */
ritmo: Ritmo, 
/**
 * As taxas.
 */
taxas: Taxas, 
/**
 * Vendas por origem comercial (90 dias).
 */
vendas_por_origem: Array<ContagemOrigem>, 
/**
 * Oportunidades abertas por origem.
 */
abertas_por_origem: Array<ContagemOrigem>, 
/**
 * Motivos de perda (90 dias).
 */
motivos_perda: Array<ContagemOrigem>, 
/**
 * Números por canal (90 dias), com a parte da meta que falta (ADR 0036).
 */
canais: Array<NumerosCanalVenda>, 
/**
 * Receita recorrente por mês (contratos da carteira), separada da venda nova.
 */
recorrente_mensal: string, 
/**
 * As hipóteses mais promissoras.
 */
hipoteses: Array<ItemMercado>, 
/**
 * Os pilotos em andamento.
 */
pilotos: Array<Piloto>, 
/**
 * Sugestões de ação em frases curtas.
 */
acoes: Array<string>, };

export type RevisaoComercial = Record<symbol, never>;

export type RevisaoResumo = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Número da revisão.
 */
revisao: number, 
/**
 * Situação da revisão.
 */
status: string, 
/**
 * Total da revisão.
 */
total: string, 
/**
 * Por que foi revisada.
 */
motivo_revisao: string | null, 
/**
 * Nota da revisão para o cliente.
 */
nota_revisao: string | null, 
/**
 * Quando foi enviada.
 */
enviada_em: string | null, };

export type Ritmo = { 
/**
 * Segunda-feira da semana.
 */
semana_inicio: string, 
/**
 * Abordagens feitas.
 */
abordagens: number, 
/**
 * Conversas.
 */
conversas: number, 
/**
 * Propostas enviadas.
 */
propostas: number, 
/**
 * Vendas.
 */
vendas: number, 
/**
 * Abordagens necessárias na semana.
 */
abordagens_meta: number, 
/**
 * Propostas necessárias na semana.
 */
propostas_meta: number, 
/**
 * Tarefas comerciais concluídas.
 */
tarefas_concluidas: number, 
/**
 * Tarefas comerciais atrasadas.
 */
tarefas_atrasadas: number, };

export type RoteiroLigacao = { 
/**
 * Lead (id).
 */
lead_id: number, 
/**
 * Nome da empresa.
 */
nome: string, 
/**
 * Com quem falar (decisor anotado ou sócio da Receita).
 */
decisor: string | null, 
/**
 * Telefone para ligar (o escolhido na validação, senão o da Receita).
 */
telefone: string | null, 
/**
 * WhatsApp, se houver.
 */
whatsapp: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * Serviço oferecido.
 */
servico: string | null, 
/**
 * A abertura, pronta para ler.
 */
abertura: string, 
/**
 * Por que ligar: o gancho e as necessidades que o Raio-X achou (com a norma).
 */
motivos: Array<string>, 
/**
 * Perguntas para a conversa.
 */
perguntas: Array<string>, 
/**
 * Objeções comuns e como responder.
 */
objecoes: Array<ObjecaoLigacao>, 
/**
 * O que já aconteceu com o lead (mais recente primeiro).
 */
historico: Array<string>, 
/**
 * O lead ainda não tem Raio-X (o roteiro fica só com a campanha).
 */
sem_raio_x: boolean, 
/**
 * A persona da campanha (nome), se houver.
 */
persona: string | null, };

export type Secao = { 
/**
 * Título da seção.
 */
titulo: string, 
/**
 * Texto da seção.
 */
texto: string, };

export type SecaoRelatorio = { 
/**
 * Título da seção.
 */
titulo: string, 
/**
 * O que a seção confere, em uma frase.
 */
explicacao: string, 
/**
 * Os itens, na ordem.
 */
itens: Array<ItemRelatorio>, };

export type Segmento = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Nome do segmento.
 */
nome: string, 
/**
 * O público na base da Receita.
 */
filtros: Filtros, 
/**
 * Quando foi arquivado (`None` = ativo).
 */
arquivado_em: string | null, };

export type SegmentoArquivar = { 
/**
 * id do registro
 */
id: number, };

export type SegmentoListar = Record<symbol, never>;

export type SegmentoSalvar = { 
/**
 * segmento a editar; vazio cria um novo
 */
id?: number | null, 
/**
 * nome e filtros (UFs, setores, porte…)
 */
dados: DadosSegmento, };

export type SegmentoTamanho = { 
/**
 * filtros do público (UFs, setores, porte…)
 */
filtros: Filtros, };

export type SegmentoVer = { 
/**
 * id do registro
 */
id: number, };

export type Servico = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Nome do serviço.
 */
nome: string, 
/**
 * Unidade de venda (serviço, m², ponto, equipamento…)
 */
unidade: string, 
/**
 * Preço base por unidade.
 */
preco_base: string, 
/**
 * O serviço exige ART.
 */
exige_art: boolean, 
/**
 * É serviço recorrente (PMOC, manutenção…)
 */
recorrente: boolean, 
/**
 * Itens do checklist da OS.
 */
checklist_padrao: Array<string>, 
/**
 * Documentos que todo projeto deste serviço deve ter.
 */
docs_obrigatorios: Array<string>, 
/**
 * Texto padrão do item na proposta.
 */
descricao_padrao: string | null, 
/**
 * Meses até vencer (laudo anual = 12). Gera a tarefa de renovação.
 */
validade_meses: number | null, 
/**
 * Quando foi arquivado (`None` = ativo).
 */
arquivado_em: string | null, 
/**
 * Pacotes prontos.
 */
pacotes: Array<Pacote>, 
/**
 * Serviços que costumam vir depois deste.
 */
relacionados: Array<number>, 
/**
 * Motivos de compra ligados ao serviço.
 */
motivos: Array<number>, 
/**
 * Temas do Raio-X que o serviço atende (códigos de [`super::temas::TEMAS`]; ADR 0026).
 */
temas: Array<string>, 
/**
 * Id no Eng ERP: o serviço é a cópia do catálogo do ERP (2.44, F5-R02) e só se lê aqui.
 */
id_erp: number | null, 
/**
 * Código no Eng ERP (o que as obrigações guardam, F5-R03).
 */
codigo_erp: string | null, 
/**
 * O serviço do ERP que ficou no lugar deste (juntado na conferência, F5-R01).
 */
substituido_por: number | null, };

export type ServicoArquivar = { 
/**
 * id do registro
 */
id: number, };

export type ServicoIndicado = { 
/**
 * Serviço do catálogo (id).
 */
servico_id: number, 
/**
 * Nome do serviço.
 */
nome: string, 
/**
 * Por que (os temas e sinais que levaram a ele)
 */
motivos: Array<string>, };

export type ServicoListar = { 
/**
 * `true` inclui os arquivados
 */
incluir_arquivados?: boolean | null, };

export type ServicoNaConferencia = { 
/**
 * Id no CRM.
 */
id: number, 
/**
 * Nome.
 */
nome: string, 
/**
 * Preço base.
 */
preco_base: string, 
/**
 * Código no ERP (só na cópia do ERP).
 */
codigo_erp: string | null, };

export type ServicoSalvar = { 
/**
 * serviço a editar; vazio cria um novo
 */
id?: number | null, 
/**
 * nome, preço de referência, validade da inspeção e modelos
 */
dados: DadosServico, };

export type Setor = { 
/**
 * Os CNAEs do setor.
 */
cnaes: Array<Cnae>, 
/**
 * Campanhas e segmentos que usam o setor.
 */
em_uso: number, 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Nome do setor.
 */
nome: string, 
/**
 * Observação livre.
 */
observacao: string | null, 
/**
 * Palavras no nome da empresa que também fazem parte do setor (separadas por vírgula)
 */
palavras: string | null, 
/**
 * Inclui empresas que têm o CNAE como atividade secundária.
 */
incluir_secundarios: boolean, 
/**
 * De onde veio o setor: `engenheiro` ou `sistema`
 */
origem: string, 
/**
 * Quando foi arquivado (`None` = ativo).
 */
arquivado_em: string | null, };

export type SetorArquivar = { 
/**
 * id do registro
 */
id: number, 
/**
 * `false` desarquiva (padrão `true`)
 */
arquivar?: boolean | null, };

export type SetorDaCidade = { 
/**
 * A classe do CNAE, com 4 algarismos.
 */
cnae: string, 
/**
 * O nome da classe.
 */
descricao: string | null, 
/**
 * Os estabelecimentos com empregado (RAIS).
 */
estabelecimentos: number, 
/**
 * Os vínculos ativos (RAIS).
 */
vinculos: number, 
/**
 * O saldo de empregos dos últimos 12 meses (Novo Caged).
 */
saldo_12_meses: number, 
/**
 * Os acidentes comunicados (CAT).
 */
acidentes: number, 
/**
 * Os acidentes com morte.
 */
obitos: number, };

export type SetorListar = { 
/**
 * `true` inclui os arquivados
 */
arquivados?: boolean | null, };

export type SetorSalvar = { 
/**
 * setor a editar; vazio cria um novo
 */
id?: number | null, 
/**
 * nome e CNAEs do setor
 */
dados: DadosSetor, };

export type SetorTamanho = { 
/**
 * id do registro
 */
id: number, };

export type SetorVer = { 
/**
 * id do registro
 */
id: number, };

export type Sinal = { 
/**
 * Código do tema.
 */
tema: string, 
/**
 * O trecho.
 */
texto: string, 
/**
 * "Receita", URL da página ou "IA".
 */
fonte: string | null, };

export type SistemaAbrir = { 
/**
 * endereço (https:, mailto:, tel:…)
 */
url: string, };

export type SistemaAbrirPasta = { 
/**
 * caminho completo
 */
caminho: string, };

export type SistemaBackup = Record<symbol, never>;

export type SistemaBackups = Record<symbol, never>;

export type SistemaConfigurar = { 
/**
 * servidor, porta, usuário, senha e banco (senha vazia mantém a salva)
 */
conexao: ConfigConexao, 
/**
 * pasta dos arquivos do Eng; vazio mantém a atual
 */
pasta_arquivos?: string | null, };

export type SistemaDiagnostico = Record<symbol, never>;

export type SistemaIniciar = Record<symbol, never>;

export type SistemaLigado = Record<symbol, never>;

export type SistemaPreferencias = Record<symbol, never>;

export type SistemaPreferenciasSalvar = { 
/**
 * IA local
 */
ia?: ConfigIa | null, 
/**
 * base da Receita
 */
receita?: ConfigReceita | null, 
/**
 * campanhas e fila
 */
campanhas?: ConfigCampanhas | null, 
/**
 * agenda
 */
agenda?: ConfigAgenda | null, 
/**
 * vendas
 */
vendas?: ConfigVendas | null, 
/**
 * backup
 */
backup?: ConfigBackup | null, 
/**
 * atualizações
 */
atualizacao?: ConfigAtualizacao | null, 
/**
 * e-mail (senha vazia mantém a atual)
 */
email?: ConfigEmail | null, 
/**
 * validação (chave vazia mantém a atual; "-" apaga)
 */
validacao?: ConfigValidacao | null, };

export type SistemaRelatorio = Record<symbol, never>;

export type SistemaRelatorioGerar = { 
/**
 * Testar as fontes na internet agora (leva alguns minutos).
 */
ao_vivo: boolean, 
/**
 * CNPJ da empresa de teste (vazio = a CEMIG).
 */
cnpj: string | null, };

export type SistemaStatus = Record<symbol, never>;

export type SistemaSupervisor = Record<symbol, never>;

export type SituacaoCno = "ativa" | "suspensa" | "paralisada" | "encerrada" | "nula" | "outra";

export type SituacaoDisco = { 
/**
 * Pasta medida.
 */
pasta: string, 
/**
 * Bytes livres.
 */
livre: number, 
/**
 * "ok", "baixo", "critico"
 */
nivel: string, 
/**
 * Aviso para a tela, quando o espaço está baixo.
 */
mensagem: string | null, };

export type SituacaoEntrada = "nova" | "respondida" | "oportunidade" | "descartada";

export type SituacaoHipotese = "ideia" | "em_piloto" | "validada" | "ajustar" | "abandonada";

export type SituacaoIntegracao = { 
/**
 * Até onde o ERP confirmou que leu.
 */
confirmado_ate: number, 
/**
 * Mudanças que o ERP ainda não buscou.
 */
pendentes: number, 
/**
 * Última vez que o ERP falou com o Comercial.
 */
ultimo_contato: string | null, 
/**
 * Avisos do ERP com erro (cliente não encontrado…).
 */
avisos_com_erro: number, 
/**
 * Os avisos recebidos mais recentes (os com erro primeiro).
 */
avisos: Array<AvisoRecebido>, };

export type SituacaoItem = "a_entregar" | "entregue" | "renovacao" | "renovado" | "nao_renova";

export type SituacaoRelatorio = { 
/**
 * O último relatório gerado desde que o servidor ligou.
 */
relatorio: RelatorioFuncionamento | null, 
/**
 * A geração em andamento (ou a última).
 */
tarefa: Progresso, };

export type SituacaoSupervisor = { 
/**
 * versão instalada
 */
versao: string, 
/**
 * banco, fila, IA, navegador, backup, agenda e Receita
 */
itens: Array<ItemSupervisor>, 
/**
 * o que o supervisor fez por último
 */
supervisor: EstadoSupervisor, 
/**
 * cada tarefa de fundo: voltas, a última e o último erro
 */
tarefas: Array<SituacaoTarefa>, };

export type SituacaoTarefa = { 
/**
 * nome da tarefa
 */
nome: string, 
/**
 * voltas feitas desde que o agendador ligou
 */
voltas: number, 
/**
 * quando a última volta terminou
 */
ultima_volta: string | null, 
/**
 * erro da última volta (vazio se deu certo)
 */
ultimo_erro: string | null, 
/**
 * está no meio de uma volta agora
 */
rodando: boolean, };

export type Socio = { 
/**
 * Nome.
 */
nome: string, 
/**
 * Qualificação na sociedade (administrador, sócio…)
 */
qualificacao: string | null, };

export type SocioLead = { 
/**
 * Nome do sócio.
 */
nome: string, 
/**
 * Qualificação do sócio (código da Receita)
 */
qualificacao: number | null, 
/**
 * Tipo: 1 pessoa jurídica, 2 pessoa física, 3 estrangeiro.
 */
tipo: number | null, };

export type StatusAtualizacao = { 
/**
 * versão instalada
 */
versao_atual: string, 
/**
 * versão nova achada, se houver
 */
disponivel: Manifesto | null, 
/**
 * quando foi a última verificação
 */
verificada_em: string | null, 
/**
 * erro da última verificação
 */
erro: string | null, 
/**
 * instalador baixado e conferido, pronto para rodar
 */
pronta: string | null, 
/**
 * download em andamento (ou o último)
 */
tarefa: Progresso, };

export type StatusBasesPublicas = { 
/**
 * as bases e a situação de cada uma
 */
bases: Array<BasePublica>, 
/**
 * UFs que limitam a dívida ativa (as da base da Receita; vazio = o país todo)
 */
ufs: Array<string>, 
/**
 * importação em andamento (ou a última)
 */
tarefa: Progresso, };

export type StatusCampanha = "ativa" | "pausada" | "concluida";

export type StatusEmail = { 
/**
 * configuração, sem a senha
 */
config: EmailPublico, 
/**
 * envios na fila, de hoje e com erro
 */
contagem: ContagemEmail, 
/**
 * o que o correio (envio e leitura em segundo plano) fez por último
 */
correio: EstadoCorreio, };

export type StatusFila = { 
/**
 * leads esperando pesquisa ou mensagem
 */
pendentes: number, 
/**
 * a fila está ligada neste processo
 */
rodando: boolean, 
/**
 * "parada", "aguardando", "trabalhando", "pausada", "sem_ia", "sem_banco"
 */
situacao: string, 
/**
 * Mensagem para a tela.
 */
mensagem: string | null, 
/**
 * Lead (id).
 */
lead_id: number | null, 
/**
 * Nome do lead (para mostrar).
 */
lead_nome: string | null, 
/**
 * Código da campanha do lead atual.
 */
campanha: string | null, 
/**
 * "pesquisando na internet", "analisando com a IA", "escrevendo mensagens"
 */
passo: string | null, 
/**
 * Leads processados nesta sessão.
 */
processados: number, 
/**
 * O último erro.
 */
ultimo_erro: string | null, 
/**
 * Média de segundos por lead nesta sessão.
 */
segundos_por_lead: number | null, 
/**
 * A pesquisa está usando o navegador (sites que só abrem com JavaScript)
 */
navegador: boolean, 
/**
 * O buscador em uso ("Google", "DuckDuckGo (o Google pediu verificação)"…); vazio = ainda
 * não pesquisou nesta sessão.
 */
buscador: string | null, 
/**
 * Quando um buscador pediu verificação ("não sou um robô") pela última vez nesta sessão.
 */
verificacao_em: string | null, };

export type StatusIa = { 
/**
 * o que este computador tem (memória, processador, placa de vídeo)
 */
hardware: Hardware, 
/**
 * modelo e motor recomendados para ele
 */
recomendacao: Recomendacao, 
/**
 * modelos que o Eng sabe instalar
 */
modelos: Array<Modelo>, 
/**
 * modelos que o outro produto (Eng Comercial ou Eng ERP) já baixou e que este pode usar sem
 * baixar de novo
 */
de_outros: Array<ModeloDeOutro>, 
/**
 * o que está instalado
 */
instalacao: Instalacao, 
/**
 * o servidor da IA está ligado agora
 */
ligado: boolean, 
/**
 * o que a IA ligada tem de diferente do configurado (contexto reduzido por falta de memória)
 */
aviso: string | null, 
/**
 * instalação em andamento (ou a última)
 */
tarefa: Progresso, 
/**
 * configuração da IA
 */
config: ConfigIa, };

export type StatusProposta = "rascunho" | "enviada" | "aceita" | "recusada" | "expirada" | "substituida";

export type StatusReceita = { 
/**
 * UFs já importadas
 */
importadas: Array<UfImportada>, 
/**
 * espaço que a base ocupa no banco
 */
tamanho_banco_bytes: number, 
/**
 * limite configurado para a base
 */
limite_bytes: number, 
/**
 * espaço livre no disco do banco (quando dá para saber)
 */
disco_livre_bytes: number | null, 
/**
 * importação em andamento (ou a última)
 */
tarefa: Progresso, 
/**
 * configuração da importação
 */
config: ConfigReceita, };

export type StatusSistema = { 
/**
 * versão instalada
 */
versao: string, 
/**
 * há uma conexão configurada
 */
configurado: boolean, 
/**
 * o banco está conectado agora
 */
conectado: boolean, 
/**
 * a conexão configurada (sem a senha)
 */
conexao: ConexaoPublica | null, 
/**
 * pasta dos arquivos do Eng
 */
pasta_arquivos: string, 
/**
 * onde fica o arquivo de configuração
 */
arquivo_config: string, 
/**
 * último erro ao ligar o banco
 */
erro: string | null, 
/**
 * o Eng está ligando o banco
 */
iniciando: boolean, 
/**
 * etapa da partida (para a tela de abertura)
 */
etapa: string | null, 
/**
 * usa o PostgreSQL embutido
 */
embutido: boolean, 
/**
 * o PostgreSQL embutido está instalado
 */
embutido_disponivel: boolean, 
/**
 * motor do banco (sempre "postgres")
 */
motor: string, 
/**
 * o que o vigia do banco viu
 */
banco: EstadoBanco, 
/**
 * espaço livre no disco do banco
 */
disco: SituacaoDisco | null, };

export type StatusValidacao = { 
/**
 * validação de campanha em andamento (ou a última)
 */
tarefa: Progresso, 
/**
 * há uma chave da API salva?
 */
maps_configurado: boolean, 
/**
 * consultas feitas neste mês
 */
maps_uso_mes: number, 
/**
 * limite de consultas por mês
 */
maps_limite_mes: number, 
/**
 * a validação usa o Maps sozinha?
 */
maps_automatico: boolean, };

export type SugestaoRadar = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * `noticia` ou `dados` (dos dados do Eng)
 */
origem: string, 
/**
 * Título da sugestão.
 */
titulo: string, 
/**
 * Por que é uma oportunidade.
 */
motivo: string, 
/**
 * O que fazer primeiro.
 */
primeiro_passo: string | null, 
/**
 * Serviço do catálogo (id).
 */
servico_id: number | null, 
/**
 * Nome do serviço (para mostrar).
 */
servico_nome: string | null, 
/**
 * Empresa (id).
 */
empresa_id: number | null, 
/**
 * Nome da empresa (para mostrar).
 */
empresa_nome: string | null, 
/**
 * Lead (id).
 */
lead_id: number | null, 
/**
 * Nome do lead (para mostrar).
 */
lead_nome: string | null, 
/**
 * Tema do Raio-X.
 */
tema: string | null, 
/**
 * Aderência (0–100)
 */
aderencia: number, 
/**
 * Quem sugeriu: `regras` ou `ia`
 */
feita_por: string, 
/**
 * Nova, aceita ou descartada.
 */
situacao: string, 
/**
 * Por que foi descartada.
 */
motivo_descarte: string | null, 
/**
 * Oportunidade (id).
 */
oportunidade_id: number | null, 
/**
 * Tarefa da agenda (id).
 */
tarefa_id: number | null, 
/**
 * Notícia (id).
 */
noticia_id: number | null, 
/**
 * Título da notícia.
 */
noticia_titulo: string | null, 
/**
 * Endereço da notícia.
 */
noticia_url: string | null, 
/**
 * Veículo da notícia.
 */
noticia_veiculo: string | null, 
/**
 * Data da notícia.
 */
noticia_data: string | null, 
/**
 * Quando foi criado.
 */
criado_em: string, };

export type TamanhoSetor = { 
/**
 * empresas por UF importada
 */
ufs: Array<EmpresasNaUf>, 
/**
 * soma de todas as UFs
 */
total: number, 
/**
 * CNAEs do setor sem nenhuma empresa na base local (talvez estejam errados)
 */
cnaes_sem_empresas: Array<Cnae>, 
/**
 * aviso para a tela (base da Receita ainda não importada)
 */
aviso: string | null, };

export type Tarefa = { 
/**
 * Identificador no banco.
 */
id: number, 
/**
 * Tipo da tarefa (`followup_lead`, `cobrar_titulo`, `manual`…): diz de onde ela veio e como se resolve.
 */
tipo: string, 
/**
 * O que fazer, numa linha.
 */
titulo: string, 
/**
 * Detalhes para fazer a tarefa.
 */
descricao: string | null, 
/**
 * Dia em que a tarefa vence.
 */
data: string, 
/**
 * Prioridade (maior = mais urgente).
 */
prioridade: number, 
/**
 * Pendente, concluída, adiada ou descartada.
 */
estado: string, 
/**
 * Tipo do registro que gerou a tarefa (`lead`, `titulo`, `proposta`…); `manual` quando o engenheiro criou.
 */
origem_tipo: string, 
/**
 * Origem (id).
 */
origem_id: number | null, 
/**
 * Empresa (id).
 */
empresa_id: number | null, 
/**
 * Nome da empresa (para mostrar).
 */
empresa_nome: string | null, 
/**
 * Oportunidade (id).
 */
oportunidade_id: number | null, 
/**
 * Código da oportunidade (para mostrar).
 */
oportunidade_codigo: string | null, 
/**
 * Lead (id).
 */
lead_id: number | null, 
/**
 * Dados extras da origem que a tela usa (ex.: a mensagem pronta do follow-up)
 */
contexto: JsonValue | null, 
/**
 * O que aconteceu, anotado ao concluir.
 */
resultado: string | null, 
/**
 * Quantas vezes foi adiada.
 */
adiamentos: number, 
/**
 * Quem criou: `sistema` (varredura da agenda) ou `engenheiro`
 */
criado_por: string, 
/**
 * Quando foi concluída.
 */
concluida_em: string | null, 
/**
 * Quando foi criado.
 */
criado_em: string, };

export type TarefaAdiar = { 
/**
 * id do registro
 */
id: number, 
/**
 * nova data; vazio adia para o próximo dia útil
 */
data?: string | null, };

export type TarefaConcluir = { 
/**
 * id do registro
 */
id: number, 
/**
 * o que aconteceu (fica no histórico)
 */
resultado?: string | null, };

export type TarefaCriar = { 
/**
 * título, tipo, data, prioridade e o registro ligado
 */
dados: DadosTarefa, };

export type TarefaDescartar = { 
/**
 * id do registro
 */
id: number, 
/**
 * por que não precisa mais
 */
motivo?: string | null, };

export type TarefaEditar = { 
/**
 * id do registro
 */
id: number, 
/**
 * título, tipo, data, prioridade e o registro ligado
 */
dados: DadosTarefa, };

export type TarefaListar = { 
/**
 * filtros da lista
 */
filtro?: FiltroTarefa | null, };

export type TarefaRascunho = { 
/**
 * id da tarefa
 */
id: number, 
/**
 * `true` pede à IA local que reescreva com o histórico do cliente
 */
ia?: boolean | null, };

export type TarefaVer = { 
/**
 * id do registro
 */
id: number, };

export type Taxas = { 
/**
 * Ganhas / (ganhas + perdidas), últimos 12 meses (%).
 */
fechamento_pct: number, 
/**
 * O fechamento vem do histórico (senão é o padrão)
 */
fechamento_historico: boolean, 
/**
 * Ganhas / propostas enviadas e decididas (%).
 */
proposta_para_venda_pct: number, 
/**
 * Ticket médio das vendas.
 */
ticket_medio: string, 
/**
 * O ticket vem do histórico.
 */
ticket_historico: boolean, 
/**
 * Dias médios entre criar e ganhar a oportunidade.
 */
dias_para_fechar: number, 
/**
 * Respostas / abordagens nas campanhas (%).
 */
resposta_pct: number, };

export type TemaRaioX = { 
/**
 * código do tema
 */
codigo: string, 
/**
 * como aparece na tela
 */
rotulo: string, 
/**
 * norma ou lei ligada ("" quando não há)
 */
norma: string, 
/**
 * serviços ligados pelo nome, para o serviço do catálogo que ainda não marcou temas
 */
servicos_reserva: Array<string>, };

export type TesteEmail = { 
/**
 * envio e leitura funcionaram
 */
ok: boolean, 
/**
 * texto para a tela
 */
mensagem: string, };

export type TesteIa = { 
/**
 * frase gerada
 */
exemplo: string | null, 
/**
 * velocidade da geração
 */
tokens_por_segundo: number, 
/**
 * tempo total
 */
segundos: number, };

export type TesteMaps = { 
/**
 * a chave funcionou
 */
ok: boolean, 
/**
 * os três primeiros lugares achados
 */
resultados: Array<LugarMaps>, };

export type TipoAtividade = "ligacao" | "whatsapp" | "email" | "visita" | "reuniao" | "tarefa" | "nota";

export type TipoEnvio = "primeiro_contato" | "followup" | "tarefa" | "resposta" | "manual";

export type TipoEvidencia = "venda_propria" | "pedido_orcamento" | "fiscalizacao_noticia" | "concorrente" | "conversa_dor" | "piloto_bom" | "contra";

export type TipoMotivo = "obrigacao_fiscalizada" | "exigencia_terceiro" | "evento" | "ganho_dinheiro" | "obrigacao_sem_fiscalizacao" | "seria_bom";

export type TipoObjecao = "preco" | "prazo" | "ja_tem_fornecedor" | "nao_e_prioridade" | "sem_verba" | "precisa_aprovacao" | "confianca" | "outro";

export type TipoParceiro = "instalador" | "locadora" | "contador" | "tecnico_seguranca" | "arquiteto" | "construtora" | "cliente" | "sebrae" | "outro";

export type TomCampanha = "consultivo" | "direto" | "formal" | "amigavel";

export type Totais = { 
/**
 * Valor das oportunidades em aberto.
 */
funil_aberto: string, 
/**
 * Valor das oportunidades em aberto pela probabilidade.
 */
funil_ponderado: string, 
/**
 * Oportunidades em aberto.
 */
oportunidades_abertas: number, };

export type TotalOpcao = { 
/**
 * Número da opção (1, 2 ou 3).
 */
numero: number, 
/**
 * Nome.
 */
nome: string, 
/**
 * Descrição.
 */
descricao: string | null, 
/**
 * É a recomendada.
 */
recomendada: boolean, 
/**
 * Itens só desta opção.
 */
itens: number, 
/**
 * Itens comuns + os da opção.
 */
soma: string, 
/**
 * Soma menos o desconto.
 */
total: string, };

export type UfImportada = { 
/**
 * UF (sigla do estado).
 */
uf: string, 
/**
 * Mês dos arquivos (AAAA-MM)
 */
mes: string, 
/**
 * Estabelecimentos ativos importados.
 */
estabelecimentos: number, 
/**
 * Quando foi importada.
 */
importado_em: string, };

export type UsoHistorico = Record<symbol, never>;

export type UsoResponder = { 
/**
 * horas da semana, maior dor e a data da resposta
 */
dados: DadosUso, };

export type Validacao = { 
/**
 * confirmado, divergente, sem_confirmacao, problema, fechada
 */
situacao: string, 
/**
 * O resultado em linguagem de gente.
 */
resumo: string, 
/**
 * Os contatos escolhidos (o melhor de cada tipo)
 */
escolhidos: ContatosValidos, 
/**
 * Todos os contatos e o status de cada um.
 */
contatos: Array<ContatoLead>, 
/**
 * O que o Google Maps disse.
 */
maps: InfoMaps | null, 
/**
 * Avisos.
 */
avisos: Array<string>, 
/**
 * Quando foi validado.
 */
validado_em: string | null, };

export type ValidacaoPublica = { 
/**
 * "…abcd", para o engenheiro reconhecer a chave salva
 */
chave_final: string | null, 
/**
 * Há chave do Portal da Transparência salva (fase 24, F24-R01).
 */
tem_transparencia: boolean, 
/**
 * Chave da API do Google (Places API New). Vazio = valida sem o Maps.
 */
maps_chave: string, 
/**
 * Endereço da API (trocado só em testes).
 */
maps_url: string, 
/**
 * Consultas ao Maps por mês (o Google dá 1.000 grátis por mês nesta faixa).
 */
maps_limite_mes: number, 
/**
 * Consulta o Maps sozinho para os leads que passam da nota mínima.
 */
maps_automatico: boolean, 
/**
 * Telefone/e-mail em mais empresas que isto = provável contador ou escritório.
 */
limite_compartilhado: number, 
/**
 * Confere se o domínio do e-mail recebe e-mail (registro MX).
 */
verificar_email_dominio: boolean, 
/**
 * Serviço de DNS por HTTPS usado para o MX.
 */
dns_url: string, 
/**
 * A chave gratuita do Portal da Transparência (fase 24, F24-R01): os contratos federais no Raio-X.
 * Vazio = o Raio-X pula essa fonte. Como a do Google: em branco mantém, "-" apaga, não vai para a tela.
 */
transparencia_chave: string, };

export type ValidacaoStatus = Record<symbol, never>;

export type ValidacaoTestarMaps = { 
/**
 * chave ainda não salva; vazio usa a salva
 */
chave?: string | null, 
/**
 * o que procurar; vazio procura o próprio escritório
 */
consulta?: string | null, };

export type ValidacaoTestarTransparencia = { 
/**
 * chave ainda não salva; vazio usa a salva
 */
chave?: string | null, };

export type VendasCanais = { 
/**
 * quantos dias para trás (padrão 90)
 */
dias?: number | null, };

export type VendasTaxas = Record<symbol, never>;

export type Verba = "tem" | "precisa_aprovar" | "nao_tem" | "nao_sabe";

/** Cada comando tipado: o que a tela manda e o que volta. */
export interface Comandos {
  agenda_hoje: { entrada: AgendaHojeConsultar; saida: AgendaHoje };
  agenda_varrer: { entrada: AgendaVarrer; saida: ResultadoVarredura };
  assistente_executar: { entrada: AssistenteExecutar; saida: ExecucaoPrumo };
  assistente_passo: { entrada: AssistentePasso; saida: PassoPrumo };
  atividade_arquivar: { entrada: AtividadeArquivar; saida: null };
  atividade_concluir: { entrada: AtividadeConcluir; saida: Atividade };
  atividade_listar: { entrada: AtividadeListar; saida: Array<Atividade> };
  atividade_registrar: { entrada: AtividadeRegistrar; saida: Atividade };
  atualizacao_baixar: { entrada: AtualizacaoBaixar; saida: StatusAtualizacao };
  atualizacao_instalar: { entrada: AtualizacaoInstalar; saida: InstalacaoIniciada };
  atualizacao_status: { entrada: AtualizacaoStatus; saida: StatusAtualizacao };
  atualizacao_verificar: { entrada: AtualizacaoVerificar; saida: StatusAtualizacao };
  bases_cancelar: { entrada: BasesCancelar; saida: StatusBasesPublicas };
  bases_importar: { entrada: BasesImportar; saida: StatusBasesPublicas };
  bases_sancoes: { entrada: BasesSancoes; saida: Array<string> };
  bases_setores: { entrada: BasesSetores; saida: PainelSetores };
  bases_status: { entrada: BasesStatus; saida: StatusBasesPublicas };
  busca_global: { entrada: BuscaGlobal; saida: Array<ResultadoBusca> };
  campanha_arquivar: { entrada: CampanhaArquivar; saida: Feito };
  campanha_atualizar_leads: { entrada: CampanhaAtualizarLeads; saida: LeadsNovos };
  campanha_base_exportar: { entrada: CampanhaBaseExportar; saida: BaseExportada };
  campanha_base_listar: { entrada: CampanhaBaseListar; saida: ListaDaBase };
  campanha_cadencia_salvar: { entrada: CampanhaCadenciaSalvar; saida: Campanha };
  campanha_campos_modelo: { entrada: CampanhaCamposModelo; saida: Array<CampoDeTexto> };
  campanha_contar: { entrada: CampanhaContar; saida: ContagemCampanha };
  campanha_criar: { entrada: CampanhaCriar; saida: Campanha };
  campanha_editar: { entrada: CampanhaEditar; saida: Campanha };
  campanha_erros: { entrada: CampanhaErros; saida: Array<GrupoDeErro> };
  campanha_exportar: { entrada: CampanhaExportar; saida: ListaExportada };
  campanha_faixas_capital: { entrada: CampanhaFaixasCapital; saida: Array<Faixa> };
  campanha_faixas_capital_salvar: { entrada: CampanhaFaixasCapitalSalvar; saida: Array<Faixa> };
  campanha_leads: { entrada: CampanhaLeads; saida: PaginaLeads };
  campanha_listar: { entrada: CampanhaListar; saida: Array<Campanha> };
  campanha_lote: { entrada: CampanhaLote; saida: ResultadoDoLote };
  campanha_persona: { entrada: CampanhaPersona; saida: Campanha };
  campanha_status: { entrada: CampanhaStatus; saida: Campanha };
  campanha_validar: { entrada: CampanhaValidar; saida: Progresso };
  campanha_validar_cancelar: { entrada: CampanhaValidarCancelar; saida: Progresso };
  campanha_validar_status: { entrada: CampanhaValidarStatus; saida: Progresso };
  campanha_ver: { entrada: CampanhaDetalhar; saida: Campanha };
  carteira_arquivar: { entrada: CarteiraArquivar; saida: Feito };
  carteira_avaliar: { entrada: CarteiraAvaliar; saida: ItemCarteira };
  carteira_editar: { entrada: CarteiraEditar; saida: ItemCarteira };
  carteira_entregar: { entrada: CarteiraEntregar; saida: ResultadoCarteira };
  carteira_indicacao: { entrada: CarteiraIndicacao; saida: ResultadoCarteira };
  carteira_listar: { entrada: CarteiraListar; saida: Array<ItemCarteira> };
  carteira_nao_renova: { entrada: CarteiraNaoRenova; saida: ResultadoCarteira };
  carteira_ofertas: { entrada: CarteiraOfertas; saida: Array<OfertaRelacionada> };
  carteira_painel: { entrada: CarteiraPainel; saida: PainelCarteira };
  carteira_reabrir: { entrada: CarteiraReabrir; saida: ItemCarteira };
  carteira_renovar: { entrada: CarteiraRenovar; saida: ResultadoCarteira };
  catalogo_conferencia: { entrada: CatalogoConferencia; saida: ConferenciaCatalogo };
  catalogo_juntar: { entrada: CatalogoJuntar; saida: ConferenciaCatalogo };
  cnae_buscar: { entrada: CnaeBuscar; saida: Array<Cnae> };
  cnpj_consultar: { entrada: CnpjConsultar; saida: ConsultaCnpj };
  contato_arquivar: { entrada: ContatoArquivar; saida: null };
  contato_salvar: { entrada: ContatoSalvar; saida: Contato };
  correcao_esquecer: { entrada: CorrecaoEsquecer; saida: Feito };
  correcao_listar: { entrada: CorrecaoListar; saida: Array<Correcao> };
  edital_busca: { entrada: EditalBusca; saida: Progresso };
  edital_buscar: { entrada: EditalBuscar; saida: Progresso };
  edital_config_salvar: { entrada: EditalConfigSalvar; saida: ConfigEditais };
  edital_descartar: { entrada: EditalDescartar; saida: Feito };
  edital_interesse: { entrada: EditalInteresse; saida: Oportunidade };
  edital_painel: { entrada: EditalPainel; saida: PainelEditais };
  edital_reabrir: { entrada: EditalReabrir; saida: Feito };
  email_cancelar: { entrada: EmailCancelar; saida: Envio };
  email_enfileirar_campanha: { entrada: EmailEnfileirarCampanha; saida: ResultadoLote };
  email_enfileirar_lead: { entrada: EmailEnfileirarLead; saida: Envio };
  email_enviar: { entrada: EmailEnviar; saida: Envio };
  email_envios: { entrada: EmailEnvios; saida: Array<Envio> };
  email_ler_agora: { entrada: EmailLerAgora; saida: ResultadoLeitura };
  email_reenviar: { entrada: EmailReenviar; saida: Envio };
  email_resposta_confirmar: { entrada: EmailRespostaConfirmar; saida: Feito };
  email_respostas: { entrada: EmailRespostas; saida: Array<Resposta> };
  email_status: { entrada: EmailStatus; saida: StatusEmail };
  email_testar: { entrada: EmailTestar; saida: TesteEmail };
  empresa_arquivar: { entrada: EmpresaArquivar; saida: Empresa };
  empresa_criar: { entrada: EmpresaCriar; saida: Empresa };
  empresa_editar: { entrada: EmpresaEditar; saida: Empresa };
  empresa_ficha: { entrada: EmpresaFicha; saida: FichaEmpresa };
  empresa_listar: { entrada: EmpresaListar; saida: Array<EmpresaLista> };
  empresa_ver: { entrada: EmpresaVer; saida: Empresa };
  entrada_arquivar: { entrada: EntradaArquivar; saida: Feito };
  entrada_converter: { entrada: EntradaConverter; saida: Oportunidade };
  entrada_custo_salvar: { entrada: EntradaCustoSalvar; saida: Array<CustoCanal> };
  entrada_descartar: { entrada: EntradaDescartar; saida: ResultadoEntradas };
  entrada_listar: { entrada: EntradaListar; saida: Array<Entrada> };
  entrada_painel: { entrada: EntradaPainel; saida: PainelEntradas };
  entrada_reabrir: { entrada: EntradaReabrir; saida: Entrada };
  entrada_registrar: { entrada: EntradaRegistrar; saida: Entrada | null };
  entrada_responder: { entrada: EntradaResponder; saida: ResultadoEntradas };
  erp_abrir: { entrada: ErpAbrir; saida: null };
  erp_contratos: { entrada: ErpContratos; saida: Array<ContratoDoErp> };
  erp_orcamento: { entrada: ErpOrcamento; saida: OrcamentoDoErp | null };
  escritorio_salvar: { entrada: EscritorioSalvar; saida: Escritorio };
  escritorio_ver: { entrada: EscritorioVer; saida: Escritorio };
  evidencia_adicionar: { entrada: EvidenciaAdicionar; saida: Hipotese };
  evidencia_remover: { entrada: EvidenciaRemover; saida: Hipotese };
  exigencia_arquivar: { entrada: ExigenciaArquivar; saida: null };
  exigencia_listar: { entrada: ExigenciaListar; saida: Array<ExigenciaCnae> };
  exigencia_salvar: { entrada: ExigenciaSalvar; saida: ExigenciaCnae };
  feriado_listar: { entrada: FeriadoListar; saida: Feriados };
  feriado_remover: { entrada: FeriadoRemover; saida: Feito };
  feriado_salvar: { entrada: FeriadoSalvar; saida: Feito };
  fila_ligar: { entrada: FilaLigar; saida: EstadoFila };
  fila_pausar: { entrada: FilaPausar; saida: EstadoFila };
  fila_status: { entrada: FilaStatus; saida: StatusFila };
  funil: { entrada: Funil; saida: Array<ColunaFunil> };
  hipotese_aceitar: { entrada: HipoteseAceitar; saida: Feito };
  hipotese_arquivar: { entrada: HipoteseArquivar; saida: Feito };
  hipotese_medir: { entrada: HipoteseMedir; saida: Hipotese };
  hipotese_salvar: { entrada: HipoteseSalvar; saida: Hipotese };
  hipotese_situacao: { entrada: HipoteseSituacao; saida: Hipotese };
  hipotese_ver: { entrada: HipoteseVer; saida: Hipotese };
  ia_cancelar: { entrada: IaCancelar; saida: StatusIa };
  ia_desligar: { entrada: IaDesligar; saida: StatusIa };
  ia_hf_adicionar: { entrada: IaHfAdicionar; saida: StatusIa };
  ia_hf_arquivos: { entrada: IaHfArquivos; saida: Array<ArquivoHf> };
  ia_hf_buscar: { entrada: IaHfBuscar; saida: Array<RepoHf> };
  ia_instalar: { entrada: IaInstalar; saida: StatusIa };
  ia_status: { entrada: IaStatus; saida: StatusIa };
  ia_testar: { entrada: IaTestar; saida: TesteIa };
  ia_usar_de_outro: { entrada: IaUsarDeOutro; saida: StatusIa };
  importar_empresas: { entrada: ImportarEmpresas; saida: ResultadoImportacao };
  integracao_nova_chave: { entrada: IntegracaoNovaChave; saida: IntegracaoTela };
  integracao_orcar: { entrada: IntegracaoOrcar; saida: null };
  integracao_refazer: { entrada: IntegracaoRefazer; saida: AvisoRecebido };
  integracao_salvar: { entrada: IntegracaoSalvar; saida: IntegracaoTela };
  integracao_ver: { entrada: IntegracaoVer; saida: IntegracaoTela };
  lead_aprovar: { entrada: LeadAprovar; saida: Lead };
  lead_contato_adicionar: { entrada: LeadContatoAdicionar; saida: Validacao };
  lead_contato_marcar: { entrada: LeadContatoMarcar; saida: Validacao };
  lead_converter: { entrada: LeadConverter; saida: Conversao };
  lead_descartar: { entrada: LeadDescartar; saida: Lead };
  lead_editar_pesquisa: { entrada: LeadEditarPesquisa; saida: Lead };
  lead_gerar_mensagens: { entrada: LeadGerarMensagens; saida: Lead };
  lead_mensagem_salvar: { entrada: LeadMensagemSalvar; saida: Array<Mensagem> };
  lead_registrar_contato: { entrada: LeadRegistrarContato; saida: Lead };
  lead_reprocessar: { entrada: LeadReprocessar; saida: Lead };
  lead_roteiro: { entrada: LeadRoteiro; saida: RoteiroLigacao };
  lead_validacao: { entrada: LeadValidacao; saida: Validacao };
  lead_validar: { entrada: LeadValidar; saida: Validacao };
  lead_ver: { entrada: LeadDetalhar; saida: LeadVer };
  manual_vendas_salvar: { entrada: ManualVendasSalvar; saida: ManualVendas };
  manual_vendas_ver: { entrada: ManualVendasVer; saida: ManualVendas };
  mapa_clientes: { entrada: MapaClientes; saida: Mapa };
  mapa_localizar: { entrada: MapaLocalizar; saida: LocalizadosCrm };
  mensagem_modelo_restaurar: { entrada: MensagemModeloRestaurar; saida: Feito };
  mensagem_modelo_salvar: { entrada: MensagemModeloSalvar; saida: Feito };
  mensagem_modelos: { entrada: MensagemModelos; saida: ModelosMensagem };
  mercado: { entrada: Mercado; saida: Array<ItemMercado> };
  mercado_sugerir: { entrada: MercadoSugerir; saida: Progresso };
  mercado_sugerir_cancelar: { entrada: MercadoSugerirCancelar; saida: Progresso };
  mercado_sugerir_status: { entrada: MercadoSugerirStatus; saida: Progresso };
  meta_definir: { entrada: MetaDefinir; saida: MetaMes };
  meta_ver: { entrada: MetaVer; saida: MetaMes };
  motivo_arquivar: { entrada: MotivoArquivar; saida: Feito };
  motivo_listar: { entrada: MotivoListar; saida: Array<Motivo> };
  motivo_salvar: { entrada: MotivoSalvar; saida: Motivo };
  municipio_buscar: { entrada: MunicipioBuscar; saida: Array<Municipio> };
  obra_cno_atualizar: { entrada: ObraCnoAtualizar; saida: Progresso };
  obra_cno_config_salvar: { entrada: ObraCnoConfigSalvar; saida: ConfigObrasCno };
  obra_cno_descartar: { entrada: ObraCnoDescartar; saida: number };
  obra_cno_empresa: { entrada: ObraCnoEmpresa; saida: number };
  obra_cno_estado: { entrada: ObraCnoEstado; saida: Progresso };
  obra_cno_interesse: { entrada: ObraCnoInteresse; saida: Oportunidade };
  obra_cno_painel: { entrada: ObraCnoPainel; saida: PainelObrasCno };
  obra_cno_parar: { entrada: ObraCnoParar; saida: Progresso };
  obra_cno_raio_x: { entrada: ObraCnoRaioX; saida: RaioXGravado | null };
  obra_cno_reabrir: { entrada: ObraCnoReabrir; saida: null };
  oportunidade_arquivar: { entrada: OportunidadeArquivar; saida: null };
  oportunidade_criar: { entrada: OportunidadeCriar; saida: Oportunidade };
  oportunidade_editar: { entrada: OportunidadeEditar; saida: Oportunidade };
  oportunidade_listar: { entrada: OportunidadeListar; saida: Array<Oportunidade> };
  oportunidade_mover: { entrada: OportunidadeMover; saida: Oportunidade };
  oportunidade_perder: { entrada: OportunidadePerder; saida: Oportunidade };
  oportunidade_reabrir: { entrada: OportunidadeReabrir; saida: Oportunidade };
  oportunidade_ver: { entrada: OportunidadeVer; saida: Oportunidade };
  painel_hoje: { entrada: PainelHojeConsultar; saida: PainelHoje };
  parceiro_arquivar: { entrada: ParceiroArquivar; saida: Feito };
  parceiro_listar: { entrada: ParceiroListar; saida: Array<Parceiro> };
  parceiro_salvar: { entrada: ParceiroSalvar; saida: Parceiro };
  persona_arquivar: { entrada: PersonaArquivar; saida: Feito };
  persona_listar: { entrada: PersonaListar; saida: Array<Persona> };
  persona_salvar: { entrada: PersonaSalvar; saida: Persona };
  piloto_decidir: { entrada: PilotoDecidir; saida: ResultadoDecisao };
  piloto_ver: { entrada: PilotoVer; saida: Piloto };
  previsao: { entrada: Previsao; saida: Array<JanelaPrevisao> };
  primeira_abertura_marcar: { entrada: PrimeiraAberturaMarcar; saida: ConfigPrimeiraAbertura };
  primeira_abertura_ver: { entrada: PrimeiraAberturaVer; saida: ConfigPrimeiraAbertura };
  proposta_aceitar: { entrada: PropostaAceitar; saida: PropostaCompleta };
  proposta_aplicar_modelo: { entrada: PropostaAplicarModelo; saida: PropostaCompleta };
  proposta_composicao: { entrada: PropostaComposicao; saida: PropostaCompleta };
  proposta_criar: { entrada: PropostaCriar; saida: PropostaCompleta };
  proposta_demanda: { entrada: PropostaDemanda; saida: PropostaCompleta };
  proposta_editar: { entrada: PropostaEditar; saida: PropostaCompleta };
  proposta_enviar: { entrada: PropostaEnviar; saida: PropostaCompleta };
  proposta_html: { entrada: PropostaHtml; saida: Html };
  proposta_inicio_salvar: { entrada: PropostaInicioSalvar; saida: PropostaCompleta };
  proposta_item_remover: { entrada: PropostaItemRemover; saida: PropostaCompleta };
  proposta_item_salvar: { entrada: PropostaItemSalvar; saida: PropostaCompleta };
  proposta_listar: { entrada: PropostaListar; saida: Array<Proposta> };
  proposta_modelo_arquivar: { entrada: PropostaModeloArquivar; saida: Array<ModeloProposta> };
  proposta_modelo_salvar: { entrada: PropostaModeloSalvar; saida: Array<ModeloProposta> };
  proposta_modelos: { entrada: PropostaModelos; saida: Array<ModeloProposta> };
  proposta_opcoes_dos_pacotes: { entrada: PropostaOpcoesDosPacotes; saida: PropostaCompleta };
  proposta_recusar: { entrada: PropostaRecusar; saida: PropostaCompleta };
  proposta_revisar: { entrada: PropostaRevisar; saida: PropostaCompleta };
  proposta_salvar_modelo: { entrada: PropostaSalvarModelo; saida: Array<ModeloProposta> };
  proposta_ver: { entrada: PropostaVer; saida: PropostaCompleta };
  qualificacao_objecao: { entrada: QualificacaoObjecao; saida: FichaQualificacao };
  qualificacao_salvar: { entrada: QualificacaoSalvar; saida: FichaQualificacao };
  qualificacao_ver: { entrada: QualificacaoVer; saida: FichaQualificacao };
  radar_aceitar: { entrada: RadarAceitar; saida: SugestaoRadar };
  radar_atualizar: { entrada: RadarAtualizar; saida: ResumoRadar };
  radar_configuracao: { entrada: RadarConfiguracao; saida: ConfiguracaoRadar };
  radar_descartar: { entrada: RadarDescartar; saida: SugestaoRadar };
  radar_fonte_arquivar: { entrada: RadarFonteArquivar; saida: Array<FonteRadar> };
  radar_fonte_salvar: { entrada: RadarFonteSalvar; saida: Array<FonteRadar> };
  radar_listar: { entrada: RadarListar; saida: Array<SugestaoRadar> };
  radar_noticias: { entrada: RadarNoticias; saida: Array<NoticiaRadar> };
  radar_ver: { entrada: RadarVer; saida: SugestaoRadar };
  raio_x_empresa: { entrada: RaioXEmpresa; saida: RaioXDaEmpresa };
  raio_x_empresa_gerar: { entrada: RaioXEmpresaGerar; saida: RaioXDaEmpresa };
  raio_x_lead: { entrada: RaioXLead; saida: RaioXGravado | null };
  raio_x_lead_gerar: { entrada: RaioXLeadGerar; saida: RaioXGravado | null };
  raio_x_temas: { entrada: RaioXTemas; saida: Array<TemaRaioX> };
  receita_cancelar: { entrada: ReceitaCancelar; saida: StatusReceita };
  receita_importar: { entrada: ReceitaImportar; saida: StatusReceita };
  receita_municipios: { entrada: ReceitaMunicipios; saida: Array<MunicipioReceita> };
  receita_nomes: { entrada: ReceitaNomes; saida: NomesReceita };
  receita_previa: { entrada: ReceitaPrevia; saida: Previa };
  receita_remover: { entrada: ReceitaRemover; saida: Removidos };
  receita_status: { entrada: ReceitaStatus; saida: StatusReceita };
  redes_entrar: { entrada: RedesEntrar; saida: Feito };
  revisao_comercial: { entrada: RevisaoComercial; saida: Revisao };
  segmento_arquivar: { entrada: SegmentoArquivar; saida: Feito };
  segmento_listar: { entrada: SegmentoListar; saida: Array<Segmento> };
  segmento_salvar: { entrada: SegmentoSalvar; saida: Segmento };
  segmento_tamanho: { entrada: SegmentoTamanho; saida: ContagemCampanha };
  segmento_ver: { entrada: SegmentoVer; saida: Segmento };
  servico_arquivar: { entrada: ServicoArquivar; saida: null };
  servico_listar: { entrada: ServicoListar; saida: Array<Servico> };
  servico_salvar: { entrada: ServicoSalvar; saida: Servico };
  setor_arquivar: { entrada: SetorArquivar; saida: Setor };
  setor_listar: { entrada: SetorListar; saida: Array<Setor> };
  setor_salvar: { entrada: SetorSalvar; saida: Setor };
  setor_tamanho: { entrada: SetorTamanho; saida: TamanhoSetor };
  setor_ver: { entrada: SetorVer; saida: Setor };
  sistema_abrir: { entrada: SistemaAbrir; saida: Feito };
  sistema_abrir_pasta: { entrada: SistemaAbrirPasta; saida: Feito };
  sistema_backup: { entrada: SistemaBackup; saida: ArquivoGerado };
  sistema_backups: { entrada: SistemaBackups; saida: Backups };
  sistema_configurar: { entrada: SistemaConfigurar; saida: StatusSistema };
  sistema_diagnostico: { entrada: SistemaDiagnostico; saida: ArquivoGerado };
  sistema_iniciar: { entrada: SistemaIniciar; saida: StatusSistema };
  sistema_ligado: { entrada: SistemaLigado; saida: Array<FuncaoLigada> };
  sistema_preferencias: { entrada: SistemaPreferencias; saida: Preferencias };
  sistema_preferencias_salvar: { entrada: SistemaPreferenciasSalvar; saida: Preferencias };
  sistema_relatorio: { entrada: SistemaRelatorio; saida: SituacaoRelatorio };
  sistema_relatorio_gerar: { entrada: SistemaRelatorioGerar; saida: SituacaoRelatorio };
  sistema_status: { entrada: SistemaStatus; saida: StatusSistema };
  sistema_supervisor: { entrada: SistemaSupervisor; saida: SituacaoSupervisor };
  tarefa_adiar: { entrada: TarefaAdiar; saida: Tarefa };
  tarefa_concluir: { entrada: TarefaConcluir; saida: Tarefa };
  tarefa_criar: { entrada: TarefaCriar; saida: Tarefa };
  tarefa_descartar: { entrada: TarefaDescartar; saida: Tarefa };
  tarefa_editar: { entrada: TarefaEditar; saida: Tarefa };
  tarefa_listar: { entrada: TarefaListar; saida: Array<Tarefa> };
  tarefa_rascunho: { entrada: TarefaRascunho; saida: Rascunho };
  tarefa_ver: { entrada: TarefaVer; saida: Tarefa };
  uso_historico: { entrada: UsoHistorico; saida: HistoricoUso };
  uso_responder: { entrada: UsoResponder; saida: RespostaUso };
  validacao_status: { entrada: ValidacaoStatus; saida: StatusValidacao };
  validacao_testar_maps: { entrada: ValidacaoTestarMaps; saida: TesteMaps };
  validacao_testar_transparencia: { entrada: ValidacaoTestarTransparencia; saida: string };
  vendas_canais: { entrada: VendasCanais; saida: Array<NumerosCanalVenda> };
  vendas_taxas: { entrada: VendasTaxas; saida: Taxas };
}
