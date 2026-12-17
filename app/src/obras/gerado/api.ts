// Gerado de `eng-obras` (comandos tipados, ADR 0022). NÃO EDITE À MÃO:
// ENG_GERAR_TIPOS=1 cargo test -p eng-obras tipos_da_tela

export type Cidade = { 
/**
 * O nome, como o Denys escreveu ("Juiz de Fora").
 */
cidade: string, 
/**
 * A UF ("MG").
 */
uf: string, };

export type Config = { 
/**
 * As cidades (até 30).
 */
cidades: Array<Cidade>, 
/**
 * As situações que entram (ativa, paralisada…).
 */
situacoes: Array<SituacaoCno>, 
/**
 * Só as obras que começaram desde esta data (vazio = todas).
 */
inicio_desde?: string | null, 
/**
 * De onde as rotas saem (vazio = da primeira obra).
 */
partida?: Partida | null, 
/**
 * O código de compartilhamento da pasta pública da Receita (o mesmo da base do CNPJ).
 */
token: string, 
/**
 * As faixas de tamanho pela área (m²), da menor para a maior; a última não tem limite.
 */
faixas: Array<Faixa>, };

export type ConfigLer = Record<symbol, never>;

export type ConfigSalvar = { 
/**
 * A configuração nova.
 */
config: Config, };

export type Contagem = { 
/**
 * O filtro.
 */
filtro: Filtro, 
/**
 * Quantas obras.
 */
n: number, };

export type EstadoBase = { 
/**
 * Quando foi a última atualização boa.
 */
atualizado_em?: string | null, 
/**
 * Quantas obras estão guardadas (sem as que sumiram).
 */
obras: number, 
/**
 * Quantas estão no centro da cidade (sem o ponto do endereço).
 */
aproximadas: number, 
/**
 * Quantas ainda não tiveram o endereço procurado no mapa (a internet caiu, a atualização parou no meio).
 */
por_procurar: number, 
/**
 * A atualização em andamento (ou a última).
 */
tarefa: Progresso, 
/**
 * Onde ficam os dados (a pasta ao lado do programa).
 */
pasta: string, };

export type Faixa = { 
/**
 * O nome ("Pequena", "Média", "Grande").
 */
nome: string, 
/**
 * Até quantos m² (vazio = sem limite: a última faixa).
 */
ate?: number | null, };

export type Feito = { 
/**
 * sempre `true` (erro vem como erro)
 */
ok: boolean, };

export type Filtro = "todas" | "novas" | "nao_visitadas" | "visitadas" | "interesse" | "descartadas" | "sumidas";

export type Interesse = "interesse" | "descartada";

export type ListaObras = { 
/**
 * As obras do filtro (até 5.000).
 */
obras: Array<Obra>, 
/**
 * Quantas em cada filtro.
 */
contagens: Array<Contagem>, };

export type Marcacao = { 
/**
 * Já foi visitada.
 */
visitada: boolean, 
/**
 * Quando foi a visita.
 */
data_visita?: string | null, 
/**
 * O que o Denys viu ou combinou.
 */
anotacao?: string | null, 
/**
 * Interesse ou descarte (vazio = ainda não decidiu).
 */
interesse?: Interesse | null, 
/**
 * Por que descartou.
 */
motivo?: string | null, };

export type Obra = { 
/**
 * O número do CNO (12 algarismos).
 */
cno: string, 
/**
 * O nome da obra.
 */
nome?: string | null, 
/**
 * A situação no CNO.
 */
situacao: SituacaoCno, 
/**
 * O início da obra.
 */
data_inicio?: string | null, 
/**
 * O CNPJ do responsável (vazio quando é pessoa física).
 */
cnpj?: string | null, 
/**
 * O nome do responsável (a construtora, a incorporadora).
 */
empresa?: string | null, 
/**
 * O papel do responsável ("Construtora", "Dono da obra").
 */
qualificacao: string, 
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
 * Os CNAEs da obra (7 algarismos).
 */
cnaes: Array<string>, 
/**
 * Latitude (vazio = ainda sem ponto).
 */
lat?: number | null, 
/**
 * Longitude.
 */
lon?: number | null, 
/**
 * O ponto é o centro da cidade (o endereço não foi achado ou ainda não foi procurado).
 */
aproximado: boolean, 
/**
 * Apareceu na última atualização.
 */
nova: boolean, 
/**
 * Não veio na última atualização (mudou de situação ou de cidade); as marcações ficam.
 */
sumiu: boolean, 
/**
 * As marcações do Denys.
 */
marcacao: Marcacao, };

export type ObraAcertarPonto = { 
/**
 * O número do CNO.
 */
cno: string, 
/**
 * Latitude.
 */
lat: number, 
/**
 * Longitude.
 */
lon: number, };

export type ObraMarcar = { 
/**
 * O número do CNO.
 */
cno: string, 
/**
 * As marcações (trocam as anteriores).
 */
marcacao: Marcacao, };

export type ObrasAtualizar = { 
/**
 * Só continua a pôr as obras no mapa (sem baixar a base).
 */
so_pontos?: boolean | null, };

export type ObrasEstado = Record<symbol, never>;

export type ObrasListar = { 
/**
 * O filtro (padrão: todas).
 */
filtro?: Filtro | null, 
/**
 * A busca (nome, construtora, CNPJ, endereço, número do CNO).
 */
busca?: string | null, 
/**
 * O recorte por área (m²): a faixa de tamanho ou os limites escolhidos.
 */
area?: RecorteArea | null, 
/**
 * Só pessoa jurídica ou só pessoa física (vazio = as duas).
 */
pessoa?: Pessoa | null, 
/**
 * A ordem (padrão: as novas primeiro).
 */
ordem?: Ordem | null, };

export type ObrasParar = Record<symbol, never>;

export type Ordem = "novas" | "maior_area" | "menor_area" | "inicio" | "construtora" | "juridica_primeiro" | "fisica_primeiro";

export type Partida = { 
/**
 * O nome ("Escritório").
 */
nome: string, 
/**
 * Latitude.
 */
lat: number, 
/**
 * Longitude.
 */
lon: number, };

export type Pessoa = "juridica" | "fisica";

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

export type RecorteArea = { 
/**
 * Mais que tantos m².
 */
acima_de?: number | null, 
/**
 * Até tantos m².
 */
ate?: number | null, };

export type Rota = { 
/**
 * O id (0 = nova).
 */
id: number, 
/**
 * O nome ("Terça, zona norte").
 */
nome: string, 
/**
 * Os números do CNO, na ordem.
 */
obras: Array<string>, 
/**
 * Quando foi criada.
 */
criada_em?: string | null, };

export type RotaAbrir = { 
/**
 * O id.
 */
id: number, };

export type RotaApagar = { 
/**
 * O id.
 */
id: number, };

export type RotaPronta = { 
/**
 * A rota salva.
 */
rota: Rota, 
/**
 * As obras, na ordem (a que sumiu da base fica de fora).
 */
paradas: Array<Obra>, 
/**
 * A soma das distâncias em linha reta, em km (a estrada é mais longa).
 */
km_linha_reta: number, 
/**
 * Os trechos para o Google Maps.
 */
trechos: Array<Trecho>, };

export type RotaSalvar = { 
/**
 * A rota (id 0 = nova).
 */
rota: Rota, 
/**
 * Reordenar as obras pela distância.
 */
ordenar?: boolean | null, };

export type RotasListar = Record<symbol, never>;

export type SituacaoCno = "ativa" | "suspensa" | "paralisada" | "encerrada" | "nula" | "outra";

export type Trecho = { 
/**
 * "Obras 1 a 9".
 */
rotulo: string, 
/**
 * O endereço do Google Maps.
 */
url: string, };

/** Cada comando tipado: o que a tela manda e o que volta. */
export interface Comandos {
  config_ler: { entrada: ConfigLer; saida: Config };
  config_salvar: { entrada: ConfigSalvar; saida: Config };
  obra_acertar_ponto: { entrada: ObraAcertarPonto; saida: Obra };
  obra_marcar: { entrada: ObraMarcar; saida: Obra };
  obras_atualizar: { entrada: ObrasAtualizar; saida: Feito };
  obras_estado: { entrada: ObrasEstado; saida: EstadoBase };
  obras_listar: { entrada: ObrasListar; saida: ListaObras };
  obras_parar: { entrada: ObrasParar; saida: Feito };
  rota_abrir: { entrada: RotaAbrir; saida: RotaPronta };
  rota_apagar: { entrada: RotaApagar; saida: Feito };
  rota_salvar: { entrada: RotaSalvar; saida: RotaPronta };
  rotas_listar: { entrada: RotasListar; saida: Array<Rota> };
}
