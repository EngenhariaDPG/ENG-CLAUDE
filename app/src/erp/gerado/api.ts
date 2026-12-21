// Gerado de `eng-erp-nucleo` (comandos tipados, ADR 0022). NÃO EDITE À MÃO:
// ENG_GERAR_TIPOS=1 cargo test -p eng-erp-nucleo tipos_das_telas_em_dia

export type Acao = { 
/**
 * Nome da ferramenta.
 */
ferramenta: string, 
/**
 * Argumentos.
 */
args: { [key in string]: JsonValue }, };

export type Aceite = { 
/**
 * Qual opção (a posição na lista, a partir de 0).
 */
opcao: number, 
/**
 * Quem aceitou pelo cliente.
 */
por: string, 
/**
 * Quando (vazio = hoje).
 */
em: string | null, 
/**
 * Por onde.
 */
canal: CanalAceite, 
/**
 * Nº do pedido de compra ou outra referência.
 */
referencia: string | null, 
/**
 * Observação.
 */
obs: string | null, 
/**
 * O preço da opção aceita (gravado no aceite; não vem da tela).
 */
valor: string | null, };

export type Aditivo = { 
/**
 * O que foi combinado e por quê (vai no termo aditivo).
 */
descricao: string, 
/**
 * Quando foi combinado (vazio = hoje).
 */
data: string | null, 
/**
 * A partir de quando vale o valor novo (vazio = hoje).
 */
a_partir_de: string | null, 
/**
 * Recorrente: o valor novo de cada período.
 */
novo_valor_periodo: string | null, 
/**
 * Um valor a mais, cobrado numa parcela própria (serviço extra).
 */
valor_adicional: string | null, 
/**
 * O vencimento dessa parcela (vazio = sem data ainda).
 */
vencimento_adicional: string | null, 
/**
 * O fim novo da vigência (mais tarde gera parcelas; mais cedo cancela as que sobram).
 */
novo_fim: string | null, 
/**
 * O escopo novo, inteiro (vazio = não muda).
 */
itens: Array<ItemContrato> | null, };

export type Agrupar = "cliente" | "obra" | "equipamento" | "mes";

export type Ajustes = { 
/**
 * Quantos dias antes o Hoje e o sininho avisam (7 por padrão).
 */
aviso_dias: number, 
/**
 * O título do relatório.
 */
relatorio_titulo: string, 
/**
 * O texto do rodapé do relatório.
 */
relatorio_rodape: string | null, 
/**
 * O logotipo do relatório no cofre de arquivos.
 */
relatorio_logo: string | null, };

export type Alinhamento = "esquerda" | "centro" | "direita" | "espalhado";

export type AlteracaoGravada = { 
/**
 * Id.
 */
id: number, 
/**
 * `aditivo`, `reajuste` ou `renovacao`.
 */
tipo: string, 
/**
 * Número dentro do tipo (Aditivo nº 2).
 */
numero: number, 
/**
 * Quando foi combinado.
 */
data: string, 
/**
 * A partir de quando vale.
 */
a_partir_de: string, 
/**
 * O que mudou e por quê.
 */
descricao: string, 
/**
 * O pedido como foi feito.
 */
dados: unknown, 
/**
 * O contrato antes.
 */
antes: unknown, 
/**
 * O contrato depois.
 */
depois: unknown, };

export type AlvoDocumento = "empresa" | "parceiro" | "contrato" | "os" | "orcamento" | "projeto" | "equipamento";

export type Apontamento = { 
/**
 * O dia (vazio = o da execução).
 */
data: string | null, 
/**
 * Quem trabalhou.
 */
quem: string, 
/**
 * O custo da hora usado (cadastro); o valor fica congelado em `valor_hora`.
 */
custo_hora_id: number | null, 
/**
 * Quantas horas.
 */
horas: string, 
/**
 * O valor da hora no dia em que foi apontado (custo interno; não sai no relatório).
 */
valor_hora: string | null, 
/**
 * O que fez.
 */
descricao: string | null, };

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

export type ArquivoDoCelular = { 
/**
 * O tipo do documento ("art", "manual", "livro", "foto" ou um nome escrito).
 */
tipo: string, 
/**
 * O título.
 */
titulo: string, 
/**
 * O nome original do arquivo.
 */
nome_arquivo: string, 
/**
 * O SHA-256 no cofre.
 */
sha256: string, 
/**
 * A extensão no cofre.
 */
extensao: string, };

export type ArquivoNoCampo = { 
/**
 * O equipamento.
 */
equipamento_id: number, 
/**
 * O documento.
 */
documento_id: number, 
/**
 * A revisão (o celular baixa por ela).
 */
revisao_id: number, 
/**
 * O tipo ("art", "manual", "livro" ou o nome escrito).
 */
tipo: string, 
/**
 * O título.
 */
titulo: string, 
/**
 * O nome do arquivo.
 */
nome_arquivo: string, 
/**
 * O tamanho em bytes.
 */
tamanho: number, };

export type ArquivoNovo = { 
/**
 * O caminho no computador (programa instalado).
 */
caminho?: string | null, 
/**
 * O nome do arquivo (com `conteudo`).
 */
nome?: string | null, 
/**
 * O conteúdo em base64 (com ou sem o prefixo `data:`).
 */
conteudo?: string | null, 
/**
 * O que mudou nesta revisão.
 */
observacao?: string | null, };

export type ArquivoSinapi = { 
/**
 * O caminho no computador.
 */
caminho?: string | null, 
/**
 * O nome do arquivo (com `conteudo`).
 */
nome?: string | null, 
/**
 * O conteúdo em base64 (com ou sem o prefixo `data:`).
 */
conteudo?: string | null, };

export type AssinaturaInspecao = { 
/**
 * O papel pedido pelo modelo ("Responsável na obra", "Responsável técnico").
 */
papel: string, 
/**
 * Quem assinou.
 */
nome: string, 
/**
 * O cargo ou o registro ("Mestre de obras", "CREA-MG 000000").
 */
cargo?: string | null, 
/**
 * O desenho (PNG).
 */
imagem: FotoInspecao, };

export type AssinaturaPedida = { 
/**
 * O papel ("Responsável técnico", "Responsável na obra").
 */
papel: string, 
/**
 * Sem ela a inspeção não conclui.
 */
obrigatoria: boolean, };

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

export type AtoJf = { 
/**
 * O dia da publicação.
 */
data?: string | null, 
/**
 * O tipo ("Extrato de Contrato", "Pregão Eletrônico/ Pregão Presencial"...).
 */
tipo: string, 
/**
 * O começo do texto do ato.
 */
trecho: string, 
/**
 * O ato completo no site da prefeitura.
 */
url: string, };

export type AuditoriaDe = { 
/**
 * A coisa: `parceiro`, `projeto`, `orcamento`, `contrato`, `os`, `documento` ou `servico`.
 */
entidade: string, 
/**
 * O id dela.
 */
id: number, };

export type AvisoCno = { 
/**
 * A obra.
 */
obra_id: number, 
/**
 * O nome.
 */
nome: string, 
/**
 * O número, como a Receita mostra (00.000.00000/00).
 */
cno: string, 
/**
 * "Paralisada", "Encerrada", "Não encontrado no CNO"…
 */
situacao: string, 
/**
 * Desde quando.
 */
desde?: string | null, 
/**
 * Quantos equipamentos estão nela agora.
 */
equipamentos: number, };

export type Avisos = { 
/**
 * Recorrente perto do fim (dentro do aviso) ou já vencido: hora de renovar.
 */
renovar: boolean, 
/**
 * A vigência (ou o prazo do avulso) já passou.
 */
vencido: boolean, 
/**
 * A data-base do reajuste está perto (dentro do aviso) ou passou.
 */
reajustar: boolean, };

export type BackupFazer = Record<symbol, never>;

export type BackupListar = Record<symbol, never>;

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
 * o backup automático diário está ligado
 */
automatico: boolean, };

export type Bloco = { "bloco": "cabecalho", 
/**
 * A imagem (a origem, como no bloco de imagens); vazio = sem imagem.
 */
imagem?: string | null, 
/**
 * O título (aceita as variáveis).
 */
titulo: string, 
/**
 * A linha de baixo (aceita as variáveis).
 */
subtitulo?: string | null, } | { "bloco": "imagens", 
/**
 * As imagens, da esquerda para a direita.
 */
imagens: Array<ImagemDoBloco>, 
/**
 * Onde ficam na linha.
 */
alinhamento: Alinhamento, } | { "bloco": "titulo", 
/**
 * O texto (aceita as variáveis).
 */
texto: string, 
/**
 * O tamanho da letra.
 */
tamanho: number, 
/**
 * Onde fica na linha.
 */
alinhamento: Alinhamento, } | { "bloco": "dados", 
/**
 * O título do bloco.
 */
titulo?: string | null, 
/**
 * As chaves, na ordem (vazio = todos os dados que a inspeção tem); "campo:ID" = um campo do tipo.
 */
chaves: Array<string>, 
/**
 * Quantas colunas (1 a 3).
 */
colunas: number, } | { "bloco": "checklist", 
/**
 * O título do bloco.
 */
titulo?: string | null, 
/**
 * Agrupa pelas seções do modelo.
 */
por_secao: boolean, 
/**
 * Mostra a referência da norma de cada pergunta.
 */
referencia: boolean, 
/**
 * Mostra a observação de cada pergunta.
 */
observacao: boolean, 
/**
 * Mostra as fotos de cada pergunta logo abaixo dela.
 */
fotos: boolean, 
/**
 * Mostra a contagem no alto ("N conformes · N não conformes").
 */
resumo: boolean, } | { "bloco": "pendencias", 
/**
 * O título do bloco.
 */
titulo?: string | null, } | { "bloco": "resumo_pendencias", 
/**
 * O título do bloco.
 */
titulo?: string | null, } | { "bloco": "fotos", 
/**
 * O título do bloco.
 */
titulo?: string | null, 
/**
 * Quantas por linha (2 a 4).
 */
por_linha: number, } | { "bloco": "texto", 
/**
 * O título do bloco.
 */
titulo?: string | null, 
/**
 * O texto.
 */
texto: string, } | { "bloco": "assinaturas", 
/**
 * O título do bloco.
 */
titulo?: string | null, 
/**
 * Quantas por linha (1 a 3).
 */
colunas: number, } | { "bloco": "conclusao", 
/**
 * O título do bloco.
 */
titulo?: string | null, } | { "bloco": "linha" } | { "bloco": "pagina" };

export type BuscaSinapi = { 
/**
 * O mês de referência dos preços.
 */
mes?: string | null, 
/**
 * Os itens (até 50).
 */
itens: Array<PrecoSinapi>, };

export type Calculo = { 
/**
 * As etapas, na ordem da lista.
 */
etapas: Array<EtapaCalculada>, 
/**
 * Começo do projeto (a primeira etapa).
 */
inicio: string | null, 
/**
 * Fim do projeto (a última etapa).
 */
fim: string | null, 
/**
 * % feito do projeto (pela duração).
 */
percentual: number, 
/**
 * Etapas atrasadas.
 */
atrasadas: number, 
/**
 * Dias do fim do projeto além da linha de base.
 */
desvio: number | null, };

export type Calendario = "uteis" | "corridos";

export type CamadaSatelite = { 
/**
 * `esri`, `mapbox` ou `google`.
 */
fornecedor: string, 
/**
 * O endereço dos pedaços, com `{z}`, `{x}` e `{y}`.
 */
url: string, 
/**
 * O aviso de direitos, no canto do mapa.
 */
atribuicao: string, 
/**
 * O maior zoom que o fornecedor tem.
 */
zoom_maximo: number, 
/**
 * A data da foto quando é o próprio fornecedor que a dá (o Google: só o ano).
 */
data_texto?: string | null, };

export type CampoDados = Record<symbol, never>;

export type CampoMudancaAceitar = { 
/**
 * A mudança.
 */
id: number, 
/**
 * "É o mesmo que": a ficha do ERP que já é a coisa nova (vazio = criar nova).
 */
mesmo_que?: number | null, };

export type CampoMudancaRecusar = { 
/**
 * A mudança.
 */
id: number, };

export type CampoMudancasAceitarTudo = Record<symbol, never>;

export type CampoMudancasListar = { 
/**
 * Também as já aceitas ou recusadas (as 300 mais novas).
 */
todas?: boolean | null, };

export type CampoSalvar = { 
/**
 * Ligado.
 */
ligado: boolean, 
/**
 * A porta (8797 por padrão).
 */
porta: number, 
/**
 * Sorteia uma chave nova.
 */
trocar_chave?: boolean | null, };

export type CampoTipo = { 
/**
 * Identificador do campo dentro do tipo (os valores do equipamento usam ele).
 */
id: string, 
/**
 * O nome na tela.
 */
rotulo: string, 
/**
 * Texto, número, data ou escolha.
 */
tipo: TipoCampo, 
/**
 * As opções (só na escolha).
 */
opcoes: Array<string>, };

export type CampoVer = Record<symbol, never>;

export type CanalAceite = "assinatura" | "whatsapp" | "email" | "verbal" | "pedido_compra" | "outro";

export type Cancelamento = { 
/**
 * O motivo (obrigatório).
 */
motivo: string, 
/**
 * Quando (vazio = hoje).
 */
em: string | null, };

export type ClienteNoCampo = { 
/**
 * Id.
 */
id: number, 
/**
 * O nome (o fantasia, se houver).
 */
nome: string, 
/**
 * O CNPJ (só do cadastro de empresa; o celular não guarda CPF).
 */
cnpj?: string | null, 
/**
 * O telefone.
 */
telefone?: string | null, 
/**
 * O e-mail.
 */
email?: string | null, 
/**
 * A cidade.
 */
cidade?: string | null, 
/**
 * A UF.
 */
uf?: string | null, };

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

export type ComecoInspecao = { 
/**
 * O equipamento, com a obra e o prazo.
 */
equipamento: ResumoEquipamento, 
/**
 * O checklist (o do equipamento ou, na primeira vez, o modelo do tipo).
 */
checklist: Array<ItemChecklistEquipamento>, 
/**
 * As pendências abertas, para o RT responder "corrigido" ou "ainda pendente".
 */
pendencias: Array<Pendencia>, 
/**
 * O modelo de checklist do tipo (F11-R02): o id vai na inspeção e as assinaturas pedidas fecham ela.
 */
modelo?: ModeloNaInspecao | null, };

export type ComplementoLigar = Record<symbol, never>;

export type ComplementoStatus = Record<symbol, never>;

export type ComplementoTela = Record<symbol, never>;

export type Conclusao = { 
/**
 * O dia da execução (vazio = hoje).
 */
executada_em: string | null, 
/**
 * Quem acompanhou ou recebeu pelo cliente (vai na assinatura do relatório).
 */
recebido_por: string | null, 
/**
 * O cargo dessa pessoa.
 */
cargo: string | null, };

export type ConclusaoLaudo = "apto" | "apto_com_restricao" | "inapto";

export type Conexao = { 
/**
 * O endereço.
 */
endereco: string, 
/**
 * Conversando.
 */
ligada: boolean, 
/**
 * Até onde os avisos foram lidos.
 */
ultimo_seq: number, 
/**
 * Quando a carga inicial (clientes e catálogo) foi feita.
 */
carga_feita_em: string | null, 
/**
 * Quando o antigo Eng Gestão foi importado.
 */
legado_importado_em: string | null, 
/**
 * A última conversa que deu certo.
 */
ultima_conversa_em: string | null, 
/**
 * O último erro (vazio se a última conversa deu certo).
 */
ultimo_erro: string | null, 
/**
 * O nome do escritório no Eng CRM.
 */
escritorio: string | null, 
/**
 * A versão do Eng CRM.
 */
versao_crm: string | null, };

export type ConexaoVisivel = { 
/**
 * Servidor do banco.
 */
host: string, 
/**
 * Porta.
 */
porta: number, 
/**
 * Nome do banco.
 */
banco: string, };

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

export type ConfigPrimeiraAbertura = { 
/**
 * O assistente foi feito ou pulado.
 */
feita: boolean, };

export type ConfigSatelite = { 
/**
 * O fornecedor padrão.
 */
fornecedor: string, 
/**
 * Os fornecedores.
 */
fornecedores: Array<FornecedorSatelite>, };

export type ConsultaCnpj = { 
/**
 * O que a Receita respondeu.
 */
receita: DadosReceita, 
/**
 * O cadastro preenchido com esses dados (o usuário confere e salva).
 */
sugestao: DadosParceiro, 
/**
 * Id e nome do cadastro que já tem esse CNPJ, se houver.
 */
ja_cadastrado: [number, string] | null, };

export type Contato = { 
/**
 * Id do contato já gravado; vazio = contato novo.
 */
id: number | null, 
/**
 * Nome (obrigatório).
 */
nome: string, 
/**
 * Cargo ou função (síndico, gerente de manutenção…).
 */
cargo: string | null, 
/**
 * Telefone.
 */
telefone: string | null, 
/**
 * E-mail.
 */
email: string | null, 
/**
 * O contato principal (aparece primeiro; só um por cadastro).
 */
principal: boolean, };

export type ContatoDoCliente = { 
/**
 * O CNPJ, só os 14 números.
 */
cnpj?: string | null, 
/**
 * O telefone.
 */
telefone?: string | null, 
/**
 * O e-mail.
 */
email?: string | null, 
/**
 * A cidade.
 */
cidade?: string | null, 
/**
 * A UF.
 */
uf?: string | null, };

export type ConteudoArquivo = { 
/**
 * O nome original.
 */
nome: string, 
/**
 * O tipo (application/pdf, image/png…).
 */
tipo: string, 
/**
 * O conteúdo em base64.
 */
conteudo: string, };

export type ContratoAditivo = { 
/**
 * Id do contrato.
 */
id: number, 
/**
 * O pedido.
 */
aditivo: Aditivo, };

export type ContratoArquivar = { 
/**
 * Id do contrato.
 */
id: number, };

export type ContratoAtivar = { 
/**
 * Id do contrato.
 */
id: number, };

export type ContratoCompleto = { 
/**
 * Id.
 */
id: number, 
/**
 * Código (CTR-2026-0001).
 */
codigo: string, 
/**
 * Status.
 */
status: StatusContrato, 
/**
 * Os dados.
 */
dados: DadosContrato, 
/**
 * Nome do cliente.
 */
parceiro_nome: string, 
/**
 * Código do orçamento de origem.
 */
orcamento_codigo: string | null, 
/**
 * Quando foi ativado.
 */
ativado_em: string | null, 
/**
 * Como terminou.
 */
encerramento: Encerramento | null, 
/**
 * As parcelas gravadas (vazio no rascunho).
 */
parcelas: Array<Parcela>, 
/**
 * As parcelas que a ativação vai gerar (só no rascunho).
 */
previa: Array<NovaParcela>, 
/**
 * As contas.
 */
totais: TotaisContrato, 
/**
 * O histórico de aditivos, reajustes e renovações.
 */
alteracoes: Array<AlteracaoGravada>, 
/**
 * O que pede atenção.
 */
avisos: Avisos, };

export type ContratoDoOrcamento = { 
/**
 * Id do orçamento aceito.
 */
orcamento_id: number, };

export type ContratoDocumento = { 
/**
 * Id do contrato.
 */
id: number, 
/**
 * Id da alteração, para o termo dela (vazio = o contrato).
 */
alteracao_id?: number | null, };

export type ContratoListar = { 
/**
 * Parte do código, do título ou do cliente.
 */
busca?: string | null, 
/**
 * Só este status (rascunho, ativo, encerrado, cancelado).
 */
status?: string | null, 
/**
 * Só o contrato feito deste orçamento.
 */
orcamento_id?: number | null, };

export type ContratoNovo = Record<symbol, never>;

export type ContratoPainel = Record<symbol, never>;

export type ContratoPrevia = { 
/**
 * Os dados como estão na tela.
 */
dados: DadosContrato, };

export type ContratoReajustar = { 
/**
 * Id do contrato.
 */
id: number, 
/**
 * O pedido.
 */
reajuste: Reajuste, };

export type ContratoRenovar = { 
/**
 * Id do contrato.
 */
id: number, 
/**
 * O pedido.
 */
renovacao: Renovacao, };

export type ContratoResultado = { 
/**
 * O contrato.
 */
id: number, };

export type ContratoSalvar = { 
/**
 * Id; vazio = novo.
 */
id?: number | null, 
/**
 * Os dados.
 */
dados: DadosContrato, };

export type ContratoTerminar = { 
/**
 * Id do contrato.
 */
id: number, 
/**
 * O pedido.
 */
encerramento: Encerramento, };

export type ContratoVer = { 
/**
 * Id do contrato.
 */
id: number, };

export type Conversa = { 
/**
 * Conversou (a integração está ligada).
 */
conversou: boolean, 
/**
 * Clientes e serviços da carga inicial.
 */
carga: number, 
/**
 * Avisos do Eng CRM lidos.
 */
lidos: number, 
/**
 * Avisos novos do ERP postos na fila.
 */
avisos_novos: number, 
/**
 * Avisos do ERP entregues.
 */
enviados: number, 
/**
 * Os avisos do Eng CRM que deram erro aqui.
 */
erros: Array<string>, 
/**
 * O que a v2 fez (catálogo, contratos e dados da empresa; ERP 1.6).
 */
v2: FeitoV2, };

export type CorrecaoEquipamento = { 
/**
 * Como o RT chama o equipamento.
 */
identificacao: string, 
/**
 * Fabricante.
 */
fabricante: string | null, 
/**
 * Modelo.
 */
modelo: string | null, 
/**
 * Número de série.
 */
numero_serie: string | null, 
/**
 * Capacidade.
 */
capacidade: string | null, 
/**
 * Observações.
 */
observacoes: string | null, 
/**
 * O dono novo (fase 15, F15-R04): um cliente do ERP ou um cliente novo do celular; vazio = o mesmo.
 */
cliente?: number | null, };

export type CrmConversar = Record<symbol, never>;

export type CrmEmpresa = Record<symbol, never>;

export type CrmImportarLegado = Record<symbol, never>;

export type CrmPreviaLegado = Record<symbol, never>;

export type CustoHora = { 
/**
 * Id.
 */
id: number, 
/**
 * O valor da hora (calculado na própria).
 */
valor_hora: string, 
/**
 * Os dados editáveis.
 */
dados: DadosCustoHora, 
/**
 * Quando foi arquivado.
 */
arquivado_em: string | null, };

export type CustoHoraArquivar = { 
/**
 * Id.
 */
id: number, 
/**
 * `true` arquiva; `false` volta a ativar.
 */
arquivar: boolean, };

export type CustoHoraListar = { 
/**
 * Incluir os arquivados.
 */
arquivados?: boolean | null, };

export type CustoHoraSalvar = { 
/**
 * Id; vazio = novo.
 */
id?: number | null, 
/**
 * Os dados.
 */
dados: DadosCustoHora, };

export type CustoServico = { 
/**
 * As linhas com o custo de cada uma.
 */
linhas: Array<LinhaCusto>, 
/**
 * Soma das linhas.
 */
total: string, 
/**
 * Soma das horas de trabalho.
 */
horas: string, 
/**
 * (preço base − custo) ÷ preço base, em %; vazio sem preço base.
 */
margem_percentual: string | null, 
/**
 * O que merece atenção (custo da hora arquivado, ART sem taxa, preço abaixo do custo…).
 */
avisos: Array<string>, };

export type DadosCampo = { 
/**
 * Quando o ERP montou (o celular mostra "dados de …").
 */
gerado_em: string, 
/**
 * O nome da empresa do RT (no cabeçalho do relatório).
 */
empresa: string, 
/**
 * O RT.
 */
rt_nome: string | null, 
/**
 * O CREA do RT.
 */
rt_crea: string | null, 
/**
 * Os ajustes (aviso, título, rodapé).
 */
ajustes: Ajustes, 
/**
 * O logotipo do relatório como endereço `data:` (vazio = sem logotipo).
 */
logo: string | null, 
/**
 * Os equipamentos (em obra e fora de obra; os arquivados ficam de fora).
 */
equipamentos: Array<EquipamentoNoCampo>, 
/**
 * Os clientes (o dono de um equipamento novo, F8-R11).
 */
clientes: Array<ClienteNoCampo>, 
/**
 * Os tipos de equipamento em uso.
 */
tipos: Array<TipoNoCampo>, 
/**
 * As obras em uso.
 */
obras: Array<ObraNoCampo>, 
/**
 * Os arquivos dos equipamentos (F8-R14).
 */
arquivos: Array<ArquivoNoCampo>, 
/**
 * O que o ERP fez com as mudanças do celular (F8-R13): o celular apaga as aceitas e as recusadas e
 * continua mostrando as que esperam.
 */
mudancas: Array<SituacaoMudanca>, 
/**
 * Os modelos de checklist que os tipos usam (F11-R05): as assinaturas pedidas e o relatório.
 */
modelos?: Array<ModeloChecklist>, 
/**
 * As imagens da biblioteca que esses modelos usam, como endereço `data:`: (origem "biblioteca:ID", endereço).
 */
imagens?: Array<[string, string]>, 
/**
 * O logo de cada cliente, como endereço `data:`: (cliente, endereço).
 */
logos_clientes?: Array<[number, string]>, 
/**
 * As últimas inspeções de cada equipamento (fase 15, F15-R05).
 */
inspecoes?: Array<InspecaoNoCampo>, 
/**
 * O histórico de cada equipamento: as inspeções e os laudos, com o PDF (fase 16, F16-R01).
 */
historico?: Array<ItemDoHistorico>, 
/**
 * Os laudos dos equipamentos, inteiros (fase 16, F16-R02).
 */
laudos?: Array<LaudoNoCampo>, 
/**
 * Os temas do Denys, para o editor de modelos do celular (fase 16, F16-R03).
 */
temas?: Array<TemaGuardado>, 
/**
 * A biblioteca de imagens (sem o conteúdo: vai em `imagens`), para o editor de modelos (F16-R03).
 */
biblioteca?: Array<ImagemRelatorio>, };

export type DadosConexao = { 
/**
 * O endereço que a tela do Eng CRM mostra (`http://computador:8794`).
 */
endereco: string, 
/**
 * A chave que a tela do Eng CRM mostra.
 */
chave: string, 
/**
 * Conversar (buscar e avisar a cada minuto).
 */
ligada: boolean, };

export type DadosContrato = { 
/**
 * O cliente.
 */
parceiro_id: number, 
/**
 * A pessoa de contato do cliente.
 */
contato_id: number | null, 
/**
 * O orçamento aceito de onde veio.
 */
orcamento_id: number | null, 
/**
 * Título ("PMOC dos aparelhos do bloco B").
 */
titulo: string, 
/**
 * Avulso ou recorrente.
 */
tipo: TipoContrato, 
/**
 * Início da vigência.
 */
inicio: string | null, 
/**
 * Fim da vigência (obrigatório no recorrente; no avulso, o prazo previsto).
 */
fim: string | null, 
/**
 * Recorrente: o valor de cada período.
 */
valor_periodo: string | null, 
/**
 * Recorrente: o período, em meses (1 = mensal, 3 = trimestral…).
 */
periodicidade_meses: number, 
/**
 * Dia do vencimento (31 vira o último dia nos meses curtos).
 */
dia_vencimento: number, 
/**
 * Recorrente: vence no mês seguinte ao do serviço.
 */
vence_mes_seguinte: boolean, 
/**
 * O pagamento do avulso, ou as cobranças únicas do recorrente.
 */
parcelas_avulsas: Array<ParcelaPlano>, 
/**
 * O escopo.
 */
itens: Array<ItemContrato>, 
/**
 * O custo orçado (do orçamento aceito).
 */
custo_previsto: string | null, 
/**
 * Índice do reajuste anual.
 */
indice_reajuste: IndiceReajuste, 
/**
 * A próxima data-base do reajuste (vazia = um ano depois do início).
 */
proximo_reajuste: string | null, 
/**
 * Com quantos dias de antecedência avisar da renovação e do reajuste.
 */
aviso_dias: number, 
/**
 * Retenções na nota.
 */
retencoes: Retencoes, 
/**
 * Cláusulas a mais (entram no documento).
 */
condicoes: string | null, 
/**
 * Observações internas.
 */
observacoes: string | null, };

export type DadosCustoHora = { 
/**
 * Nome ("Engenheiro — eu", "Técnico de refrigeração terceirizado").
 */
nome: string, 
/**
 * Própria ou de terceiro.
 */
tipo: TipoCustoHora, 
/**
 * Só na própria: o custo do mês.
 */
custo_mensal: string | null, 
/**
 * Só na própria: as horas vendáveis do mês.
 */
horas_mes: string | null, 
/**
 * O valor da hora. Na própria é calculado (o que vier é ignorado); na de terceiro, obrigatório.
 */
valor_hora: string | null, 
/**
 * A hora que entra sozinha nos serviços novos (só uma).
 */
padrao: boolean, 
/**
 * Observação (o que entrou na conta, por exemplo).
 */
observacao: string | null, };

export type DadosDocumento = { 
/**
 * O tipo: um dos que vêm no ERP (`art`, `laudo`…) ou o nome escrito ("Boleto"), até 30 letras.
 */
tipo: string, 
/**
 * O título ("ART do PMOC do bloco B", "Laudo NR-13 da caldeira 2").
 */
titulo: string, 
/**
 * O número (da ART, do laudo, da nota…).
 */
numero: string | null, 
/**
 * A data de emissão.
 */
emitido_em: string | null, 
/**
 * Vale até (vazio = não vence).
 */
validade: string | null, 
/**
 * A quem pertence.
 */
alvo: AlvoDocumento, 
/**
 * O id do cliente, contrato, OS ou orçamento (vazio para a empresa).
 */
alvo_id: number | null, 
/**
 * Observações.
 */
observacoes: string | null, };

export type DadosEquipamento = { 
/**
 * O dono: o cliente (a locadora).
 */
parceiro_id: number, 
/**
 * O tipo.
 */
tipo_id: number, 
/**
 * Como o RT chama o equipamento ("Elevador 3").
 */
identificacao: string, 
/**
 * Fabricante.
 */
fabricante: string | null, 
/**
 * Modelo.
 */
modelo: string | null, 
/**
 * Número de série.
 */
numero_serie: string | null, 
/**
 * Capacidade ("1.500 kg", "20 pessoas").
 */
capacidade: string | null, 
/**
 * Os valores dos campos do tipo (id do campo → valor em texto).
 */
campos: { [key in string]: string }, 
/**
 * Observações.
 */
observacoes: string | null, };

export type DadosLaudo = { 
/**
 * A situação do equipamento.
 */
conclusao: ConclusaoLaudo, 
/**
 * O parecer.
 */
parecer: string, 
/**
 * As recomendações, na ordem.
 */
recomendacoes: Array<string>, };

export type DadosModelo = { 
/**
 * O nome ("Betoneira — NR-12").
 */
nome: string, 
/**
 * A norma ou as normas de referência ("NR-12, NR-18").
 */
norma?: string | null, 
/**
 * Para que serve o modelo.
 */
descricao?: string | null, 
/**
 * As perguntas, na ordem (a seção fica em cada pergunta).
 */
itens: Array<ItemChecklistEquipamento>, 
/**
 * As assinaturas pedidas.
 */
assinaturas: Array<AssinaturaPedida>, 
/**
 * O relatório.
 */
relatorio: LayoutRelatorio, 
/**
 * O laudo técnico (fase 12, F12-R02); o modelo antigo ganha o laudo padrão.
 */
laudo: LayoutRelatorio, };

export type DadosNota = { 
/**
 * Quem emitiu (razão social).
 */
emitente: string | null, 
/**
 * CNPJ (ou CPF) de quem emitiu, só os dígitos.
 */
documento: string | null, 
/**
 * Número da nota.
 */
numero: string | null, 
/**
 * Data de emissão.
 */
emissao: string | null, 
/**
 * Vencimento (a primeira duplicata).
 */
vencimento: string | null, 
/**
 * Valor (o líquido, quando a nota diz).
 */
valor: string | null, 
/**
 * O que foi vendido ou prestado (o primeiro item ou a discriminação).
 */
descricao: string | null, 
/**
 * De onde veio: `xml` ou `pdf`.
 */
origem: string, };

export type DadosObra = { 
/**
 * O nome ("Residencial Exemplo, torre B").
 */
nome: string, 
/**
 * Rua e número.
 */
endereco: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * UF.
 */
uf: string | null, 
/**
 * A construtora que alugou o equipamento.
 */
construtora: string | null, 
/**
 * O contato no canteiro.
 */
contato_nome: string | null, 
/**
 * O telefone do contato.
 */
contato_telefone: string | null, 
/**
 * Observações.
 */
observacoes: string | null, 
/**
 * O número do Cadastro Nacional de Obras (CNO) da Receita, 12 algarismos (F9-R01). Com ele, o ERP confere
 * a situação da obra no CNO (F9-R02). Vazio no JSON antigo do celular.
 */
cno?: string | null, 
/**
 * A latitude do ponto do GPS (fase 15, F15-R03), em graus; vazio no JSON antigo.
 */
latitude?: number | null, 
/**
 * A longitude do ponto do GPS, em graus.
 */
longitude?: number | null, 
/**
 * O relatório que vai para a obra traz só a parte dela (F18-R04); sem nada, o relatório completo.
 */
relatorio_so_da_obra?: boolean, };

export type DadosOrcamento = { 
/**
 * O cliente (cadastro de Clientes e fornecedores).
 */
parceiro_id: number, 
/**
 * A pessoa que recebe a proposta (contato do cliente).
 */
contato_id: number | null, 
/**
 * Título ("PMOC dos aparelhos do bloco B").
 */
titulo: string, 
/**
 * Data do orçamento (vazia = hoje).
 */
data: string | null, 
/**
 * Vale por quantos dias.
 */
validade_dias: number, 
/**
 * % de imposto sobre o preço.
 */
impostos_percentual: string, 
/**
 * % de margem desejada sobre o preço (o preço sugerido sai daqui).
 */
margem_percentual: string, 
/**
 * Texto de abertura da proposta.
 */
apresentacao: string | null, 
/**
 * Condições de pagamento.
 */
condicoes_pagamento: string | null, 
/**
 * Prazo de execução.
 */
prazo_execucao: string | null, 
/**
 * Observações.
 */
observacoes: string | null, 
/**
 * As opções (pelo menos uma).
 */
opcoes: Array<OpcaoOrcamento>, };

export type DadosOs = { 
/**
 * O cliente.
 */
parceiro_id: number, 
/**
 * A pessoa de contato.
 */
contato_id: number | null, 
/**
 * O contrato (gerada por ele ou OS a mais dele).
 */
contrato_id: number | null, 
/**
 * O orçamento aceito de onde veio.
 */
orcamento_id: number | null, 
/**
 * Título ("PMOC — nov/2026", "Vazamento na casa de máquinas").
 */
titulo: string, 
/**
 * O que foi pedido.
 */
descricao: string | null, 
/**
 * Quando (vazio = sem agenda ainda).
 */
data_prevista: string | null, 
/**
 * Hora (HH:MM).
 */
hora_prevista: string | null, 
/**
 * Onde (vazio = o endereço do cliente).
 */
local: string | null, 
/**
 * Quem vai (o técnico ou você).
 */
responsavel: string | null, 
/**
 * O checklist.
 */
checklist: Array<Verificacao>, 
/**
 * As horas trabalhadas.
 */
horas: Array<Apontamento>, 
/**
 * Os materiais usados.
 */
materiais: Array<Material>, 
/**
 * As fotos.
 */
fotos: Array<Foto>, 
/**
 * O que foi feito (vai no relatório).
 */
relato: string | null, 
/**
 * Os problemas encontrados.
 */
nao_conformidades: Array<NaoConformidade>, 
/**
 * Quanto cobrar quando concluir (OS avulsa ou do orçamento).
 */
valor_a_faturar: string | null, 
/**
 * Observações internas.
 */
observacoes: string | null, };

export type DadosParceiro = { 
/**
 * Empresa ou pessoa.
 */
tipo_pessoa: TipoPessoa, 
/**
 * CNPJ (empresa) ou CPF (pessoa), só os números (e as letras do CNPJ novo).
 */
documento: string | null, 
/**
 * Razão social ou nome completo (obrigatório).
 */
nome: string, 
/**
 * Nome fantasia.
 */
nome_fantasia: string | null, 
/**
 * É cliente (compra os seus serviços).
 */
cliente: boolean, 
/**
 * É fornecedor (você compra dele).
 */
fornecedor: boolean, 
/**
 * Telefone geral.
 */
telefone: string | null, 
/**
 * E-mail geral.
 */
email: string | null, 
/**
 * Rua, número e complemento.
 */
endereco: string | null, 
/**
 * Bairro.
 */
bairro: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * UF.
 */
uf: string | null, 
/**
 * CEP (só os 8 números).
 */
cep: string | null, 
/**
 * Observações livres.
 */
observacoes: string | null, 
/**
 * Situação na Receita da última consulta (ATIVA, BAIXADA…).
 */
situacao_receita: string | null, 
/**
 * As pessoas de contato.
 */
contatos: Array<Contato>, };

export type DadosProjeto = { 
/**
 * O cliente.
 */
parceiro_id: number, 
/**
 * O título ("Inspeção NR-13 da caldeira 2", "PMOC do bloco B").
 */
titulo: string, 
/**
 * O que é, o escopo.
 */
descricao: string | null, 
/**
 * Quem responde pelo projeto.
 */
responsavel: string | null, 
/**
 * Onde (endereço da obra, unidade do cliente).
 */
local: string | null, 
/**
 * Começo (o cronograma parte daqui; vazio = hoje).
 */
inicio: string | null, 
/**
 * Entrega combinada com o cliente.
 */
entrega_prevista: string | null, 
/**
 * Valor previsto (o orçado), para comparar com o resultado.
 */
valor_previsto: string | null, 
/**
 * Os dias que contam no cronograma.
 */
calendario: Calendario, 
/**
 * Observações.
 */
observacoes: string | null, };

export type DadosPublicos = { 
/**
 * O município da obra.
 */
municipio?: Municipio | null, 
/**
 * A altitude do terreno no ponto, em metros (SRTM 30 m).
 */
altitude_m?: number | null, 
/**
 * O endereço que o OpenStreetMap dá para o ponto.
 */
endereco_osm?: string | null, 
/**
 * O prédio no ponto, com a área do contorno (fase 23, F23-R08).
 */
predio?: Predio | null, 
/**
 * As obras federais em execução na cidade: (total, as primeiras) (fase 23, F23-R01).
 */
obras_federais?: [number, Array<ObraFederal>] | null, 
/**
 * Os diários oficiais que citam o número do CNO: (total, os mais novos) (fase 23, F23-R02).
 */
diarios?: [number, Array<Mencao>] | null, 
/**
 * Os atos do Diário Oficial de Juiz de Fora que citam o número do CNO (fase 24, F24-R07; só obras de JF).
 */
atos_jf?: Array<AtoJf> | null, };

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

export type DadosServico = { 
/**
 * Código curto que você escolhe (PMOC-M); único entre os ativos.
 */
codigo: string | null, 
/**
 * Nome (obrigatório).
 */
nome: string, 
/**
 * Descrição do escopo (vai para a proposta a partir da 0.3).
 */
descricao: string | null, 
/**
 * Categoria livre (HVAC, NR-13, Altura, Içamento…).
 */
categoria: string | null, 
/**
 * Como é cobrado.
 */
unidade: UnidadeServico, 
/**
 * Preço de tabela, sem impostos destacados.
 */
preco_base: string | null, 
/**
 * Precisa de ART.
 */
exige_art: boolean, 
/**
 * O documento entregue vale por N meses (vazio = não vence).
 */
validade_meses: number | null, 
/**
 * Serviço de contrato recorrente.
 */
recorrente: boolean, 
/**
 * De quantos em quantos meses (só no recorrente; 1 = mensal).
 */
periodicidade_meses: number | null, 
/**
 * O checklist da execução.
 */
checklist: Array<ItemChecklist>, 
/**
 * Os documentos que gera ou exige.
 */
documentos: Array<DocumentoServico>, 
/**
 * A composição padrão de custo.
 */
composicao: Array<ItemComposicao>, };

export type DadosTipo = { 
/**
 * O nome ("Elevador cremalheira", "Balancim", "Grua").
 */
nome: string, 
/**
 * Os campos próprios.
 */
campos: Array<CampoTipo>, 
/**
 * O checklist modelo: a primeira inspeção de um equipamento começa por ele.
 */
checklist: Array<ItemChecklistEquipamento>, 
/**
 * A periodicidade padrão dos equipamentos deste tipo.
 */
periodicidade: Periodicidade, 
/**
 * O modelo de checklist (F11-R02): a inspeção nova começa pelas perguntas dele e o relatório sai pelos blocos
 * dele. Vazio = o checklist acima.
 */
modelo_id?: number | null, };

export type Dependencia = { 
/**
 * O id da etapa de que depende.
 */
etapa: number, 
/**
 * Como depende.
 */
tipo: TipoDependencia, 
/**
 * Dias de folga (espera) depois da regra; negativa adianta.
 */
folga: number, };

export type DocumentoAbrir = { 
/**
 * Id da revisão.
 */
revisao_id: number, 
/**
 * Mostrar na pasta em vez de abrir.
 */
pasta?: boolean | null, };

export type DocumentoAnexar = { 
/**
 * O documento; vazio = novo (com `dados`).
 */
id?: number | null, 
/**
 * A ficha do documento novo.
 */
dados?: DadosDocumento | null, 
/**
 * O arquivo.
 */
arquivo: ArquivoNovo, };

export type DocumentoArquivar = { 
/**
 * Id.
 */
id: number, 
/**
 * `true` arquiva; `false` desarquiva.
 */
arquivar: boolean, };

export type DocumentoCompleto = { 
/**
 * O resumo.
 */
resumo: ResumoDocumento, 
/**
 * As revisões, da mais nova (a que vale) para a mais velha.
 */
revisoes: Array<RevisaoDocumento>, };

export type DocumentoConteudo = { 
/**
 * Id da revisão.
 */
revisao_id: number, };

export type DocumentoListar = { 
/**
 * Parte do título, do número, do código, do arquivo ou de quem é.
 */
busca?: string | null, 
/**
 * Um tipo (art, laudo…).
 */
tipo?: string | null, 
/**
 * De quem (empresa, parceiro, contrato, os, orcamento).
 */
alvo?: string | null, 
/**
 * O id de quem.
 */
alvo_id?: number | null, 
/**
 * Tudo do cliente (os dele e os dos seus contratos, OS e orçamentos).
 */
parceiro_id?: number | null, 
/**
 * Tudo do projeto (os dele e os dos seus contratos, OS e orçamentos; 1.2).
 */
projeto_id?: number | null, 
/**
 * `vencido`, `vencendo`, `valido` ou `sem_validade`.
 */
situacao?: string | null, 
/**
 * Só os arquivados.
 */
arquivados?: boolean | null, };

export type DocumentoPainel = Record<symbol, never>;

export type DocumentoPedido = { 
/**
 * O nome como o catálogo diz ("ART", "Laudo NR-13").
 */
nome: string, 
/**
 * `gera` (o serviço entrega) ou `exige` (precisa ter antes).
 */
tipo: string, 
/**
 * O serviço que pede.
 */
servico: string, 
/**
 * O documento anexado que atende, se houver (id).
 */
documento_id: number | null, };

export type DocumentoPendentes = { 
/**
 * Contrato, OS, orçamento ou projeto.
 */
alvo: AlvoDocumento, 
/**
 * O id.
 */
id: number, };

export type DocumentoSalvar = { 
/**
 * Id; vazio = novo.
 */
id?: number | null, 
/**
 * A ficha.
 */
dados: DadosDocumento, };

export type DocumentoServico = { 
/**
 * Nome do documento.
 */
nome: string, 
/**
 * Gera ou exige.
 */
tipo: TipoDocumento, };

export type DocumentoTipos = Record<symbol, never>;

export type DocumentoVer = { 
/**
 * Id.
 */
id: number, };

export type Empresa = { 
/**
 * Razão social (obrigatória para salvar).
 */
razao_social: string, 
/**
 * Nome fantasia.
 */
nome_fantasia: string | null, 
/**
 * CNPJ (só os 14 dígitos).
 */
cnpj: string | null, 
/**
 * Número do registro no CREA (da empresa ou do responsável técnico).
 */
registro_crea: string | null, 
/**
 * Engenheiro responsável técnico (assina propostas e relatórios).
 */
responsavel_tecnico: string | null, 
/**
 * Telefone.
 */
telefone: string | null, 
/**
 * E-mail.
 */
email: string | null, 
/**
 * Endereço (rua, número, bairro).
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
 * Regime tributário.
 */
regime_tributario: RegimeTributario, 
/**
 * Anexo do Simples Nacional ("III" ou "V"); só no regime Simples.
 */
anexo_simples: string | null, 
/**
 * Alíquota do ISS do município, em %.
 */
aliquota_iss: string | null, 
/**
 * Texto do rodapé dos documentos (dados bancários, PIX, observações).
 */
texto_rodape: string | null, 
/**
 * Quanto de imposto sai do preço, em % (a alíquota efetiva que você paga sobre a nota). É a
 * sugestão de cada orçamento novo.
 */
impostos_percentual: string | null, };

export type EmpresaDoCrm = { 
/**
 * O que o CRM tem.
 */
dados: EscritorioV1, 
/**
 * `false` = Eng CRM antigo (antes da 2.40): veio só o nome e o CNPJ.
 */
completo: boolean, };

export type EmpresaSalvar = { 
/**
 * Todos os dados da empresa.
 */
dados: Empresa, };

export type EmpresaVer = Record<symbol, never>;

export type Encerramento = { 
/**
 * Encerrado ou cancelado.
 */
status: StatusContrato, 
/**
 * Por quê.
 */
motivo: MotivoEncerramento, 
/**
 * Detalhes (obrigatório no "outro").
 */
obs: string | null, 
/**
 * A data (vazia = hoje); parcelas que vencem depois dela são canceladas.
 */
em: string | null, };

export type Entrada = { 
/**
 * Id.
 */
id: number, 
/**
 * `venda`, `perda` ou `orcar`.
 */
tipo: string, 
/**
 * A oportunidade no Eng CRM.
 */
oportunidade_id_eng: number, 
/**
 * O código da oportunidade.
 */
oportunidade_codigo: string, 
/**
 * O título.
 */
titulo: string, 
/**
 * O cliente.
 */
cliente: string, 
/**
 * O valor.
 */
valor: string | null, 
/**
 * O que veio (`VendaV1`, `PerdaV1` ou `OportunidadeV1`).
 */
dados: unknown, 
/**
 * Quando chegou (ou mudou).
 */
recebido_em: string, 
/**
 * Quando foi resolvido.
 */
resolvido_em: string | null, 
/**
 * O que virou (`contrato:12`, `os:5`, `orcamento:3`, `descartado`, `ja_orcado`).
 */
resolucao: string | null, 
/**
 * O texto da resolução.
 */
resolucao_texto: string | null, };

export type Envio = { 
/**
 * O orçamento atualizado.
 */
orcamento: OrcamentoCompleto, 
/**
 * A mensagem para o WhatsApp ou o e-mail.
 */
mensagem: string, 
/**
 * Telefone do contato (ou do cliente) para o link do WhatsApp.
 */
telefone: string | null, 
/**
 * E-mail do contato (ou do cliente).
 */
email: string | null, };

export type EquipamentoAjustesSalvar = { 
/**
 * Os ajustes.
 */
dados: Ajustes, };

export type EquipamentoAjustesVer = Record<symbol, never>;

export type EquipamentoArquivar = { 
/**
 * Id.
 */
id: number, 
/**
 * `true` arquiva.
 */
arquivar: boolean, };

export type EquipamentoChecklistParaTipo = { 
/**
 * O equipamento.
 */
id: number, };

export type EquipamentoChecklistSalvar = { 
/**
 * O equipamento.
 */
id: number, 
/**
 * Os itens, na ordem.
 */
itens: Array<ItemChecklistEquipamento>, };

export type EquipamentoCompleto = { 
/**
 * O resumo (com a obra atual e o prazo).
 */
resumo: ResumoEquipamento, 
/**
 * A ficha.
 */
dados: DadosEquipamento, 
/**
 * O tipo, com os campos próprios.
 */
tipo: TipoEquipamento, 
/**
 * O checklist da próxima inspeção.
 */
checklist: Array<ItemChecklistEquipamento>, 
/**
 * O checklist ainda é o modelo do tipo (o RT não montou o dele).
 */
checklist_do_tipo: boolean, 
/**
 * O modelo de checklist do tipo (F11-R02): as perguntas, as assinaturas pedidas e o relatório saem dele.
 */
modelo?: ModeloChecklist | null, 
/**
 * As obras, da atual para a mais antiga.
 */
obras: Array<Estadia>, 
/**
 * As pendências: as abertas primeiro (da mais antiga), depois as corrigidas.
 */
pendencias: Array<Pendencia>, 
/**
 * As inspeções, da mais nova para a mais antiga.
 */
inspecoes: Array<ResumoInspecao>, };

export type EquipamentoCorrigirObra = { 
/**
 * A passagem por obra (a estadia).
 */
estadia_id: number, 
/**
 * A entrada (vazia = a liberação inicial).
 */
entrada?: string | null, 
/**
 * A liberação inicial.
 */
liberacao_inicial: string, 
/**
 * A periodicidade.
 */
periodicidade: Periodicidade, };

export type EquipamentoDoCelular = { 
/**
 * O dono (a locadora): um cliente do ERP ou um cliente novo do celular.
 */
cliente: number, 
/**
 * O tipo (só os tipos do ERP).
 */
tipo_id: number, 
/**
 * Como o RT chama o equipamento ("Elevador 3").
 */
identificacao: string, 
/**
 * Fabricante.
 */
fabricante: string | null, 
/**
 * Modelo.
 */
modelo: string | null, 
/**
 * Número de série.
 */
numero_serie: string | null, 
/**
 * Capacidade.
 */
capacidade: string | null, 
/**
 * Observações.
 */
observacoes: string | null, 
/**
 * O modelo pronto (fase 13, F13-R03), quando o tipo é um dos modelos prontos do celular (`tipo_id`
 * negativo): o ERP usa o tipo que já tem esse modelo, ou cria o modelo e o tipo.
 */
modelo_pronto?: string | null, };

export type EquipamentoImagemArquivar = { 
/**
 * Id.
 */
id: number, 
/**
 * `true` arquiva, `false` desarquiva.
 */
arquivar: boolean, };

export type EquipamentoImagemGuardar = { 
/**
 * O nome do arquivo ("selo-crea.png"): o nome da imagem e o formato saem dele.
 */
nome: string, 
/**
 * O conteúdo em base64 (com ou sem `data:`).
 */
conteudo: string, };

export type EquipamentoImagemListar = { 
/**
 * As arquivadas em vez das em uso.
 */
arquivadas?: boolean, };

export type EquipamentoInspecaoRelatorioDaObra = { 
/**
 * A inspeção.
 */
inspecao_id: number, };

export type EquipamentoLaudoDaInspecao = { 
/**
 * A inspeção.
 */
inspecao_id: number, };

export type EquipamentoLaudoEmitir = { 
/**
 * A inspeção.
 */
inspecao_id: number, 
/**
 * A conclusão, o parecer e as recomendações.
 */
dados: DadosLaudo, };

export type EquipamentoLaudoListar = { 
/**
 * O equipamento.
 */
equipamento_id: number, };

export type EquipamentoLaudoPrevia = { 
/**
 * A inspeção.
 */
inspecao_id: number, 
/**
 * A conclusão, o parecer e as recomendações como estão na tela.
 */
dados: DadosLaudo, };

export type EquipamentoLevar = { 
/**
 * O equipamento.
 */
id: number, 
/**
 * A obra, a entrada, a liberação inicial e a periodicidade.
 */
ida: IdaParaObra, 
/**
 * A saída da obra anterior (vazia = a entrada na nova).
 */
saida_anterior?: string | null, };

export type EquipamentoListar = { 
/**
 * Parte da identificação, do código, do número de série, do cliente ou da obra.
 */
busca?: string | null, 
/**
 * Um cliente (a ficha do cliente mostra os equipamentos dele).
 */
parceiro_id?: number | null, 
/**
 * Uma obra (os que estão nela agora).
 */
obra_id?: number | null, 
/**
 * Um tipo.
 */
tipo_id?: number | null, 
/**
 * Só os arquivados.
 */
arquivados?: boolean | null, };

export type EquipamentoLogoClienteSalvar = { 
/**
 * O cliente.
 */
parceiro_id: number, 
/**
 * O nome do arquivo ("logo.png").
 */
nome?: string, 
/**
 * O conteúdo em base64; vazio = tira o logo.
 */
conteudo?: string | null, };

export type EquipamentoLogoClienteVer = { 
/**
 * O cliente.
 */
parceiro_id: number, };

export type EquipamentoModeloArquivar = { 
/**
 * Id.
 */
id: number, 
/**
 * `true` arquiva, `false` desarquiva.
 */
arquivar: boolean, };

export type EquipamentoModeloCopiar = { 
/**
 * Id.
 */
id: number, };

export type EquipamentoModeloListar = { 
/**
 * Os arquivados em vez dos em uso.
 */
arquivados?: boolean, };

export type EquipamentoModeloPrevia = { 
/**
 * O modelo como está na tela (ainda sem gravar).
 */
dados: DadosModelo, 
/**
 * A prévia do laudo em vez do relatório da inspeção (fase 12).
 */
laudo?: boolean, };

export type EquipamentoModeloProntos = Record<symbol, never>;

export type EquipamentoModeloSalvar = { 
/**
 * Id; vazio = novo.
 */
id?: number | null, 
/**
 * A ficha.
 */
dados: DadosModelo, };

export type EquipamentoModeloUsarPronto = { 
/**
 * A chave do modelo pronto ("betoneira").
 */
chave: string, };

export type EquipamentoModeloVer = { 
/**
 * Id.
 */
id: number, };

export type EquipamentoNoCampo = { 
/**
 * O resumo (a obra, o prazo, a situação).
 */
resumo: ResumoEquipamento, 
/**
 * A ficha.
 */
dados: DadosEquipamento, 
/**
 * O tipo, com os campos próprios.
 */
tipo: DadosTipo, 
/**
 * A obra onde está (vazia = fora de obra).
 */
obra?: DadosObra | null, 
/**
 * O checklist da próxima inspeção.
 */
checklist: Array<ItemChecklistEquipamento>, 
/**
 * As pendências abertas.
 */
pendencias: Array<Pendencia>, };

export type EquipamentoRetirar = { 
/**
 * O equipamento.
 */
id: number, 
/**
 * A data da saída.
 */
saida: string, };

export type EquipamentoSalvar = { 
/**
 * Id; vazio = novo.
 */
id?: number | null, 
/**
 * A ficha.
 */
dados: DadosEquipamento, };

export type EquipamentoTemaArquivar = { 
/**
 * Id.
 */
id: number, 
/**
 * `true` arquiva, `false` desarquiva.
 */
arquivar: boolean, };

export type EquipamentoTemaListar = { 
/**
 * Os arquivados em vez dos em uso.
 */
arquivados?: boolean, };

export type EquipamentoTemaSalvar = { 
/**
 * Id; vazio = novo.
 */
id?: number | null, 
/**
 * O nome do tema.
 */
nome: string, 
/**
 * A cor principal e a letra de cada parte.
 */
dados: TemaRelatorio, };

export type EquipamentoTipoArquivar = { 
/**
 * Id.
 */
id: number, 
/**
 * `true` arquiva.
 */
arquivar: boolean, };

export type EquipamentoTipoListar = { 
/**
 * Só os arquivados.
 */
arquivados?: boolean | null, };

export type EquipamentoTipoSalvar = { 
/**
 * Id; vazio = novo.
 */
id?: number | null, 
/**
 * A ficha.
 */
dados: DadosTipo, };

export type EquipamentoVer = { 
/**
 * Id.
 */
id: number, };

export type EquipamentoVistorias = { 
/**
 * O período, os filtros e o agrupamento.
 */
filtro: FiltroVistorias, };

export type EquipamentoVistoriasRelatorio = { 
/**
 * O período, os filtros e o agrupamento da tela.
 */
filtro: FiltroVistorias, 
/**
 * Junta o relatório completo de cada vistoria depois do resumo.
 */
completos: boolean, };

export type EscritorioV1 = { 
/**
 * Razão social.
 */
razao_social: string, 
/**
 * Nome fantasia.
 */
nome_fantasia: string | null, 
/**
 * CNPJ (só dígitos).
 */
cnpj: string | null, 
/**
 * Registro no CREA.
 */
crea: string | null, 
/**
 * Responsável técnico (assina propostas e relatórios).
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
 * Endereço.
 */
endereco: string | null, 
/**
 * Cidade.
 */
cidade: string | null, 
/**
 * UF.
 */
uf: string | null, 
/**
 * Dados para pagamento (banco, PIX), que no ERP vão para o rodapé dos documentos.
 */
dados_bancarios: string | null, };

export type Estadia = { 
/**
 * Id.
 */
id: number, 
/**
 * O equipamento.
 */
equipamento_id: number, 
/**
 * O código do equipamento.
 */
equipamento_codigo: string, 
/**
 * Como o equipamento se chama.
 */
equipamento_nome: string, 
/**
 * A obra.
 */
obra_id: number, 
/**
 * O nome da obra.
 */
obra_nome: string, 
/**
 * A construtora.
 */
construtora: string | null, 
/**
 * A entrada na obra.
 */
entrada: string, 
/**
 * A liberação inicial: a periodicidade conta daqui.
 */
liberacao_inicial: string, 
/**
 * A periodicidade.
 */
periodicidade: Periodicidade, 
/**
 * A saída (vazia = está lá).
 */
saida: string | null, };

export type EstadoCno = { 
/**
 * O andamento do trabalho (baixando, lendo).
 */
progresso: Progresso, 
/**
 * Quantas obras em andamento têm o número do CNO.
 */
obras_com_numero: number, 
/**
 * A última conferência que deu certo.
 */
conferido_em?: string | null, 
/**
 * A versão do arquivo da Receita usada nela.
 */
versao?: string | null, 
/**
 * O erro da última tentativa (some quando uma dá certo).
 */
erro?: string | null, };

export type EstadoSinapi = { 
/**
 * O mês mais novo importado.
 */
mes?: string | null, 
/**
 * O arquivo dele.
 */
arquivo?: string | null, 
/**
 * Quantos itens (insumos e composições, com e sem desoneração).
 */
itens: number, 
/**
 * Quando foi importado.
 */
importado_em?: string | null, };

export type EstiloTexto = { 
/**
 * A família da letra.
 */
fonte: FontePdf, 
/**
 * O tamanho em pontos.
 */
tamanho: number, 
/**
 * A cor, `#rrggbb`.
 */
cor: string, 
/**
 * Em negrito.
 */
negrito: boolean, };

export type Etapa = { 
/**
 * Id que não muda (as dependências apontam para ele).
 */
id: number, 
/**
 * O que é ("Vistoria", "Ensaio de pressão", "Emitir ART").
 */
nome: string, 
/**
 * Recuo na lista (0 = de primeiro nível); a etapa seguida de outras mais recuadas é um grupo.
 */
nivel: number, 
/**
 * Duração em dias do calendário (0 = marco).
 */
duracao: number, 
/**
 * Não começar antes deste dia.
 */
inicio_fixo: string | null, 
/**
 * De quais etapas depende.
 */
depende_de: Array<Dependencia>, 
/**
 * Quanto já foi feito (0 a 100).
 */
percentual: number, 
/**
 * Quando começou de verdade.
 */
iniciada_em: string | null, 
/**
 * Quando terminou de verdade.
 */
concluida_em: string | null, 
/**
 * Quem faz.
 */
responsavel: string | null, 
/**
 * Começo na linha de base (o planejado guardado).
 */
base_inicio: string | null, 
/**
 * Fim na linha de base.
 */
base_fim: string | null, 
/**
 * Observação.
 */
observacao: string | null, };

export type EtapaAviso = { 
/**
 * O projeto.
 */
projeto_id: number, 
/**
 * O código do projeto.
 */
codigo: string, 
/**
 * O cliente.
 */
cliente: string, 
/**
 * A etapa.
 */
etapa: string, 
/**
 * Quem faz.
 */
responsavel: string | null, 
/**
 * O fim previsto.
 */
fim: string, 
/**
 * Já passou do fim.
 */
atrasada: boolean, };

export type EtapaCalculada = { 
/**
 * O id da etapa.
 */
id: number, 
/**
 * Começo.
 */
inicio: string, 
/**
 * Último dia.
 */
fim: string, 
/**
 * Dias que pode atrasar sem atrasar o projeto.
 */
folga: number, 
/**
 * No caminho crítico (folga zero, não concluída).
 */
critica: boolean, 
/**
 * É um grupo (as datas vêm das etapas de dentro).
 */
grupo: boolean, 
/**
 * Passou do fim e não terminou.
 */
atrasada: boolean, 
/**
 * Dias de diferença do fim para a linha de base (positivo = atrasou).
 */
desvio: number | null, 
/**
 * % feito (no grupo, a média pela duração das de dentro).
 */
percentual: number, };

export type EventoAgenda = { 
/**
 * O dia em que aparece.
 */
data: string, 
/**
 * O prazo (na atrasada, o dia que passou; nas outras, o mesmo dia).
 */
prazo: string, 
/**
 * Atrasada, próxima (dentro do aviso), depois ou feita.
 */
situacao: Situacao, 
/**
 * O equipamento.
 */
equipamento_id: number, 
/**
 * Como o equipamento se chama.
 */
identificacao: string, 
/**
 * O cliente (a locadora).
 */
parceiro_nome: string, 
/**
 * A obra.
 */
obra_id: number, 
/**
 * O nome da obra.
 */
obra_nome: string, 
/**
 * A construtora.
 */
construtora: string | null, 
/**
 * A inspeção feita (só na feita).
 */
inspecao_id: number | null, };

export type EvidenciaObra = { 
/**
 * O número (E1, E2...), para o texto citar.
 */
numero: number, 
/**
 * De onde veio: `cadastro`, `cno`, `satelite`, `ibge`, `altitude`, `osm`, `equipamentos` ou `pendencias`.
 */
fonte: string, 
/**
 * O fato, numa frase.
 */
fato: string, };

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

export type FalhaMudanca = { 
/**
 * Id.
 */
id: number, 
/**
 * O texto da lista.
 */
descricao: string, 
/**
 * Por que não entrou.
 */
erro: string, };

export type FeitoV2 = { 
/**
 * O CRM fala a v2.
 */
crm_tem_v2: boolean, 
/**
 * Serviços mandados.
 */
servicos: number, 
/**
 * Contratos ativos mandados.
 */
contratos: number, 
/**
 * Os dados da empresa mudaram e foram gravados.
 */
empresa_mudou: boolean, };

export type FiltroVistorias = { 
/**
 * O primeiro dia.
 */
de: string, 
/**
 * O último dia.
 */
ate: string, 
/**
 * Só deste cliente.
 */
parceiro_id?: number | null, 
/**
 * Só desta obra.
 */
obra_id?: number | null, 
/**
 * Só deste equipamento.
 */
equipamento_id?: number | null, 
/**
 * O agrupamento (vazio = cliente).
 */
agrupar: Agrupar, };

export type FinanceiroAFaturar = Record<symbol, never>;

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

export type FinanceiroSincronizar = Record<symbol, never>;

export type FinanceiroSituacao = { 
/**
 * As chaves (`parcela:12`, `os:5`).
 */
chaves: Array<string>, };

export type FontePdf = "helvetica" | "times" | "courier";

export type Formato = "conformidade" | "medicao" | "sim_nao" | "lista" | "texto";

export type FornecedorSatelite = { 
/**
 * `esri`, `mapbox` ou `google`.
 */
codigo: string, 
/**
 * O nome.
 */
nome: string, 
/**
 * Já tem chave guardada.
 */
tem_chave: boolean, 
/**
 * Só funciona com chave.
 */
chave_obrigatoria: boolean, };

export type Foto = { 
/**
 * O SHA-256 do arquivo no cofre.
 */
sha256: string, 
/**
 * A extensão (jpg, png, webp).
 */
extensao: string, 
/**
 * O que a foto mostra (vai no relatório).
 */
legenda: string | null, };

export type FotoInspecao = { 
/**
 * O SHA-256 do arquivo no cofre.
 */
sha256: string, 
/**
 * A extensão (jpg, png, webp).
 */
extensao: string, };

export type FotoSatelite = { 
/**
 * O dia em que a foto foi tirada (nada = o fornecedor não informa).
 */
data?: string | null, 
/**
 * O tamanho de um pixel no chão, em metros.
 */
resolucao_m?: number | null, 
/**
 * A precisão da posição da foto, em metros.
 */
precisao_m?: number | null, 
/**
 * De quem é a foto (Vantor, Maxar, Airbus).
 */
origem?: string | null, 
/**
 * O produto do fornecedor ("Vivid Advanced").
 */
produto?: string | null, 
/**
 * A versão do arquivo do Esri que tem esta foto (para mostrar a foto antiga no mapa).
 */
versao?: number | null, 
/**
 * Quando o Esri publicou essa versão.
 */
versao_publicada?: string | null, };

export type Geracao = { 
/**
 * OS novas do cronograma.
 */
criadas: number, 
/**
 * OS abertas canceladas porque o contrato terminou.
 */
canceladas: number, };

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

export type Gravidade = "baixa" | "media" | "alta";

export type GrupoVistorias = { 
/**
 * A chave do grupo (o id, ou "2026-12" no mês).
 */
chave: string, 
/**
 * O título ("Locadora Exemplo", "dezembro de 2026").
 */
titulo: string, 
/**
 * As vistorias, da mais nova para a mais antiga.
 */
vistorias: Array<VistoriaNaLista>, };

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

export type IaCancelar = Record<symbol, never>;

export type IaConfigurar = { 
/**
 * usar o modelo e o motor do Eng Comercial em vez de baixar de novo
 */
aproveitar_outros: boolean, 
/**
 * tamanho do contexto em tokens (1024 a 131072)
 */
contexto: number, 
/**
 * threads de CPU (0 = automático)
 */
threads: number, };

export type IaDesligar = Record<symbol, never>;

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

export type IaUsarDeOutro = { 
/**
 * id do modelo (um dos `de_outros` da situação da IA)
 */
modelo: string, };

export type IdaParaObra = { 
/**
 * A obra.
 */
obra_id: number, 
/**
 * Quando o equipamento chegou (vazio = a liberação inicial).
 */
entrada?: string | null, 
/**
 * Quando o RT liberou o equipamento na obra: a periodicidade conta daqui.
 */
liberacao_inicial: string, 
/**
 * A periodicidade (vazio = a padrão do tipo).
 */
periodicidade?: Periodicidade | null, };

export type ImagemDoBloco = { 
/**
 * De onde vem: "logo_empresa" (o logo dos ajustes), "logo_cliente" (o da ficha do cliente) ou
 * "biblioteca:ID" (uma imagem da biblioteca do relatório).
 */
origem: string, 
/**
 * A altura em pontos (a largura segue a proporção).
 */
altura: number, };

export type ImagemRelatorio = { 
/**
 * Id (o bloco de imagens usa "biblioteca:ID").
 */
id: number, 
/**
 * O nome.
 */
nome: string, 
/**
 * A imagem como endereço `data:` (vazio = o arquivo sumiu do cofre).
 */
endereco?: string | null, 
/**
 * Arquivada.
 */
arquivada: boolean, };

export type IndiceReajuste = "ipca" | "igpm" | "incc" | "inpc" | "nenhum";

export type InspecaoAgenda = { 
/**
 * O primeiro dia.
 */
de: string, 
/**
 * O último dia.
 */
ate: string, };

export type InspecaoArquivar = { 
/**
 * Id.
 */
id: number, 
/**
 * `true` arquiva.
 */
arquivar: boolean, };

export type InspecaoComecar = { 
/**
 * O equipamento.
 */
equipamento_id: number, };

export type InspecaoCompleta = { 
/**
 * O resumo.
 */
resumo: ResumoInspecao, 
/**
 * Os itens com as respostas, as observações e as fotos.
 */
itens: Array<ItemRespondido>, 
/**
 * Observações gerais.
 */
observacoes: string | null, 
/**
 * O RT no dia.
 */
rt_nome: string | null, 
/**
 * O CREA do RT no dia.
 */
rt_crea: string | null, 
/**
 * As pendências que abriram nesta inspeção.
 */
pendencias_novas: Array<Pendencia>, 
/**
 * As que foram corrigidas nela.
 */
pendencias_corrigidas: Array<Pendencia>, 
/**
 * As que continuam depois dela.
 */
pendencias_continuam: Array<Pendencia>, 
/**
 * As assinaturas (F11-R05).
 */
assinaturas: Array<AssinaturaInspecao>, 
/**
 * O modelo que seguiu (F11-R02).
 */
modelo_id?: number | null, };

export type InspecaoFoto = { 
/**
 * A foto.
 */
foto: FotoInspecao, };

export type InspecaoFotoGuardar = { 
/**
 * O nome do arquivo (a extensão diz o tipo).
 */
nome: string, 
/**
 * O conteúdo em base64 (com ou sem o prefixo `data:`).
 */
conteudo: string, };

export type InspecaoIcs = Record<symbol, never>;

export type InspecaoListar = { 
/**
 * O equipamento.
 */
equipamento_id: number, };

export type InspecaoNoCampo = { 
/**
 * O id no ERP.
 */
id: number, 
/**
 * O identificador do celular (a correção usa).
 */
uuid: string, 
/**
 * A ficha curta (o número, a data, a obra e as contas).
 */
resumo: ResumoInspecao, 
/**
 * As respostas.
 */
itens: Array<ItemRespondido>, 
/**
 * As observações gerais.
 */
observacoes?: string | null, 
/**
 * As assinaturas.
 */
assinaturas: Array<AssinaturaInspecao>, 
/**
 * O modelo que a inspeção seguiu.
 */
modelo_id?: number | null, };

export type InspecaoPainel = Record<symbol, never>;

export type InspecaoRegistrar = { 
/**
 * A inspeção.
 */
dados: NovaInspecao, };

export type InspecaoVer = { 
/**
 * Id.
 */
id: number, };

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

export type IntegracaoAbrirNoCrm = { 
/**
 * O parceiro (cliente) daqui.
 */
parceiro_id: number, };

export type IntegracaoClienteDoCrm = { 
/**
 * O id do cliente no Eng CRM.
 */
id_eng: number, };

export type IntegracaoCriarContrato = { 
/**
 * O pedido.
 */
id: number, };

export type IntegracaoCriarOrcamento = { 
/**
 * O pedido.
 */
id: number, };

export type IntegracaoCriarOs = { 
/**
 * O pedido.
 */
id: number, };

export type IntegracaoDescartar = { 
/**
 * O pedido.
 */
id: number, 
/**
 * Por quê (na perda, pode ficar vazio).
 */
motivo: string, };

export type IntegracaoReenviar = { 
/**
 * O id do aviso.
 */
id: string, };

export type IntegracaoSalvar = { 
/**
 * A conexão.
 */
dados: DadosConexao, };

export type IntegracaoVer = Record<symbol, never>;

export type ItemChecklist = { 
/**
 * O que conferir ou fazer.
 */
texto: string, 
/**
 * Não dá para concluir a OS sem marcar (a partir da 0.5).
 */
obrigatorio: boolean, };

export type ItemChecklistEquipamento = { 
/**
 * Identificador do item (as respostas da inspeção usam ele).
 */
id: string, 
/**
 * O que verificar.
 */
texto: string, 
/**
 * O formato da resposta (sem nada: conformidade).
 */
formato?: Formato, 
/**
 * A seção ("Estrutura", "Freios", "Elétrica").
 */
secao?: string | null, 
/**
 * A referência da norma ("NR-18", "NBR 16200").
 */
referencia?: string | null, 
/**
 * A ajuda para quem inspeciona (como medir, o que olhar).
 */
ajuda?: string | null, 
/**
 * A unidade da medição ("V", "mm", "kgf").
 */
unidade?: string | null, 
/**
 * O menor valor aceitável da medição.
 */
minimo?: number | null, 
/**
 * O maior valor aceitável da medição.
 */
maximo?: number | null, 
/**
 * As opções da lista.
 */
opcoes?: Array<string>, 
/**
 * No sim ou não, a resposta certa (`true` = sim). Sem ela, a resposta só informa.
 */
esperado?: boolean | null, 
/**
 * O item só fecha com foto (a não ser "não se aplica").
 */
foto_obrigatoria?: boolean, 
/**
 * De quem é a pendência quando a resposta é não conforme (F18-R02): no modelo, o padrão; na inspeção, o que o
 * RT escolheu. Sem nada, o dono do equipamento.
 */
responsavel?: Responsavel, };

export type ItemComposicao = { 
/**
 * Tipo do custo.
 */
tipo: TipoItemCusto, 
/**
 * Descrição ("Horas de campo", "Deslocamento ida e volta").
 */
descricao: string, 
/**
 * Quantidade (horas, km, unidades).
 */
quantidade: string, 
/**
 * Unidade da quantidade (h, km, un).
 */
unidade: string | null, 
/**
 * Custo de uma unidade. Nas horas, só quando não usa um custo da hora do Cadastro.
 */
custo_unitario: string | null, 
/**
 * Nas horas: o custo da hora do Cadastro (o valor vem de lá e acompanha as mudanças).
 */
custo_hora_id: number | null, };

export type ItemContrato = { 
/**
 * O serviço do catálogo (vazio = avulso). As OS da 0.5 puxam o checklist daqui.
 */
servico_id: number | null, 
/**
 * O que é (obrigatório).
 */
descricao: string, 
/**
 * O escopo detalhado.
 */
detalhe: string | null, 
/**
 * Quantidade.
 */
quantidade: string, 
/**
 * Unidade ("mês", "visita", "un").
 */
unidade: string | null, 
/**
 * Preço de uma unidade (o combinado no aceite).
 */
preco_unitario: string | null, 
/**
 * Precisa de ART.
 */
exige_art: boolean, 
/**
 * Documentos que gera ou exige.
 */
documentos: Array<DocumentoServico>, 
/**
 * Serviço que se repete (gera as OS do período na 0.5).
 */
recorrente: boolean, 
/**
 * De quantos em quantos meses, no recorrente.
 */
periodicidade_meses: number | null, };

export type ItemDoHistorico = { 
/**
 * O equipamento.
 */
equipamento_id: number, 
/**
 * "inspecao" ou "laudo".
 */
tipo: string, 
/**
 * O número (INS-… ou LAU-…).
 */
codigo: string, 
/**
 * A data da inspeção ou da emissão do laudo.
 */
data: string, 
/**
 * O resumo para a lista ("2 não conformes", "Apto com restrição").
 */
situacao: string, 
/**
 * A revisão do PDF que vale (vazio = sem PDF).
 */
revisao_id?: number | null, 
/**
 * O identificador da inspeção no celular (a do laudo também), para ligar ao que o celular tem.
 */
inspecao_uuid: string, };

export type ItemOrcamento = { 
/**
 * O serviço do catálogo de onde veio (vazio = avulso).
 */
servico_id: number | null, 
/**
 * O que vai na proposta (obrigatório).
 */
descricao: string, 
/**
 * O escopo detalhado do item (vai na proposta).
 */
detalhe: string | null, 
/**
 * Quantidade (meses, visitas, unidades…).
 */
quantidade: string, 
/**
 * Unidade para a proposta ("mês", "visita", "un").
 */
unidade: string | null, 
/**
 * A composição de custo de UMA unidade, com o custo de cada linha já congelado.
 */
composicao: Array<ItemComposicao>, 
/**
 * Preço de uma unidade escolhido por você; vazio = o sugerido pela margem e impostos.
 */
preco_unitario: string | null, 
/**
 * Precisa de ART.
 */
exige_art: boolean, 
/**
 * Documentos que gera ou exige (vão na proposta).
 */
documentos: Array<DocumentoServico>, 
/**
 * Serviço recorrente (o contrato da 0.4 gera as OS do período).
 */
recorrente: boolean, 
/**
 * De quantos em quantos meses, no recorrente.
 */
periodicidade_meses: number | null, };

export type ItemProjeto = { 
/**
 * `orcamento`, `contrato` ou `os`.
 */
tipo: string, 
/**
 * Id.
 */
id: number, 
/**
 * Código.
 */
codigo: string, 
/**
 * Título.
 */
titulo: string, 
/**
 * Situação no módulo dele (rascunho, ativo, concluida…).
 */
status: string, 
/**
 * A data principal: do orçamento, começo do contrato, a prevista da OS.
 */
data: string | null, 
/**
 * O fim do contrato ou a conclusão da OS.
 */
fim: string | null, 
/**
 * Ligado à mão (dá para desligar); senão veio de outro item ligado.
 */
ligado: boolean, };

export type ItemRespondido = { 
/**
 * O id do item (o mesmo do checklist do equipamento; vazio = item novo).
 */
id: string, 
/**
 * O que verificar.
 */
texto: string, 
/**
 * A resposta.
 */
resposta: Resposta, 
/**
 * O valor escrito: o número da medição, "sim" ou "nao", a opção da lista, o texto (F11-R01).
 */
valor?: string | null, 
/**
 * A observação.
 */
observacao: string | null, 
/**
 * As fotos.
 */
fotos: Array<FotoInspecao>, 
/**
 * O formato da resposta (sem nada: conformidade).
 */
formato?: Formato, 
/**
 * A seção ("Estrutura", "Freios", "Elétrica").
 */
secao?: string | null, 
/**
 * A referência da norma ("NR-18", "NBR 16200").
 */
referencia?: string | null, 
/**
 * A ajuda para quem inspeciona (como medir, o que olhar).
 */
ajuda?: string | null, 
/**
 * A unidade da medição ("V", "mm", "kgf").
 */
unidade?: string | null, 
/**
 * O menor valor aceitável da medição.
 */
minimo?: number | null, 
/**
 * O maior valor aceitável da medição.
 */
maximo?: number | null, 
/**
 * As opções da lista.
 */
opcoes?: Array<string>, 
/**
 * No sim ou não, a resposta certa (`true` = sim). Sem ela, a resposta só informa.
 */
esperado?: boolean | null, 
/**
 * O item só fecha com foto (a não ser "não se aplica").
 */
foto_obrigatoria?: boolean, 
/**
 * De quem é a pendência quando a resposta é não conforme (F18-R02): no modelo, o padrão; na inspeção, o que o
 * RT escolheu. Sem nada, o dono do equipamento.
 */
responsavel?: Responsavel, };

export type ItemSugerido = { 
/**
 * O serviço do catálogo.
 */
servico_id: number, 
/**
 * O nome do serviço.
 */
nome: string, 
/**
 * A quantidade.
 */
quantidade: string, 
/**
 * Por que (o trecho do pedido que levou a ele).
 */
motivo: string | null, };

export type JsonValue = number | string | boolean | Array<JsonValue> | { [key in string]: JsonValue } | null;

export type Laudo = { 
/**
 * Id.
 */
id: number, 
/**
 * O número (LAU-2026-0001).
 */
codigo: string, 
/**
 * A inspeção de onde veio.
 */
inspecao_id: number, 
/**
 * O equipamento.
 */
equipamento_id: number, 
/**
 * A conclusão, o parecer e as recomendações.
 */
dados: DadosLaudo, 
/**
 * O documento do cliente com o PDF.
 */
documento_id?: number | null, 
/**
 * A data da última emissão.
 */
emitido_em: string, 
/**
 * Quantas vezes foi emitido.
 */
emissoes: number, };

export type LaudoDaInspecao = { 
/**
 * A inspeção.
 */
inspecao: ResumoInspecao, 
/**
 * O laudo já emitido.
 */
laudo?: Laudo | null, 
/**
 * A conclusão sugerida pela inspeção.
 */
sugestao: DadosLaudo, 
/**
 * O nome do modelo de checklist que a inspeção seguiu (o laudo sai pelos blocos dele).
 */
modelo?: string | null, };

export type LaudoNoCampo = { 
/**
 * O identificador da inspeção no celular.
 */
inspecao_uuid: string, 
/**
 * O laudo.
 */
laudo: Laudo, };

export type LayoutRelatorio = { 
/**
 * O nome do tema pronto de onde as cores e as letras vieram (só para a tela; vazio = personalizado).
 */
tema?: string | null, 
/**
 * A cor principal, `#rrggbb` (os filetes e as barras dos títulos dos blocos).
 */
cor: string, 
/**
 * Os títulos: o do cabeçalho e o bloco de título (F11-R07).
 */
titulos: EstiloTexto, 
/**
 * Os subtítulos: o título de cada bloco, as seções do checklist e os grupos das pendências.
 */
subtitulos: EstiloTexto, 
/**
 * O texto comum: os dados, as perguntas, as observações, o texto livre e o rodapé.
 */
texto: EstiloTexto, 
/**
 * O rodapé de todas as páginas (aceita as variáveis; vazio = o dos ajustes).
 */
rodape?: string | null, 
/**
 * Os blocos, de cima para baixo.
 */
blocos: Array<Bloco>, };

export type LinhaCusto = { 
/**
 * Descrição da linha.
 */
descricao: string, 
/**
 * Custo de uma unidade usado na conta.
 */
custo_unitario: string, 
/**
 * Quantidade × custo unitário.
 */
total: string, };

export type Localizados = { 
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

export type LugarDaObra = { 
/**
 * O ponto da obra (latitude, longitude); nada = sem GPS e sem endereço achado.
 */
ponto?: [number, number] | null, 
/**
 * A foto atual do Esri no ponto, com a data (F22-R02).
 */
foto?: FotoSatelite | null, 
/**
 * Os dados públicos (F22-R05).
 */
publicos: DadosPublicos, 
/**
 * Quando a foto e os dados públicos foram consultados.
 */
consultado_em?: string | null, 
/**
 * As fotos antigas, uma por data, da mais nova para a mais velha (F22-R04).
 */
antigas: Array<FotoSatelite>, 
/**
 * Quando as fotos antigas foram buscadas (nada = ainda não).
 */
antigas_em?: string | null, 
/**
 * O que não deu para consultar (uma fonte fora do ar não derruba as outras).
 */
avisos: Array<string>, };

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
 * `cliente`, `fornecedor` ou vazio (todos).
 */
papel?: string | null, };

export type MapaLocalizar = { 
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

export type Material = { 
/**
 * O quê.
 */
descricao: string, 
/**
 * Quanto.
 */
quantidade: string, 
/**
 * Unidade ("un", "m", "kg").
 */
unidade: string | null, 
/**
 * Custo de uma unidade (interno; não sai no relatório).
 */
custo_unitario: string | null, };

export type Mencao = { 
/**
 * A cidade do diário.
 */
cidade: string, 
/**
 * A UF.
 */
uf: string, 
/**
 * O dia da edição.
 */
data?: string | null, 
/**
 * O trecho que cita o termo.
 */
trecho: string, 
/**
 * O diário (o arquivo original).
 */
url: string, };

export type MensagemPrumo = { 
/**
 * `usuario`, `prumo` ou `resultado` (o que uma ferramenta devolveu, já resumido).
 */
papel: string, 
/**
 * O texto da mensagem.
 */
texto: string, };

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

export type ModeloChecklist = { 
/**
 * Id.
 */
id: number, 
/**
 * A ficha inteira (as perguntas, as assinaturas e o relatório).
 */
dados: DadosModelo, 
/**
 * O modelo pronto de onde veio (F11-R06): a tela avisa para conferir antes do primeiro uso.
 */
pronto?: string | null, 
/**
 * Quantos tipos em uso escolheram este modelo.
 */
tipos: number, 
/**
 * Arquivado.
 */
arquivado: boolean, };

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

export type ModeloNaInspecao = { 
/**
 * Id.
 */
id: number, 
/**
 * O nome.
 */
nome: string, 
/**
 * As assinaturas pedidas.
 */
assinaturas: Array<AssinaturaPedida>, };

export type ModeloPronto = { 
/**
 * A chave ("betoneira").
 */
chave: string, 
/**
 * A ficha.
 */
dados: DadosModelo, };

export type MotivoEncerramento = "concluido" | "fim_da_vigencia" | "pedido_do_cliente" | "inadimplencia" | "outro";

export type MotivoRecusa = "preco" | "prazo" | "concorrente" | "desistiu" | "sem_resposta" | "outro";

export type MudancaCampo = { "tipo": "cliente_novo", "dados": { 
/**
 * O id provisório (negativo).
 */
local_id: number, 
/**
 * O nome que o RT digitou.
 */
nome: string, 
/**
 * O CNPJ, o telefone, o e-mail, a cidade e a UF (fase 15, F15-R02; o celular antigo não manda).
 */
contato?: ContatoDoCliente, } } | { "tipo": "cliente_editado", "dados": { 
/**
 * O cliente.
 */
cliente: number, 
/**
 * O nome (o fantasia, quando o cadastro tem).
 */
nome: string, 
/**
 * O contato.
 */
contato: ContatoDoCliente, } } | { "tipo": "obra_nova", "dados": { 
/**
 * O id provisório (negativo).
 */
local_id: number, 
/**
 * A ficha da obra.
 */
obra: DadosObra, } } | { "tipo": "equipamento_novo", "dados": { 
/**
 * O id provisório (negativo).
 */
local_id: number, 
/**
 * A ficha do equipamento.
 */
equipamento: EquipamentoDoCelular, } } | { "tipo": "ida", "dados": { 
/**
 * O equipamento.
 */
equipamento: number, 
/**
 * A obra.
 */
obra: number, 
/**
 * A liberação inicial: a periodicidade conta daqui.
 */
liberacao_inicial: string, 
/**
 * A entrada na obra (vazia = a liberação inicial).
 */
entrada?: string | null, 
/**
 * A periodicidade (vazia = a do tipo).
 */
periodicidade?: Periodicidade | null, } } | { "tipo": "saida", "dados": { 
/**
 * O equipamento.
 */
equipamento: number, 
/**
 * O dia da saída.
 */
saida: string, } } | { "tipo": "obra_editada", "dados": { 
/**
 * A obra.
 */
obra: number, 
/**
 * A ficha nova inteira.
 */
dados: DadosObra, } } | { "tipo": "equipamento_editado", "dados": { 
/**
 * O equipamento.
 */
equipamento: number, 
/**
 * Os campos corrigidos.
 */
dados: CorrecaoEquipamento, } } | { "tipo": "arquivo", "dados": { 
/**
 * O equipamento.
 */
equipamento: number, 
/**
 * O arquivo.
 */
arquivo: ArquivoDoCelular, } } | { "tipo": "inspecao", "dados": { 
/**
 * O equipamento (o `equipamento_id` da inspeção é trocado por este, já resolvido).
 */
equipamento: number, 
/**
 * A inspeção.
 */
inspecao: NovaInspecao, } } | { "tipo": "inspecao_corrigida", "dados": { 
/**
 * O equipamento.
 */
equipamento: number, 
/**
 * A versão nova da inspeção.
 */
inspecao: NovaInspecao, } } | { "tipo": "laudo", "dados": { 
/**
 * O equipamento.
 */
equipamento: number, 
/**
 * A inspeção do laudo, pelo identificador do celular.
 */
inspecao_uuid: string, 
/**
 * A conclusão, o parecer e as recomendações.
 */
dados: DadosLaudo, } } | { "tipo": "modelo_novo", "dados": { 
/**
 * O id provisório (negativo).
 */
local_id: number, 
/**
 * O modelo inteiro.
 */
dados: DadosModelo, 
/**
 * A chave do modelo pronto de onde veio.
 */
pronto?: string | null, } } | { "tipo": "modelo_editado", "dados": { 
/**
 * O modelo.
 */
modelo: number, 
/**
 * O modelo inteiro, como ficou.
 */
dados: DadosModelo, } } | { "tipo": "tipo_novo", "dados": { 
/**
 * O id provisório (negativo).
 */
local_id: number, 
/**
 * O nome, a periodicidade e o modelo (`modelo_id` pode ser o id provisório de um modelo novo).
 */
dados: DadosTipo, } };

export type MudancaFicha = { 
/**
 * Quando (`AAAA-MM-DDTHH:MM:SS`, hora local).
 */
quando: string, 
/**
 * A ação como foi gravada (para quem quiser o detalhe).
 */
acao: string, 
/**
 * A frase curta ("enviado ao cliente").
 */
frase: string, 
/**
 * Quem fez: "você" (a tela), "Eng CRM", "Financeiro", "Prumo"…
 */
quem: string, };

export type Municipio = { 
/**
 * O código do IBGE (7 algarismos).
 */
codigo: number, 
/**
 * O nome.
 */
nome: string, 
/**
 * A UF.
 */
uf?: string | null, 
/**
 * A mesorregião ("Zona da Mata").
 */
mesorregiao?: string | null, 
/**
 * A região imediata.
 */
regiao_imediata?: string | null, 
/**
 * A população residente no censo.
 */
populacao?: number | null, 
/**
 * O ano do censo da população.
 */
ano_censo?: number | null, };

export type NaoConformidade = { 
/**
 * O que está errado.
 */
descricao: string, 
/**
 * O tamanho do problema.
 */
gravidade: Gravidade, 
/**
 * O que fazer.
 */
recomendacao: string | null, };

export type NoCno = { 
/**
 * `false` = o número não está no CNO (vazio = ainda não conferido).
 */
achado?: boolean | null, 
/**
 * ativa, suspensa, paralisada, encerrada, nula ou outra.
 */
situacao?: string | null, 
/**
 * Desde quando está nesta situação.
 */
situacao_data?: string | null, 
/**
 * O início da obra no CNO.
 */
inicio?: string | null, 
/**
 * O nome empresarial do responsável (vazio quando é pessoa física).
 */
responsavel?: string | null, 
/**
 * O CNPJ do responsável.
 */
responsavel_cnpj?: string | null, 
/**
 * Quando o ERP leu esta obra no arquivo da Receita.
 */
conferido_em?: string | null, };

export type NovaInspecao = { 
/**
 * O identificador que o celular deu (a mesma inspeção entra uma vez só).
 */
uuid: string, 
/**
 * O equipamento.
 */
equipamento_id: number, 
/**
 * O dia da inspeção.
 */
data: string, 
/**
 * Os itens respondidos, na ordem: viram o checklist do equipamento.
 */
itens: Array<ItemRespondido>, 
/**
 * As respostas às pendências abertas (a que não tem resposta continua).
 */
pendencias: Array<RespostaPendencia>, 
/**
 * Observações gerais.
 */
observacoes: string | null, 
/**
 * As assinaturas (F11-R05).
 */
assinaturas?: Array<AssinaturaInspecao>, 
/**
 * O modelo de checklist que a inspeção seguiu (F11-R02); o relatório sai com os blocos dele.
 */
modelo_id?: number | null, 
/**
 * As pendências fora do checklist (fase 14, F14-R02); o celular antigo não manda.
 */
fora_do_checklist?: Array<PendenciaForaDoChecklist>, };

export type NovaParcela = { 
/**
 * O que é ("PMOC do bloco B — nov/2026", "Entrada").
 */
descricao: string, 
/**
 * O mês do serviço (só nas do período do recorrente).
 */
competencia: string | null, 
/**
 * Vencimento (vazio = sem data ainda).
 */
vencimento: string | null, 
/**
 * Valor.
 */
valor: string, };

export type ObraArquivar = { 
/**
 * Id.
 */
id: number, 
/**
 * `true` arquiva.
 */
arquivar: boolean, };

export type ObraCnoConferir = Record<symbol, never>;

export type ObraCnoEstado = Record<symbol, never>;

export type ObraCnoParar = Record<symbol, never>;

export type ObraCompleta = { 
/**
 * O resumo.
 */
resumo: ResumoObra, 
/**
 * Os equipamentos que estão nela agora, com o prazo da próxima inspeção.
 */
equipamentos: Array<ResumoEquipamento>, 
/**
 * Os que já passaram por ela, do que saiu por último para o mais antigo.
 */
anteriores: Array<Estadia>, };

export type ObraFederal = { 
/**
 * O código do projeto ("41628.31-25").
 */
id: string, 
/**
 * O nome, em uma linha curta.
 */
nome: string, 
/**
 * "Em execução", "Paralisada"...
 */
situacao?: string | null, 
/**
 * O endereço.
 */
endereco?: string | null, 
/**
 * Quem executa.
 */
executor?: string | null, 
/**
 * O fim previsto.
 */
fim_previsto?: string | null, 
/**
 * O investimento previsto (soma das fontes).
 */
investimento?: number | null, 
/**
 * O registro da obra no Obrasgov.br (para conferir).
 */
link: string, };

export type ObraListar = { 
/**
 * Parte do nome, da construtora, do endereço ou da cidade.
 */
busca?: string | null, 
/**
 * Só as arquivadas.
 */
arquivadas?: boolean | null, };

export type ObraLugar = { 
/**
 * A obra.
 */
obra_id: number, };

export type ObraLugarAntigas = { 
/**
 * A obra.
 */
obra_id: number, };

export type ObraLugarAtualizar = { 
/**
 * A obra.
 */
obra_id: number, };

export type ObraLugarPonto = { 
/**
 * A obra.
 */
obra_id: number, 
/**
 * A latitude.
 */
lat: number, 
/**
 * A longitude.
 */
lon: number, };

export type ObraNoCampo = { 
/**
 * Id.
 */
id: number, 
/**
 * A ficha.
 */
dados: DadosObra, };

export type ObraRaioX = { 
/**
 * A obra.
 */
obra_id: number, };

export type ObraRaioXGerar = { 
/**
 * A obra.
 */
obra_id: number, 
/**
 * Usar a IA local.
 */
ia: boolean, };

export type ObraSalvar = { 
/**
 * Id; vazio = nova.
 */
id?: number | null, 
/**
 * A ficha.
 */
dados: DadosObra, };

export type ObraSatelite = { 
/**
 * `esri`, `mapbox` ou `google`; vazio = o padrão das configurações.
 */
fornecedor?: string | null, 
/**
 * A obra (para o Google dizer o ano da foto no ponto).
 */
obra_id?: number | null, 
/**
 * Uma versão antiga do arquivo do Esri (F22-R04); vazio = a imagem atual.
 */
versao?: number | null, };

export type ObraSateliteConfig = Record<symbol, never>;

export type ObraSateliteConfigSalvar = { 
/**
 * O fornecedor padrão.
 */
fornecedor: string, 
/**
 * A chave do Esri.
 */
esri?: string | null, 
/**
 * A chave do Mapbox.
 */
mapbox?: string | null, 
/**
 * A chave do Google.
 */
google?: string | null, };

export type ObraSateliteTestar = { 
/**
 * `esri`, `mapbox` ou `google`.
 */
fornecedor: string, };

export type ObraVer = { 
/**
 * Id.
 */
id: number, };

export type OpcaoOrcamento = { 
/**
 * Nome da opção (com uma opção só, pode ficar vazio).
 */
nome: string, 
/**
 * A que você recomenda (destacada na proposta; só uma).
 */
recomendada: boolean, 
/**
 * Os itens.
 */
itens: Array<ItemOrcamento>, };

export type OrcamentoAceitar = { 
/**
 * Id.
 */
id: number, 
/**
 * Opção, quem, quando e por onde.
 */
aceite: Aceite, };

export type OrcamentoArquivar = { 
/**
 * Id.
 */
id: number, };

export type OrcamentoCalcular = { 
/**
 * Os dados como estão na tela.
 */
dados: DadosOrcamento, };

export type OrcamentoCompleto = { 
/**
 * Id.
 */
id: number, 
/**
 * Código (ORC-2026-0001).
 */
codigo: string, 
/**
 * Revisão.
 */
revisao: number, 
/**
 * Status.
 */
status: StatusOrcamento, 
/**
 * Enviado e passou da validade sem resposta.
 */
vencido: boolean, 
/**
 * Válido até.
 */
valido_ate: string, 
/**
 * Os dados editáveis.
 */
dados: DadosOrcamento, 
/**
 * A conta de cada opção.
 */
totais: Array<TotaisOpcao>, 
/**
 * Nome do cliente.
 */
parceiro_nome: string, 
/**
 * Quando foi enviado.
 */
enviado_em: string | null, 
/**
 * O aceite.
 */
aceite: Aceite | null, 
/**
 * A recusa.
 */
recusa: Recusa | null, 
/**
 * Todas as revisões deste código (a mais nova primeiro).
 */
revisoes: Array<Revisao>, 
/**
 * A revisão que substituiu esta.
 */
substituido_por: number | null, };

export type OrcamentoDocumento = { 
/**
 * Id.
 */
id: number, };

export type OrcamentoEnviar = { 
/**
 * Id.
 */
id: number, };

export type OrcamentoItemDoCatalogo = { 
/**
 * Id do serviço no catálogo.
 */
servico_id: number, };

export type OrcamentoListar = { 
/**
 * Parte do código, do título ou do cliente.
 */
busca?: string | null, 
/**
 * Só este status (rascunho, enviado, aceito, recusado, substituido).
 */
status?: string | null, };

export type OrcamentoNovo = Record<symbol, never>;

export type OrcamentoRecusar = { 
/**
 * Id.
 */
id: number, 
/**
 * Motivo e observação.
 */
recusa: Recusa, };

export type OrcamentoRevisar = { 
/**
 * Id.
 */
id: number, };

export type OrcamentoSalvar = { 
/**
 * Id; vazio = novo.
 */
id?: number | null, 
/**
 * Os dados.
 */
dados: DadosOrcamento, };

export type OrcamentoVer = { 
/**
 * Id.
 */
id: number, };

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

export type OrigemOs = "contrato" | "orcamento" | "avulsa";

export type OsCancelar = { 
/**
 * Id.
 */
id: number, 
/**
 * O motivo.
 */
cancelamento: Cancelamento, };

export type OsChecklistDoServico = { 
/**
 * Id do serviço.
 */
servico_id: number, };

export type OsCompleta = { 
/**
 * Id.
 */
id: number, 
/**
 * Código (OS-2026-0001).
 */
codigo: string, 
/**
 * De onde veio.
 */
origem: OrigemOs, 
/**
 * Status.
 */
status: StatusOs, 
/**
 * Os dados.
 */
dados: DadosOs, 
/**
 * O mês do período (geradas pelo contrato).
 */
competencia: string | null, 
/**
 * Nome do cliente.
 */
parceiro_nome: string, 
/**
 * Código do contrato.
 */
contrato_codigo: string | null, 
/**
 * Código do orçamento.
 */
orcamento_codigo: string | null, 
/**
 * A conclusão.
 */
conclusao: Conclusao | null, 
/**
 * O cancelamento.
 */
cancelamento: Cancelamento | null, 
/**
 * Custo realizado (horas + materiais; só para você).
 */
custo: string, 
/**
 * Total de horas apontadas.
 */
horas: string, 
/**
 * O que falta para concluir.
 */
pendencias: Array<string>, 
/**
 * Pendente e com a data prevista já passada.
 */
atrasada: boolean, };

export type OsConcluir = { 
/**
 * Id.
 */
id: number, 
/**
 * Quando e quem recebeu.
 */
conclusao: Conclusao, };

export type OsDoContrato = { 
/**
 * Id do contrato.
 */
contrato_id: number, };

export type OsDoOrcamento = { 
/**
 * Id do orçamento aceito.
 */
orcamento_id: number, };

export type OsFoto = { 
/**
 * O SHA-256 da foto.
 */
sha256: string, 
/**
 * A extensão.
 */
extensao: string, };

export type OsFotoAnexar = { 
/**
 * Id da OS.
 */
id: number, 
/**
 * Nome do arquivo (para a extensão).
 */
nome: string, 
/**
 * O conteúdo em base64 (pode vir como `data:`).
 */
conteudo: string, 
/**
 * O que a foto mostra.
 */
legenda?: string | null, };

export type OsGerar = Record<symbol, never>;

export type OsIniciar = { 
/**
 * Id da OS.
 */
id: number, };

export type OsListar = { 
/**
 * Parte do código, do título ou do cliente.
 */
busca?: string | null, 
/**
 * Um status, ou `pendentes` (aberta e em execução).
 */
status?: string | null, 
/**
 * Só as do contrato.
 */
contrato_id?: number | null, 
/**
 * Só as do orçamento.
 */
orcamento_id?: number | null, 
/**
 * Só as previstas até este dia.
 */
ate?: string | null, };

export type OsNova = Record<symbol, never>;

export type OsPainel = Record<symbol, never>;

export type OsReabrir = { 
/**
 * Id da OS.
 */
id: number, };

export type OsRelatorio = { 
/**
 * Id da OS.
 */
id: number, };

export type OsSalvar = { 
/**
 * Id; vazio = nova.
 */
id?: number | null, 
/**
 * Os dados.
 */
dados: DadosOs, };

export type OsVer = { 
/**
 * Id da OS.
 */
id: number, };

export type Painel = { 
/**
 * Contratos ativos.
 */
ativos: number, 
/**
 * Recorrentes a renovar (perto do fim ou vencidos).
 */
a_renovar: number, 
/**
 * Com reajuste perto ou atrasado.
 */
a_reajustar: number, 
/**
 * Parcelas previstas já vencidas (a cobrar): quantas e quanto.
 */
vencidas: number, 
/**
 * Total das vencidas.
 */
vencidas_valor: string, 
/**
 * Parcelas que vencem nos próximos 30 dias: quantas e quanto.
 */
proximas: number, 
/**
 * Total das próximas.
 */
proximas_valor: string, };

export type PainelDocumentos = { 
/**
 * Quantos vencidos.
 */
vencidos: number, 
/**
 * Quantos vencem nos próximos 30 dias.
 */
vencendo: number, 
/**
 * Os que pedem atenção (vencidos e vencendo), os que vencem primeiro no alto.
 */
lista: Array<ResumoDocumento>, };

export type PainelInspecoes = { 
/**
 * Os dias de aviso (dos ajustes).
 */
aviso_dias: number, 
/**
 * Os equipamentos com a inspeção atrasada.
 */
atrasadas: Array<ResumoEquipamento>, 
/**
 * Os que vencem dentro do aviso.
 */
proximas: Array<ResumoEquipamento>, 
/**
 * Quantas mudanças do celular esperam a importação (F8-R13 passo 8, "Vindos do celular").
 */
vindos_do_celular: number, 
/**
 * As obras com equipamento que pararam, acabaram ou não estão no CNO (F9-R02 passo 5).
 */
obras_no_cno: Array<AvisoCno>, };

export type PainelOs = { 
/**
 * Pendentes previstas para hoje.
 */
hoje: number, 
/**
 * Pendentes com a data já passada.
 */
atrasadas: number, 
/**
 * Pendentes nos próximos 7 dias (sem hoje).
 */
proximos_7: number, 
/**
 * Concluídas com valor a faturar.
 */
a_faturar: number, 
/**
 * Quanto.
 */
a_faturar_valor: string, };

export type PainelProjetos = { 
/**
 * Projetos em andamento.
 */
em_andamento: number, 
/**
 * Projetos atrasados (entre os não terminados).
 */
atrasados: Array<ResumoProjeto>, 
/**
 * Etapas atrasadas e as que terminam nos próximos 7 dias.
 */
etapas: Array<EtapaAviso>, };

export type PainelVistorias = { 
/**
 * Os grupos, na ordem da tela.
 */
grupos: Array<GrupoVistorias>, 
/**
 * Os totais.
 */
totais: TotaisVistorias, };

export type Parceiro = { 
/**
 * Id.
 */
id: number, 
/**
 * Os dados editáveis (com os contatos).
 */
dados: DadosParceiro, 
/**
 * Quando foi arquivado (vazio = ativo).
 */
arquivado_em: string | null, 
/**
 * Quando foi cadastrado.
 */
criado_em: string, };

export type ParceiroArquivar = { 
/**
 * Id.
 */
id: number, 
/**
 * `true` arquiva; `false` volta a ativar.
 */
arquivar: boolean, };

export type ParceiroConsultarCnpj = { 
/**
 * O CNPJ, com ou sem pontuação.
 */
cnpj: string, };

export type ParceiroListar = { 
/**
 * Parte do nome, do nome fantasia ou do CNPJ/CPF.
 */
busca?: string | null, 
/**
 * `cliente`, `fornecedor` ou vazio (os dois).
 */
papel?: string | null, 
/**
 * Os arquivados no lugar dos ativos.
 */
arquivados?: boolean | null, };

export type ParceiroParecidos = { 
/**
 * O nome digitado.
 */
nome: string, 
/**
 * O CNPJ ou CPF digitado (com ou sem pontuação).
 */
documento?: string | null, };

export type ParceiroSalvar = { 
/**
 * Id do cadastro; vazio = novo.
 */
id?: number | null, 
/**
 * Os dados, com os contatos.
 */
dados: DadosParceiro, };

export type ParceiroVer = { 
/**
 * Id.
 */
id: number, };

export type Parcela = { 
/**
 * Id.
 */
id: number, 
/**
 * O que é.
 */
descricao: string, 
/**
 * O mês do serviço (só nas do período do recorrente).
 */
competencia: string | null, 
/**
 * Vencimento (vazio = sem data ainda).
 */
vencimento: string | null, 
/**
 * Valor.
 */
valor: string, 
/**
 * `prevista` ou `cancelada` (o Financeiro acrescenta `faturada` e `paga`).
 */
status: string, 
/**
 * De onde veio: `contrato`, `aditivo` ou `renovacao`.
 */
origem: string, };

export type ParcelaPlano = { 
/**
 * O que é ("Entrada", "Na entrega").
 */
descricao: string, 
/**
 * Valor.
 */
valor: string, 
/**
 * Vencimento (vazio = sem data ainda, como "na entrega").
 */
vencimento: string | null, };

export type PareamentoCampo = { 
/**
 * O servidor de campo está ligado.
 */
ligado: boolean, 
/**
 * A porta.
 */
porta: number, 
/**
 * O endereço deste computador na rede local (vazio = sem rede).
 */
endereco: string | null, 
/**
 * O código QR em SVG (só ligado e com rede).
 */
qr_svg: string | null, 
/**
 * O link do calendário das inspeções (.ics) para o Mitra ou outro calendário assinar (F8-R10).
 */
link_ics: string | null, };

export type Parecida = { 
/**
 * O id no ERP.
 */
id: number, 
/**
 * O nome.
 */
nome: string, 
/**
 * A cidade, o cliente, o número de série…
 */
detalhe?: string | null, };

export type Parecido = { 
/**
 * Id do cadastro que já existe.
 */
id: number, 
/**
 * Nome (o fantasia, se houver).
 */
nome: string, 
/**
 * CNPJ ou CPF, só números.
 */
documento?: string | null, 
/**
 * Cidade.
 */
cidade?: string | null, 
/**
 * Por que parece: `documento` (mesmo CNPJ/CPF) ou `nome`.
 */
motivo: string, };

export type Passo = "aberta" | "ainda_pendente" | "corrigida";

export type PassoPendencia = { 
/**
 * A inspeção.
 */
inspecao_id: number, 
/**
 * O dia.
 */
data: string, 
/**
 * Abriu, continua ou foi corrigida.
 */
passo: Passo, 
/**
 * A observação do RT.
 */
observacao: string | null, 
/**
 * As fotos.
 */
fotos: Array<FotoInspecao>, };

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

export type Pendencia = { 
/**
 * Id.
 */
id: number, 
/**
 * O equipamento.
 */
equipamento_id: number, 
/**
 * A inspeção que abriu.
 */
inspecao_id: number, 
/**
 * O item do checklist.
 */
item_id: string, 
/**
 * O que está errado (o texto do item).
 */
texto: string, 
/**
 * Quando abriu.
 */
aberta_em: string, 
/**
 * Ainda aberta.
 */
aberta: boolean, 
/**
 * Quando foi corrigida.
 */
corrigida_em: string | null, 
/**
 * Cada vez que foi vista, da primeira à última.
 */
historico: Array<PassoPendencia>, 
/**
 * Quem resolve (F18-R01): o dono do equipamento ou a obra.
 */
responsavel?: Responsavel, };

export type PendenciaForaDoChecklist = { 
/**
 * O que está pendente.
 */
texto: string, 
/**
 * A categoria: uma seção do checklist ou uma nova, escrita na hora; vazio = sem categoria.
 */
categoria?: string | null, 
/**
 * A observação.
 */
observacao?: string | null, 
/**
 * As fotos.
 */
fotos?: Array<FotoInspecao>, 
/**
 * Quem resolve (F18-R01); sem nada, o dono do equipamento.
 */
responsavel?: Responsavel, };

export type Perigo = "consulta" | "grava" | "arquiva";

export type Periodicidade = { 
/**
 * O N (de 1 a 999).
 */
numero: number, 
/**
 * Dias, semanas ou meses.
 */
unidade: Unidade, };

export type Precisao = "endereco" | "cidade";

export type PrecoSinapi = { 
/**
 * "insumo" ou "composicao".
 */
tipo: string, 
/**
 * O código da Caixa.
 */
codigo: string, 
/**
 * A descrição.
 */
descricao: string, 
/**
 * A unidade.
 */
unidade?: string | null, 
/**
 * O preço na UF escolhida (vazio: a Caixa não publicou para ela).
 */
preco: string | null, };

export type Predio = { 
/**
 * O tipo no mapa ("residential", "commercial", "industrial", "yes" = sem tipo).
 */
tipo: string, 
/**
 * O nome, quando o mapa tem.
 */
nome?: string | null, 
/**
 * A área do contorno, em m² (a projeção do telhado).
 */
area_m2: number, 
/**
 * O número de andares, quando o mapa tem.
 */
andares?: number | null, 
/**
 * O ponto está dentro do contorno (senão, é o prédio mais perto).
 */
contem_o_ponto: boolean, 
/**
 * O prédio no OpenStreetMap (para conferir).
 */
link: string, };

export type Previa = { 
/**
 * As parcelas.
 */
parcelas: Array<NovaParcela>, 
/**
 * As contas.
 */
totais: TotaisContrato, };

export type PreviaLegado = { 
/**
 * Contratos ativos que ainda não acabaram.
 */
contratos: number, 
/**
 * Contas em aberto.
 */
titulos: number, };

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

export type ProjetoArquivar = { 
/**
 * Id.
 */
id: number, 
/**
 * `true` arquiva.
 */
arquivar: boolean, };

export type ProjetoCalcular = { 
/**
 * Id.
 */
id: number, 
/**
 * As etapas como estão na tela.
 */
etapas: Array<Etapa>, };

export type ProjetoCompleto = { 
/**
 * O resumo.
 */
resumo: ResumoProjeto, 
/**
 * As etapas como gravadas.
 */
cronograma: Array<Etapa>, 
/**
 * As datas calculadas.
 */
calculo: Calculo, 
/**
 * Os orçamentos, contratos e OS do projeto.
 */
itens: Array<ItemProjeto>, 
/**
 * Por que parou, terminou ou foi cancelado ({status, motivo, em}).
 */
motivo: Record<string, unknown> | null, 
/**
 * Para quais situações dá para ir.
 */
proximas: Array<StatusProjeto>, };

export type ProjetoCronograma = { 
/**
 * Id.
 */
id: number, 
/**
 * As etapas.
 */
etapas: Array<Etapa>, };

export type ProjetoDe = { 
/**
 * `orcamento`, `contrato` ou `os`.
 */
tipo: string, 
/**
 * O id do item.
 */
id: number, };

export type ProjetoDesligar = { 
/**
 * O projeto.
 */
id: number, 
/**
 * `orcamento`, `contrato` ou `os`.
 */
tipo: string, 
/**
 * O id do item.
 */
alvo_id: number, };

export type ProjetoDoContrato = { 
/**
 * O contrato.
 */
contrato_id: number, };

export type ProjetoLigar = { 
/**
 * O projeto.
 */
id: number, 
/**
 * `orcamento`, `contrato` ou `os`.
 */
tipo: string, 
/**
 * O id do item.
 */
alvo_id: number, };

export type ProjetoLinhaBase = { 
/**
 * Id.
 */
id: number, };

export type ProjetoListar = { 
/**
 * Parte do título, do código, do cliente ou do local.
 */
busca?: string | null, 
/**
 * Uma situação.
 */
status?: string | null, 
/**
 * Um cliente.
 */
parceiro_id?: number | null, 
/**
 * Só os arquivados.
 */
arquivados?: boolean | null, };

export type ProjetoMapa = { 
/**
 * Também os concluídos e cancelados (sem isto, só os abertos).
 */
todos?: boolean | null, };

export type ProjetoPainel = Record<symbol, never>;

export type ProjetoResultado = { 
/**
 * O projeto.
 */
id: number, };

export type ProjetoSalvar = { 
/**
 * Id; vazio = novo.
 */
id?: number | null, 
/**
 * A ficha.
 */
dados: DadosProjeto, };

export type ProjetoSituacao = { 
/**
 * Id.
 */
id: number, 
/**
 * Para qual.
 */
status: StatusProjeto, 
/**
 * O motivo.
 */
motivo?: string | null, 
/**
 * Ao concluir: quando entregou (vazio = hoje).
 */
entregue_em?: string | null, };

export type ProjetoVer = { 
/**
 * Id.
 */
id: number, };

export type RaioXObra = { 
/**
 * O resumo da obra, em poucas frases.
 */
resumo: string, 
/**
 * O que pede atenção.
 */
atencao: Array<string>, 
/**
 * As perguntas para a próxima visita.
 */
perguntas: Array<string>, 
/**
 * As evidências numeradas.
 */
evidencias: Array<EvidenciaObra>, 
/**
 * Por que saiu sem a IA (a IA desligada ou sem resposta); nada quando veio da IA ou foi pedido sem ela.
 */
aviso?: string | null, };

export type RaioXObraGravado = { 
/**
 * O id.
 */
id: number, 
/**
 * `ia` ou `regras`.
 */
origem: string, 
/**
 * Quando foi gerado.
 */
gerado_em: string, 
/**
 * O conteúdo.
 */
dados: RaioXObra, };

export type Reajuste = { 
/**
 * O índice usado (vazio = o do contrato).
 */
indice: IndiceReajuste | null, 
/**
 * O % acumulado (pode ser negativo, como o IGP-M em alguns anos).
 */
percentual: string, 
/**
 * A partir de quando vale (vazio = a data-base do contrato).
 */
a_partir_de: string | null, 
/**
 * Observação (o período do índice, por exemplo).
 */
obs: string | null, };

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

export type Recusa = { 
/**
 * Motivo.
 */
motivo: MotivoRecusa, 
/**
 * Observação (o que o cliente disse).
 */
obs: string | null, 
/**
 * Quando (vazio = hoje).
 */
em: string | null, };

export type RegimeTributario = "mei" | "simples" | "presumido" | "real";

export type RelatorioDaObra = { 
/**
 * O PDF em endereço `data:application/pdf;base64,…`.
 */
pdf: string, 
/**
 * O nome do arquivo ("relatorio-obra-INS-2026-0001.pdf").
 */
nome: string, };

export type RelatorioVistorias = { 
/**
 * O PDF como `data:application/pdf;base64,…`.
 */
pdf: string, 
/**
 * O nome do arquivo ("vistorias-2026-12-01-a-2026-12-31.pdf").
 */
nome: string, 
/**
 * Quantas vistorias entraram.
 */
vistorias: number, };

export type Renovacao = { 
/**
 * O fim novo (vazio = 12 meses depois do fim atual).
 */
novo_fim: string | null, 
/**
 * Reajuste aplicado no novo período (em %, vazio = sem reajuste).
 */
reajuste: string | null, 
/**
 * Observação.
 */
obs: string | null, };

export type Responsavel = "dono" | "obra";

export type Resposta = "conforme" | "nao_conforme" | "nao_se_aplica" | "informado";

export type RespostaPendencia = { 
/**
 * A pendência.
 */
pendencia_id: number, 
/**
 * `true` = corrigido; `false` = ainda pendente.
 */
corrigida: boolean, 
/**
 * A observação.
 */
observacao: string | null, 
/**
 * As fotos novas.
 */
fotos: Array<FotoInspecao>, 
/**
 * O responsável trocado nesta visita (F18-R01); sem nada, fica o que estava.
 */
responsavel?: Responsavel | null, };

export type ResultadoAceitarTudo = { 
/**
 * Quantas entraram.
 */
aceitas: number, 
/**
 * As que ficaram esperando, com o motivo.
 */
falharam: Array<FalhaMudanca>, };

export type ResultadoContrato = { 
/**
 * Parcelas com vencimento até hoje (o que já devia ter sido cobrado).
 */
faturado: string, 
/**
 * Recebido dessas parcelas (vazio sem o Financeiro ligado).
 */
recebido: string | null, 
/**
 * Custo das OS do contrato que não foram canceladas (horas e materiais).
 */
custo_os: string, 
/**
 * Horas apontadas nessas OS.
 */
horas: string, 
/**
 * OS concluídas / todas as não canceladas.
 */
os_concluidas: number, 
/**
 * OS não canceladas.
 */
os_total: number, 
/**
 * Faturado − custo das OS.
 */
resultado: string, 
/**
 * Resultado ÷ faturado, em % (vazio sem faturamento).
 */
margem: string | null, };

export type ResultadoProjeto = { 
/**
 * O valor previsto na ficha do projeto.
 */
valor_previsto: string | null, 
/**
 * Contratado: todas as parcelas dos contratos + o valor a faturar das OS fora de contrato +
 * as receitas lançadas no projeto (com o Financeiro).
 */
contratado: string, 
/**
 * O que já venceu disso até hoje.
 */
faturado: string, 
/**
 * Recebido (vazio sem o Financeiro ligado).
 */
recebido: string | null, 
/**
 * Custo das OS não canceladas (horas pelo custo da hora e materiais).
 */
custo_os: string, 
/**
 * Horas apontadas.
 */
horas: string, 
/**
 * OS concluídas.
 */
os_concluidas: number, 
/**
 * OS não canceladas.
 */
os_total: number, 
/**
 * Despesas lançadas no projeto (vazio sem o Financeiro).
 */
despesas: string | null, 
/**
 * Delas, já pagas.
 */
despesas_pagas: string | null, 
/**
 * Contratado − custo das OS − despesas.
 */
resultado: string, 
/**
 * Resultado ÷ contratado, em %.
 */
margem: string | null, 
/**
 * Os títulos do projeto no Financeiro (vazio sem ele).
 */
financeiro: FinanceiroProjeto | null, };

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

export type ResumoContrato = { 
/**
 * Id.
 */
id: number, 
/**
 * Código.
 */
codigo: string, 
/**
 * Título.
 */
titulo: string, 
/**
 * Avulso ou recorrente.
 */
tipo: TipoContrato, 
/**
 * Status.
 */
status: StatusContrato, 
/**
 * Cliente.
 */
parceiro_nome: string, 
/**
 * Id do cliente (a ficha do cliente filtra por ele, F3-R04).
 */
parceiro_id: number, 
/**
 * Hoje.
 */
inicio: string, 
/**
 * Fim.
 */
fim: string | null, 
/**
 * Recorrente: o valor do período; avulso: o total combinado.
 */
valor: string, 
/**
 * O período, em meses (recorrente).
 */
periodicidade_meses: number, 
/**
 * O que pede atenção.
 */
avisos: Avisos, };

export type ResumoDocumento = { 
/**
 * Id.
 */
id: number, 
/**
 * Código (DOC-2026-0001).
 */
codigo: string, 
/**
 * A ficha.
 */
dados: DadosDocumento, 
/**
 * `valido`, `vencendo` (30 dias), `vencido` ou `sem_validade`.
 */
situacao: string, 
/**
 * De quem é, para mostrar ("CTR-2026-0003 · Condomínio Exemplo"); vazio = a empresa.
 */
alvo_nome: string | null, 
/**
 * Quantas revisões.
 */
revisoes: number, 
/**
 * O nome do arquivo que vale.
 */
arquivo: string | null, 
/**
 * Arquivado.
 */
arquivado: boolean, };

export type ResumoEquipamento = { 
/**
 * Id.
 */
id: number, 
/**
 * Código (EQP-2026-0001).
 */
codigo: string, 
/**
 * Como o RT chama o equipamento.
 */
identificacao: string, 
/**
 * O tipo.
 */
tipo_id: number, 
/**
 * O nome do tipo.
 */
tipo_nome: string, 
/**
 * O cliente (a locadora).
 */
parceiro_id: number, 
/**
 * O nome do cliente.
 */
parceiro_nome: string, 
/**
 * O número de série.
 */
numero_serie: string | null, 
/**
 * A obra atual (vazia = fora de obra).
 */
obra_id: number | null, 
/**
 * O nome da obra atual.
 */
obra_nome: string | null, 
/**
 * A construtora da obra atual.
 */
construtora: string | null, 
/**
 * A liberação inicial na obra atual.
 */
liberacao_inicial: string | null, 
/**
 * A periodicidade na obra atual.
 */
periodicidade: Periodicidade | null, 
/**
 * A última inspeção feita na obra atual.
 */
ultima_inspecao: string | null, 
/**
 * A próxima inspeção (vazia = fora de obra).
 */
proxima: string | null, 
/**
 * A situação do prazo: atrasada, próxima (dentro do aviso) ou depois.
 */
situacao: Situacao | null, 
/**
 * Arquivado.
 */
arquivado: boolean, };

export type ResumoInspecao = { 
/**
 * Id.
 */
id: number, 
/**
 * Código (INS-2026-0001).
 */
codigo: string, 
/**
 * O equipamento.
 */
equipamento_id: number, 
/**
 * A obra.
 */
obra_id: number, 
/**
 * O nome da obra.
 */
obra_nome: string, 
/**
 * O dia.
 */
data: string, 
/**
 * Quantos itens conformes.
 */
conformes: number, 
/**
 * Quantos não conformes.
 */
nao_conformes: number, 
/**
 * Quantos não se aplicam.
 */
nao_se_aplica: number, 
/**
 * O documento do cliente com o PDF.
 */
documento_id: number | null, 
/**
 * celular ou erp.
 */
origem: string, 
/**
 * Arquivada.
 */
arquivada: boolean, };

export type ResumoLegado = { 
/**
 * Clientes cadastrados ou atualizados.
 */
clientes: number, 
/**
 * Contratos criados (rascunho).
 */
contratos: number, 
/**
 * Contratos deixados de fora (encerrados, cancelados ou já acabados), com o porquê.
 */
contratos_fora: Array<string>, 
/**
 * Contas em aberto levadas ao Financeiro.
 */
titulos: number, 
/**
 * Contas que não foram (pagas, canceladas, ou sem o Financeiro), quantas.
 */
titulos_fora: number, 
/**
 * Já importados antes (não repetem).
 */
repetidos: number, };

export type ResumoMudanca = { 
/**
 * Id.
 */
id: number, 
/**
 * A mudança como veio.
 */
mudanca: MudancaCampo, 
/**
 * O texto da lista ("Obra nova: Residencial Exemplo").
 */
descricao: string, 
/**
 * De quem é: o equipamento e a obra pelos nomes ("Elevador 3 → Residencial Exemplo").
 */
onde?: string | null, 
/**
 * Quando o RT fez no celular.
 */
feita_em: string, 
/**
 * espera, aceita ou recusada.
 */
situacao: string, 
/**
 * O id gravado no ERP (aceita).
 */
resultado_id?: number | null, 
/**
 * As mudanças (ids) que precisam ser aceitas antes desta.
 */
espera_por: Array<number>, 
/**
 * As fichas parecidas (só nas coisas novas que esperam).
 */
parecidas: Array<Parecida>, };

export type ResumoObra = { 
/**
 * Id.
 */
id: number, 
/**
 * A ficha.
 */
dados: DadosObra, 
/**
 * Quantos equipamentos estão nela agora.
 */
equipamentos: number, 
/**
 * Arquivada.
 */
arquivada: boolean, 
/**
 * O que a última conferência no CNO achou (F9-R02); vazio sem número ou antes da primeira conferência.
 */
no_cno?: NoCno | null, };

export type ResumoOrcamento = { 
/**
 * Id.
 */
id: number, 
/**
 * Código.
 */
codigo: string, 
/**
 * Revisão.
 */
revisao: number, 
/**
 * Título.
 */
titulo: string, 
/**
 * Status.
 */
status: StatusOrcamento, 
/**
 * Enviado e vencido.
 */
vencido: boolean, 
/**
 * Cliente.
 */
parceiro_nome: string, 
/**
 * Id do cliente (a ficha do cliente filtra por ele, F3-R04).
 */
parceiro_id: number, 
/**
 * Data.
 */
data: string, 
/**
 * Válido até.
 */
valido_ate: string, 
/**
 * O valor: o aceito; senão o da opção recomendada (ou da primeira).
 */
valor: string, 
/**
 * Quantas opções.
 */
opcoes: number, };

export type ResumoOs = { 
/**
 * Id.
 */
id: number, 
/**
 * Código.
 */
codigo: string, 
/**
 * Título.
 */
titulo: string, 
/**
 * De onde veio.
 */
origem: OrigemOs, 
/**
 * Status.
 */
status: StatusOs, 
/**
 * Cliente.
 */
parceiro_nome: string, 
/**
 * Id do cliente (a ficha do cliente filtra por ele, F3-R04).
 */
parceiro_id: number, 
/**
 * Contrato.
 */
contrato_codigo: string | null, 
/**
 * Quando.
 */
data_prevista: string | null, 
/**
 * Hora.
 */
hora_prevista: string | null, 
/**
 * Quem vai.
 */
responsavel: string | null, 
/**
 * Pendente e atrasada.
 */
atrasada: boolean, 
/**
 * Quanto cobrar.
 */
valor_a_faturar: string | null, };

export type ResumoParceiro = { 
/**
 * Id.
 */
id: number, 
/**
 * pj ou pf.
 */
tipo_pessoa: string, 
/**
 * CNPJ ou CPF.
 */
documento: string | null, 
/**
 * Razão social ou nome.
 */
nome: string, 
/**
 * Nome fantasia.
 */
nome_fantasia: string | null, 
/**
 * É cliente.
 */
cliente: boolean, 
/**
 * É fornecedor.
 */
fornecedor: boolean, 
/**
 * Telefone.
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
 * UF.
 */
uf: string | null, 
/**
 * Nome do contato principal.
 */
contato_principal: string | null, 
/**
 * Quando foi arquivado.
 */
arquivado_em: string | null, };

export type ResumoProjeto = { 
/**
 * Id.
 */
id: number, 
/**
 * Código (PRJ-2026-0001).
 */
codigo: string, 
/**
 * Situação.
 */
status: StatusProjeto, 
/**
 * A ficha.
 */
dados: DadosProjeto, 
/**
 * O nome do cliente.
 */
parceiro_nome: string, 
/**
 * Entregue em.
 */
entregue_em: string | null, 
/**
 * Começo pelo cronograma (ou o da ficha).
 */
inicio: string | null, 
/**
 * Fim pelo cronograma.
 */
fim: string | null, 
/**
 * % feito pelo cronograma.
 */
percentual: number, 
/**
 * Etapas atrasadas.
 */
etapas_atrasadas: number, 
/**
 * Etapas no cronograma.
 */
etapas: number, 
/**
 * Atrasado: a entrega combinada passou (ou o cronograma passa dela) e não foi entregue.
 */
atrasado: boolean, 
/**
 * Arquivado.
 */
arquivado: boolean, };

export type ResumoServico = { 
/**
 * Id.
 */
id: number, 
/**
 * Código.
 */
codigo: string | null, 
/**
 * Nome.
 */
nome: string, 
/**
 * Categoria.
 */
categoria: string | null, 
/**
 * Como é cobrado.
 */
unidade: UnidadeServico, 
/**
 * Preço base.
 */
preco_base: string | null, 
/**
 * Custo pela composição.
 */
custo: string, 
/**
 * Margem sobre o preço base, em %.
 */
margem_percentual: string | null, 
/**
 * Exige ART.
 */
exige_art: boolean, 
/**
 * Recorrente.
 */
recorrente: boolean, 
/**
 * Quantos avisos o custo tem (ART sem taxa, preço abaixo do custo…).
 */
avisos: number, 
/**
 * Quando foi arquivado.
 */
arquivado_em: string | null, };

export type Retencoes = { 
/**
 * ISS retido pelo tomador (2 a 5 %).
 */
iss: string | null, 
/**
 * INSS (11 % na cessão de mão de obra).
 */
inss: string | null, 
/**
 * IR na fonte (1,5 % em serviços profissionais).
 */
ir: string | null, 
/**
 * PIS, COFINS e CSLL na fonte (4,65 %).
 */
pcc: string | null, };

export type Revisao = { 
/**
 * Id.
 */
id: number, 
/**
 * Número da revisão.
 */
revisao: number, 
/**
 * Status.
 */
status: string, };

export type RevisaoDocumento = { 
/**
 * Id.
 */
id: number, 
/**
 * Número (1, 2, 3…; a maior é a que vale).
 */
revisao: number, 
/**
 * O SHA-256 do arquivo no cofre.
 */
sha256: string, 
/**
 * A extensão.
 */
extensao: string, 
/**
 * O nome original do arquivo.
 */
nome_arquivo: string, 
/**
 * Tamanho em bytes.
 */
tamanho: number, 
/**
 * O que mudou nesta revisão.
 */
observacao: string | null, 
/**
 * Quando foi anexada.
 */
criado_em: string, };

export type Saida = { 
/**
 * O id do aviso (contrato v1).
 */
id: string, 
/**
 * `proposta`, `contrato`, `os` ou `fatura`.
 */
tipo: string, 
/**
 * O código no ERP.
 */
referencia: string, 
/**
 * Os dados.
 */
dados: unknown, 
/**
 * Quando foi criado.
 */
criado_em: string, 
/**
 * Quando o Eng CRM recebeu.
 */
enviado_em: string | null, 
/**
 * `recebido`, `repetido` ou `erro`.
 */
situacao: string | null, 
/**
 * O texto do Eng CRM.
 */
texto: string | null, };

export type Servico = { 
/**
 * Id.
 */
id: number, 
/**
 * Os dados editáveis.
 */
dados: DadosServico, 
/**
 * O custo pela composição, com os valores atuais das horas.
 */
custo: CustoServico, 
/**
 * Quando foi arquivado.
 */
arquivado_em: string | null, };

export type ServicoArquivar = { 
/**
 * Id.
 */
id: number, 
/**
 * `true` arquiva; `false` volta a ativar.
 */
arquivar: boolean, };

export type ServicoCusto = { 
/**
 * Os dados como estão na tela.
 */
dados: DadosServico, };

export type ServicoListar = { 
/**
 * Parte do nome, do código ou da categoria.
 */
busca?: string | null, 
/**
 * Os arquivados no lugar dos ativos.
 */
arquivados?: boolean | null, };

export type ServicoModelos = Record<symbol, never>;

export type ServicoSalvar = { 
/**
 * Id; vazio = novo.
 */
id?: number | null, 
/**
 * Os dados, com checklist, documentos e composição.
 */
dados: DadosServico, };

export type ServicoVer = { 
/**
 * Id.
 */
id: number, };

export type SinapiBuscar = { 
/**
 * O código ou as palavras da descrição.
 */
texto: string, 
/**
 * A UF do preço.
 */
uf: string, 
/**
 * Com desoneração da folha.
 */
desonerado: boolean, 
/**
 * "insumo", "composicao" ou vazio (os dois).
 */
tipo?: string | null, };

export type SinapiEstado = Record<symbol, never>;

export type SinapiImportar = { 
/**
 * O arquivo escolhido.
 */
arquivo: ArquivoSinapi, };

export type SistemaAbrir = { 
/**
 * O endereço.
 */
url: string, };

export type SistemaAbrirPasta = { 
/**
 * Caminho completo.
 */
caminho: string, };

export type SistemaStatus = Record<symbol, never>;

export type Situacao = "atrasada" | "proxima" | "depois" | "feita";

export type SituacaoComplemento = { 
/**
 * A pasta dele existe.
 */
instalado: boolean, 
/**
 * Está ligado e respondendo.
 */
ligado: boolean, 
/**
 * A versão (do manifesto).
 */
versao: string | null, 
/**
 * Por que não ligou.
 */
erro: string | null, 
/**
 * Traz telas para a janela do ERP.
 */
telas: boolean, };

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

export type SituacaoItem = "pendente" | "ok" | "nao_ok" | "nao_se_aplica";

export type SituacaoMudanca = { 
/**
 * O identificador que o celular deu.
 */
uuid: string, 
/**
 * espera, aceita ou recusada.
 */
situacao: string, 
/**
 * O id provisório da coisa nova (nas mudanças "nova").
 */
local_id?: number | null, 
/**
 * O id gravado no ERP (aceita): o celular troca o provisório por ele.
 */
resultado_id?: number | null, };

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

export type Socio = { 
/**
 * Nome.
 */
nome: string, 
/**
 * Qualificação na sociedade (administrador, sócio…)
 */
qualificacao: string | null, };

export type StatusContrato = "rascunho" | "ativo" | "encerrado" | "cancelado";

export type StatusErp = { 
/**
 * Versão do Eng ERP.
 */
versao: string, 
/**
 * Ligando o banco agora.
 */
iniciando: boolean, 
/**
 * Etapa da partida.
 */
etapa: string | null, 
/**
 * O banco está conectado.
 */
conectado: boolean, 
/**
 * Por que o banco não ligou.
 */
erro: string | null, 
/**
 * A conexão (sem a senha).
 */
conexao: ConexaoVisivel | null, 
/**
 * Espaço livre no disco do banco.
 */
disco: SituacaoDisco | null, 
/**
 * Pasta dos arquivos do ERP (backups, documentos).
 */
pasta_arquivos: string, };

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

export type StatusOrcamento = "rascunho" | "enviado" | "aceito" | "recusado" | "substituido";

export type StatusOs = "aberta" | "em_execucao" | "concluida" | "cancelada";

export type StatusProjeto = "planejado" | "em_andamento" | "pausado" | "concluido" | "cancelado";

export type Sugestao<T> = { 
/**
 * O que se sugere.
 */
valor: T, 
/**
 * Feita pela IA (falso: pelo caminho sem IA).
 */
com_ia: boolean, 
/**
 * O que a tela deve dizer (IA não instalada, a IA falhou…).
 */
aviso: string | null, };

export type SugestaoApresentacao = { 
/**
 * O orçamento.
 */
id: number, };

export type SugestaoItens = { 
/**
 * O pedido, como o cliente escreveu.
 */
pedido: string, };

export type SugestaoNota = { 
/**
 * O nome do arquivo.
 */
nome: string, 
/**
 * O conteúdo em base64.
 */
conteudo: string, };

export type SugestaoRelato = { 
/**
 * A OS.
 */
id: number, };

export type SugestaoResumoContrato = { 
/**
 * O contrato.
 */
id: number, };

export type TelaComplemento = { 
/**
 * O módulo JavaScript (exporta `montar(elemento, contexto)`).
 */
js: string, 
/**
 * O CSS.
 */
css: string | null, };

export type TelaIntegracao = { 
/**
 * A conexão.
 */
conexao: Conexao, 
/**
 * Já tem chave gravada (a chave não volta para a tela).
 */
tem_chave: boolean, 
/**
 * A caixa de entrada (pendentes primeiro).
 */
entradas: Array<Entrada>, 
/**
 * Pedidos pendentes.
 */
pendentes: number, 
/**
 * Os últimos avisos mandados.
 */
saidas: Array<Saida>, };

export type TemaGuardado = { 
/**
 * Id.
 */
id: number, 
/**
 * O nome ("Laudos da JF").
 */
nome: string, 
/**
 * A cor principal e a letra de cada parte.
 */
dados: TemaRelatorio, 
/**
 * Arquivado.
 */
arquivado: boolean, };

export type TemaRelatorio = { 
/**
 * A cor principal, `#rrggbb`.
 */
cor: string, 
/**
 * Os títulos.
 */
titulos: EstiloTexto, 
/**
 * Os subtítulos.
 */
subtitulos: EstiloTexto, 
/**
 * O texto comum.
 */
texto: EstiloTexto, };

export type TipoCampo = "texto" | "numero" | "data" | "escolha";

export type TipoContrato = "avulso" | "recorrente";

export type TipoCustoHora = "proprio" | "terceiro";

export type TipoDependencia = "ti" | "ii" | "tt";

export type TipoDocumento = "gera" | "exige";

export type TipoEquipamento = { 
/**
 * Id.
 */
id: number, 
/**
 * A ficha.
 */
dados: DadosTipo, 
/**
 * Quantos equipamentos em uso são deste tipo.
 */
equipamentos: number, 
/**
 * Arquivado.
 */
arquivado: boolean, };

export type TipoItemCusto = "hora" | "deslocamento" | "material" | "equipamento" | "terceiro" | "art" | "outro";

export type TipoNoCampo = { 
/**
 * Id.
 */
id: number, 
/**
 * A ficha (o checklist modelo e a periodicidade padrão).
 */
dados: DadosTipo, };

export type TipoPessoa = "pj" | "pf";

export type TipoUsado = { 
/**
 * O que se grava (`art`, ou o nome escrito, "Boleto").
 */
valor: string, 
/**
 * O nome para mostrar.
 */
rotulo: string, 
/**
 * Escrito pela pessoa (não vem no ERP).
 */
proprio: boolean, };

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

export type TotaisContrato = { 
/**
 * Soma das parcelas previstas (no rascunho, da prévia).
 */
total: string, 
/**
 * O total menos as retenções na nota.
 */
liquido: string, 
/**
 * Previstas com vencimento antes de hoje (a cobrar; o Financeiro dá baixa na 0.6).
 */
vencido: string, 
/**
 * Previstas de hoje em diante (e as sem data).
 */
a_vencer: string, 
/**
 * O valor aceito no orçamento de origem (para comparar com o total).
 */
valor_aceite: string | null, };

export type TotaisItem = { 
/**
 * Custo de uma unidade (pela composição).
 */
custo_unitario: string, 
/**
 * Preço sugerido de uma unidade (margem e impostos do orçamento).
 */
preco_sugerido: string, 
/**
 * Preço mínimo de uma unidade (só paga custo e impostos).
 */
preco_minimo: string, 
/**
 * Preço de uma unidade que vale (o escolhido ou o sugerido).
 */
preco_unitario: string, 
/**
 * Custo do item (custo unitário × quantidade).
 */
custo_total: string, 
/**
 * Preço do item (preço unitário × quantidade).
 */
preco_total: string, 
/**
 * O preço escolhido está abaixo do mínimo (dá prejuízo).
 */
abaixo_do_minimo: boolean, };

export type TotaisOpcao = { 
/**
 * A conta de cada item, na ordem.
 */
itens: Array<TotaisItem>, 
/**
 * Custo da opção.
 */
custo: string, 
/**
 * Preço da opção (o que o cliente paga).
 */
preco: string, 
/**
 * Imposto sobre o preço.
 */
impostos: string, 
/**
 * Lucro: preço − imposto − custo.
 */
lucro: string, 
/**
 * Lucro ÷ preço, em % (vazio sem preço).
 */
margem_percentual: string | null, 
/**
 * Horas de trabalho da opção.
 */
horas: string, 
/**
 * O que merece atenção (item abaixo do mínimo, item sem custo, ART sem taxa…).
 */
avisos: Array<string>, };

export type TotaisVistorias = { 
/**
 * Vistorias.
 */
vistorias: number, 
/**
 * Equipamentos diferentes.
 */
equipamentos: number, 
/**
 * Itens não conformes.
 */
nao_conformes: number, 
/**
 * Pendências que abriram.
 */
pendencias_abertas: number, 
/**
 * Pendências corrigidas.
 */
pendencias_corrigidas: number, };

export type Unidade = "dias" | "semanas" | "meses";

export type UnidadeServico = "servico" | "mes" | "visita" | "hora" | "metro" | "metro_quadrado" | "ponto" | "unidade";

export type Verificacao = { 
/**
 * O que conferir ou fazer.
 */
texto: string, 
/**
 * Não dá para concluir com ele pendente.
 */
obrigatorio: boolean, 
/**
 * Como ficou.
 */
situacao: SituacaoItem, 
/**
 * Observação (a medição, o que foi visto).
 */
obs: string | null, 
/**
 * O serviço do catálogo de onde veio (para agrupar no relatório).
 */
servico: string | null, };

export type VistoriaNaLista = { 
/**
 * O id da inspeção.
 */
id: number, 
/**
 * O código (INS-2026-0001).
 */
codigo: string, 
/**
 * O dia.
 */
data: string, 
/**
 * O equipamento.
 */
equipamento_id: number, 
/**
 * Como o RT chama o equipamento ("Elevador 3").
 */
equipamento: string, 
/**
 * O tipo do equipamento.
 */
tipo: string, 
/**
 * O cliente (a locadora).
 */
parceiro_id: number, 
/**
 * O nome do cliente.
 */
cliente: string, 
/**
 * A obra.
 */
obra_id: number, 
/**
 * O nome da obra.
 */
obra: string, 
/**
 * O RT no dia.
 */
rt_nome: string | null, 
/**
 * Itens conformes.
 */
conformes: number, 
/**
 * Itens não conformes.
 */
nao_conformes: number, 
/**
 * Itens que não se aplicam.
 */
nao_se_aplica: number, 
/**
 * Pendências que abriram nesta vistoria.
 */
pendencias_abertas: number, 
/**
 * Pendências corrigidas nesta vistoria.
 */
pendencias_corrigidas: number, };

/** Cada comando tipado: o que a tela manda e o que volta. */
export interface Comandos {
  assistente_executar: { entrada: AssistenteExecutar; saida: ExecucaoPrumo };
  assistente_passo: { entrada: AssistentePasso; saida: PassoPrumo };
  auditoria_de: { entrada: AuditoriaDe; saida: Array<MudancaFicha> };
  backup_fazer: { entrada: BackupFazer; saida: Backups };
  backup_listar: { entrada: BackupListar; saida: Backups };
  campo_dados: { entrada: CampoDados; saida: DadosCampo };
  campo_mudanca_aceitar: { entrada: CampoMudancaAceitar; saida: number };
  campo_mudanca_recusar: { entrada: CampoMudancaRecusar; saida: number };
  campo_mudancas_aceitar_tudo: { entrada: CampoMudancasAceitarTudo; saida: ResultadoAceitarTudo };
  campo_mudancas_listar: { entrada: CampoMudancasListar; saida: Array<ResumoMudanca> };
  campo_salvar: { entrada: CampoSalvar; saida: PareamentoCampo };
  campo_ver: { entrada: CampoVer; saida: PareamentoCampo };
  complemento_ligar: { entrada: ComplementoLigar; saida: SituacaoComplemento };
  complemento_status: { entrada: ComplementoStatus; saida: SituacaoComplemento };
  complemento_tela: { entrada: ComplementoTela; saida: TelaComplemento };
  contrato_aditivo: { entrada: ContratoAditivo; saida: ContratoCompleto };
  contrato_arquivar: { entrada: ContratoArquivar; saida: null };
  contrato_ativar: { entrada: ContratoAtivar; saida: ContratoCompleto };
  contrato_do_orcamento: { entrada: ContratoDoOrcamento; saida: DadosContrato };
  contrato_documento: { entrada: ContratoDocumento; saida: string };
  contrato_listar: { entrada: ContratoListar; saida: Array<ResumoContrato> };
  contrato_novo: { entrada: ContratoNovo; saida: DadosContrato };
  contrato_painel: { entrada: ContratoPainel; saida: Painel };
  contrato_previa: { entrada: ContratoPrevia; saida: Previa };
  contrato_reajustar: { entrada: ContratoReajustar; saida: ContratoCompleto };
  contrato_renovar: { entrada: ContratoRenovar; saida: ContratoCompleto };
  contrato_salvar: { entrada: ContratoSalvar; saida: ContratoCompleto };
  contrato_terminar: { entrada: ContratoTerminar; saida: ContratoCompleto };
  contrato_ver: { entrada: ContratoVer; saida: ContratoCompleto };
  crm_conversar: { entrada: CrmConversar; saida: Conversa };
  crm_empresa: { entrada: CrmEmpresa; saida: EmpresaDoCrm };
  crm_importar_legado: { entrada: CrmImportarLegado; saida: ResumoLegado };
  crm_previa_legado: { entrada: CrmPreviaLegado; saida: PreviaLegado | null };
  custo_hora_arquivar: { entrada: CustoHoraArquivar; saida: CustoHora };
  custo_hora_listar: { entrada: CustoHoraListar; saida: Array<CustoHora> };
  custo_hora_salvar: { entrada: CustoHoraSalvar; saida: CustoHora };
  documento_abrir: { entrada: DocumentoAbrir; saida: null };
  documento_anexar: { entrada: DocumentoAnexar; saida: DocumentoCompleto };
  documento_arquivar: { entrada: DocumentoArquivar; saida: DocumentoCompleto };
  documento_conteudo: { entrada: DocumentoConteudo; saida: ConteudoArquivo };
  documento_listar: { entrada: DocumentoListar; saida: Array<ResumoDocumento> };
  documento_painel: { entrada: DocumentoPainel; saida: PainelDocumentos };
  documento_pendentes: { entrada: DocumentoPendentes; saida: Array<DocumentoPedido> };
  documento_salvar: { entrada: DocumentoSalvar; saida: DocumentoCompleto };
  documento_tipos: { entrada: DocumentoTipos; saida: Array<TipoUsado> };
  documento_ver: { entrada: DocumentoVer; saida: DocumentoCompleto };
  empresa_salvar: { entrada: EmpresaSalvar; saida: Empresa };
  empresa_ver: { entrada: EmpresaVer; saida: Empresa };
  equipamento_ajustes_salvar: { entrada: EquipamentoAjustesSalvar; saida: Ajustes };
  equipamento_ajustes_ver: { entrada: EquipamentoAjustesVer; saida: Ajustes };
  equipamento_arquivar: { entrada: EquipamentoArquivar; saida: EquipamentoCompleto };
  equipamento_checklist_para_tipo: { entrada: EquipamentoChecklistParaTipo; saida: TipoEquipamento };
  equipamento_checklist_salvar: { entrada: EquipamentoChecklistSalvar; saida: EquipamentoCompleto };
  equipamento_corrigir_obra: { entrada: EquipamentoCorrigirObra; saida: EquipamentoCompleto };
  equipamento_imagem_arquivar: { entrada: EquipamentoImagemArquivar; saida: ImagemRelatorio };
  equipamento_imagem_guardar: { entrada: EquipamentoImagemGuardar; saida: ImagemRelatorio };
  equipamento_imagem_listar: { entrada: EquipamentoImagemListar; saida: Array<ImagemRelatorio> };
  equipamento_inspecao_relatorio_da_obra: { entrada: EquipamentoInspecaoRelatorioDaObra; saida: RelatorioDaObra };
  equipamento_laudo_da_inspecao: { entrada: EquipamentoLaudoDaInspecao; saida: LaudoDaInspecao };
  equipamento_laudo_emitir: { entrada: EquipamentoLaudoEmitir; saida: Laudo };
  equipamento_laudo_listar: { entrada: EquipamentoLaudoListar; saida: Array<Laudo> };
  equipamento_laudo_previa: { entrada: EquipamentoLaudoPrevia; saida: string };
  equipamento_levar: { entrada: EquipamentoLevar; saida: EquipamentoCompleto };
  equipamento_listar: { entrada: EquipamentoListar; saida: Array<ResumoEquipamento> };
  equipamento_logo_cliente_salvar: { entrada: EquipamentoLogoClienteSalvar; saida: string | null };
  equipamento_logo_cliente_ver: { entrada: EquipamentoLogoClienteVer; saida: string | null };
  equipamento_modelo_arquivar: { entrada: EquipamentoModeloArquivar; saida: ModeloChecklist };
  equipamento_modelo_copiar: { entrada: EquipamentoModeloCopiar; saida: ModeloChecklist };
  equipamento_modelo_listar: { entrada: EquipamentoModeloListar; saida: Array<ModeloChecklist> };
  equipamento_modelo_previa: { entrada: EquipamentoModeloPrevia; saida: string };
  equipamento_modelo_prontos: { entrada: EquipamentoModeloProntos; saida: Array<ModeloPronto> };
  equipamento_modelo_salvar: { entrada: EquipamentoModeloSalvar; saida: ModeloChecklist };
  equipamento_modelo_usar_pronto: { entrada: EquipamentoModeloUsarPronto; saida: ModeloChecklist };
  equipamento_modelo_ver: { entrada: EquipamentoModeloVer; saida: ModeloChecklist };
  equipamento_retirar: { entrada: EquipamentoRetirar; saida: EquipamentoCompleto };
  equipamento_salvar: { entrada: EquipamentoSalvar; saida: EquipamentoCompleto };
  equipamento_tema_arquivar: { entrada: EquipamentoTemaArquivar; saida: TemaGuardado };
  equipamento_tema_listar: { entrada: EquipamentoTemaListar; saida: Array<TemaGuardado> };
  equipamento_tema_salvar: { entrada: EquipamentoTemaSalvar; saida: TemaGuardado };
  equipamento_tipo_arquivar: { entrada: EquipamentoTipoArquivar; saida: TipoEquipamento };
  equipamento_tipo_listar: { entrada: EquipamentoTipoListar; saida: Array<TipoEquipamento> };
  equipamento_tipo_salvar: { entrada: EquipamentoTipoSalvar; saida: TipoEquipamento };
  equipamento_ver: { entrada: EquipamentoVer; saida: EquipamentoCompleto };
  equipamento_vistorias: { entrada: EquipamentoVistorias; saida: PainelVistorias };
  equipamento_vistorias_relatorio: { entrada: EquipamentoVistoriasRelatorio; saida: RelatorioVistorias };
  financeiro_a_faturar: { entrada: FinanceiroAFaturar; saida: Array<Origem> };
  financeiro_sincronizar: { entrada: FinanceiroSincronizar; saida: ResultadoSincronizacao };
  financeiro_situacao: { entrada: FinanceiroSituacao; saida: Array<SituacaoOrigem> };
  ia_cancelar: { entrada: IaCancelar; saida: StatusIa };
  ia_configurar: { entrada: IaConfigurar; saida: StatusIa };
  ia_desligar: { entrada: IaDesligar; saida: StatusIa };
  ia_instalar: { entrada: IaInstalar; saida: StatusIa };
  ia_status: { entrada: IaStatus; saida: StatusIa };
  ia_usar_de_outro: { entrada: IaUsarDeOutro; saida: StatusIa };
  inspecao_agenda: { entrada: InspecaoAgenda; saida: Array<EventoAgenda> };
  inspecao_arquivar: { entrada: InspecaoArquivar; saida: InspecaoCompleta };
  inspecao_comecar: { entrada: InspecaoComecar; saida: ComecoInspecao };
  inspecao_foto: { entrada: InspecaoFoto; saida: string };
  inspecao_foto_guardar: { entrada: InspecaoFotoGuardar; saida: FotoInspecao };
  inspecao_ics: { entrada: InspecaoIcs; saida: string };
  inspecao_listar: { entrada: InspecaoListar; saida: Array<ResumoInspecao> };
  inspecao_painel: { entrada: InspecaoPainel; saida: PainelInspecoes };
  inspecao_registrar: { entrada: InspecaoRegistrar; saida: InspecaoCompleta };
  inspecao_ver: { entrada: InspecaoVer; saida: InspecaoCompleta };
  integracao_abrir_no_crm: { entrada: IntegracaoAbrirNoCrm; saida: null };
  integracao_cliente_do_crm: { entrada: IntegracaoClienteDoCrm; saida: number | null };
  integracao_criar_contrato: { entrada: IntegracaoCriarContrato; saida: number };
  integracao_criar_orcamento: { entrada: IntegracaoCriarOrcamento; saida: number };
  integracao_criar_os: { entrada: IntegracaoCriarOs; saida: number };
  integracao_descartar: { entrada: IntegracaoDescartar; saida: TelaIntegracao };
  integracao_reenviar: { entrada: IntegracaoReenviar; saida: TelaIntegracao };
  integracao_salvar: { entrada: IntegracaoSalvar; saida: TelaIntegracao };
  integracao_ver: { entrada: IntegracaoVer; saida: TelaIntegracao };
  mapa_clientes: { entrada: MapaClientes; saida: Mapa };
  mapa_localizar: { entrada: MapaLocalizar; saida: Localizados };
  obra_arquivar: { entrada: ObraArquivar; saida: ObraCompleta };
  obra_cno_conferir: { entrada: ObraCnoConferir; saida: EstadoCno };
  obra_cno_estado: { entrada: ObraCnoEstado; saida: EstadoCno };
  obra_cno_parar: { entrada: ObraCnoParar; saida: EstadoCno };
  obra_listar: { entrada: ObraListar; saida: Array<ResumoObra> };
  obra_lugar: { entrada: ObraLugar; saida: LugarDaObra };
  obra_lugar_antigas: { entrada: ObraLugarAntigas; saida: LugarDaObra };
  obra_lugar_atualizar: { entrada: ObraLugarAtualizar; saida: LugarDaObra };
  obra_lugar_ponto: { entrada: ObraLugarPonto; saida: LugarDaObra };
  obra_raio_x: { entrada: ObraRaioX; saida: RaioXObraGravado | null };
  obra_raio_x_gerar: { entrada: ObraRaioXGerar; saida: RaioXObraGravado };
  obra_salvar: { entrada: ObraSalvar; saida: ObraCompleta };
  obra_satelite: { entrada: ObraSatelite; saida: CamadaSatelite };
  obra_satelite_config: { entrada: ObraSateliteConfig; saida: ConfigSatelite };
  obra_satelite_config_salvar: { entrada: ObraSateliteConfigSalvar; saida: ConfigSatelite };
  obra_satelite_testar: { entrada: ObraSateliteTestar; saida: string };
  obra_ver: { entrada: ObraVer; saida: ObraCompleta };
  orcamento_aceitar: { entrada: OrcamentoAceitar; saida: OrcamentoCompleto };
  orcamento_arquivar: { entrada: OrcamentoArquivar; saida: null };
  orcamento_calcular: { entrada: OrcamentoCalcular; saida: Array<TotaisOpcao> };
  orcamento_documento: { entrada: OrcamentoDocumento; saida: string };
  orcamento_enviar: { entrada: OrcamentoEnviar; saida: Envio };
  orcamento_item_do_catalogo: { entrada: OrcamentoItemDoCatalogo; saida: ItemOrcamento };
  orcamento_listar: { entrada: OrcamentoListar; saida: Array<ResumoOrcamento> };
  orcamento_novo: { entrada: OrcamentoNovo; saida: DadosOrcamento };
  orcamento_recusar: { entrada: OrcamentoRecusar; saida: OrcamentoCompleto };
  orcamento_revisar: { entrada: OrcamentoRevisar; saida: OrcamentoCompleto };
  orcamento_salvar: { entrada: OrcamentoSalvar; saida: OrcamentoCompleto };
  orcamento_ver: { entrada: OrcamentoVer; saida: OrcamentoCompleto };
  os_cancelar: { entrada: OsCancelar; saida: OsCompleta };
  os_checklist_do_servico: { entrada: OsChecklistDoServico; saida: Array<Verificacao> };
  os_concluir: { entrada: OsConcluir; saida: OsCompleta };
  os_do_contrato: { entrada: OsDoContrato; saida: DadosOs };
  os_do_orcamento: { entrada: OsDoOrcamento; saida: DadosOs };
  os_foto: { entrada: OsFoto; saida: string };
  os_foto_anexar: { entrada: OsFotoAnexar; saida: OsCompleta };
  os_gerar: { entrada: OsGerar; saida: Geracao };
  os_iniciar: { entrada: OsIniciar; saida: OsCompleta };
  os_listar: { entrada: OsListar; saida: Array<ResumoOs> };
  os_nova: { entrada: OsNova; saida: DadosOs };
  os_painel: { entrada: OsPainel; saida: PainelOs };
  os_reabrir: { entrada: OsReabrir; saida: OsCompleta };
  os_relatorio: { entrada: OsRelatorio; saida: string };
  os_salvar: { entrada: OsSalvar; saida: OsCompleta };
  os_ver: { entrada: OsVer; saida: OsCompleta };
  parceiro_arquivar: { entrada: ParceiroArquivar; saida: Parceiro };
  parceiro_consultar_cnpj: { entrada: ParceiroConsultarCnpj; saida: ConsultaCnpj };
  parceiro_listar: { entrada: ParceiroListar; saida: Array<ResumoParceiro> };
  parceiro_parecidos: { entrada: ParceiroParecidos; saida: Array<Parecido> };
  parceiro_salvar: { entrada: ParceiroSalvar; saida: Parceiro };
  parceiro_ver: { entrada: ParceiroVer; saida: Parceiro };
  primeira_abertura_marcar: { entrada: PrimeiraAberturaMarcar; saida: ConfigPrimeiraAbertura };
  primeira_abertura_ver: { entrada: PrimeiraAberturaVer; saida: ConfigPrimeiraAbertura };
  projeto_arquivar: { entrada: ProjetoArquivar; saida: ProjetoCompleto };
  projeto_calcular: { entrada: ProjetoCalcular; saida: Calculo };
  projeto_cronograma: { entrada: ProjetoCronograma; saida: ProjetoCompleto };
  projeto_de: { entrada: ProjetoDe; saida: ResumoProjeto | null };
  projeto_desligar: { entrada: ProjetoDesligar; saida: ProjetoCompleto };
  projeto_do_contrato: { entrada: ProjetoDoContrato; saida: ProjetoCompleto };
  projeto_ligar: { entrada: ProjetoLigar; saida: ProjetoCompleto };
  projeto_linha_base: { entrada: ProjetoLinhaBase; saida: ProjetoCompleto };
  projeto_listar: { entrada: ProjetoListar; saida: Array<ResumoProjeto> };
  projeto_mapa: { entrada: ProjetoMapa; saida: Mapa };
  projeto_painel: { entrada: ProjetoPainel; saida: PainelProjetos };
  projeto_salvar: { entrada: ProjetoSalvar; saida: ProjetoCompleto };
  projeto_situacao: { entrada: ProjetoSituacao; saida: ProjetoCompleto };
  projeto_ver: { entrada: ProjetoVer; saida: ProjetoCompleto };
  resultado_contrato: { entrada: ContratoResultado; saida: ResultadoContrato };
  resultado_projeto: { entrada: ProjetoResultado; saida: ResultadoProjeto };
  servico_arquivar: { entrada: ServicoArquivar; saida: Servico };
  servico_custo: { entrada: ServicoCusto; saida: CustoServico };
  servico_listar: { entrada: ServicoListar; saida: Array<ResumoServico> };
  servico_modelos: { entrada: ServicoModelos; saida: Array<DadosServico> };
  servico_salvar: { entrada: ServicoSalvar; saida: Servico };
  servico_ver: { entrada: ServicoVer; saida: Servico };
  sinapi_buscar: { entrada: SinapiBuscar; saida: BuscaSinapi };
  sinapi_estado: { entrada: SinapiEstado; saida: EstadoSinapi };
  sinapi_importar: { entrada: SinapiImportar; saida: EstadoSinapi };
  sistema_abrir: { entrada: SistemaAbrir; saida: null };
  sistema_abrir_pasta: { entrada: SistemaAbrirPasta; saida: null };
  sistema_status: { entrada: SistemaStatus; saida: StatusErp };
  sugestao_apresentacao: { entrada: SugestaoApresentacao; saida: Sugestao<string> };
  sugestao_itens: { entrada: SugestaoItens; saida: Sugestao<Array<ItemSugerido>> };
  sugestao_nota: { entrada: SugestaoNota; saida: Sugestao<DadosNota> };
  sugestao_relato: { entrada: SugestaoRelato; saida: Sugestao<string> };
  sugestao_resumo_contrato: { entrada: SugestaoResumoContrato; saida: Sugestao<string> };
}
