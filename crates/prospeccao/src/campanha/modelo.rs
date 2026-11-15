//! Modelo das campanhas: situações, etapas do lead, canais, tom, a campanha, os modelos de
//! mensagem e as regras sem banco.

use super::filtros::Filtros;
use super::leads::Lead;
use chrono::{NaiveDate, NaiveDateTime};
use eng_base::cnpj::capitalizar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Estado;
use eng_sistema::db::{self, obrigatorio};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::FromRow;
use std::collections::BTreeMap;
use ts_rs::TS;

enum_texto!(
    /// Situação da campanha: ativa, pausada ou concluída.
    StatusCampanha {
        Ativa => "ativa",
        Pausada => "pausada",
        Concluida => "concluida",
    }
);

enum_texto!(
    /// Etapa do lead na campanha.
    EtapaLead {
        Novo => "novo",
        Pesquisando => "pesquisando",
        Pesquisado => "pesquisado",
        Mensagens => "mensagens",
        Aprovado => "aprovado",
        Contatado => "contatado",
        Convertido => "convertido",
        Descartado => "descartado",
    }
);

enum_texto!(
    /// Canal de abordagem.
    Canal {
        Whatsapp => "whatsapp",
        Email => "email",
        Ligacao => "ligacao",
        Visita => "visita",
    }
);

impl Canal {
    /// O nome do canal para a tela.
    pub fn rotulo(&self) -> &'static str {
        match self {
            Canal::Whatsapp => "WhatsApp",
            Canal::Email => "E-mail",
            Canal::Ligacao => "Ligação (cold call)",
            Canal::Visita => "Visita",
        }
    }
}

enum_texto!(
    /// Tom das mensagens.
    #[ts(rename = "TomCampanha")]
    Tom {
        Consultivo => "consultivo",
        Direto => "direto",
        Formal => "formal",
        Amigavel => "amigavel",
    }
);

impl Tom {
    /// Como o tom soa (para a IA).
    pub fn descricao(&self) -> &'static str {
        match self {
            Tom::Consultivo => {
                "consultivo: mostra que entende o negócio do cliente e oferece ajuda, sem pressão"
            }
            Tom::Direto => "direto e objetivo: vai ao ponto em poucas frases",
            Tom::Formal => "formal e respeitoso, linguagem corporativa",
            Tom::Amigavel => "próximo e amigável, linguagem simples, sem gírias",
        }
    }
}

/// Transições permitidas entre etapas do lead (o resto da conferência vem do trait [`Estado`]).
impl Estado for EtapaLead {
    fn pode_ir_para(&self, para: Self) -> bool {
        use EtapaLead::*;
        let de = *self;
        match (de, para) {
            (_, Descartado) => de != Convertido,
            (Descartado, Novo) => true,
            (Novo, Pesquisando) | (Pesquisando, Novo) => true,
            // pesquisa/mensagens feitas à mão pelo engenheiro
            (Novo, Pesquisado) | (Novo, Mensagens) => true,
            (Pesquisando, Pesquisado) | (Pesquisando, Mensagens) => true,
            (Pesquisado, Mensagens) | (Pesquisado, Novo) | (Mensagens, Novo) => true,
            (Mensagens, Aprovado) | (Aprovado, Mensagens) => true,
            (Novo | Pesquisado | Mensagens | Aprovado, Contatado) => true,
            (Novo | Pesquisado | Mensagens | Aprovado | Contatado, Convertido) => true,
            _ => false,
        }
    }
}
/// A campanha, com o serviço e a hipótese (piloto).
#[derive(Debug, Clone, Serialize, FromRow, TS)]
#[ts(rename = "CampanhaBase")]
pub struct Campanha {
    /// Identificador no banco.
    pub id: i64,
    /// Código legível (o que aparece nas telas e documentos).
    pub codigo: String,
    /// Nome da campanha.
    pub nome: String,
    /// Ativa, pausada ou concluída.
    #[ts(as = "StatusCampanha")]
    pub status: String,
    /// O público na base da Receita.
    #[ts(as = "Filtros")]
    pub filtros: Json<Filtros>,
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Nome do serviço (para mostrar).
    pub servico_nome: Option<String>,
    /// O que está sendo oferecido (complementa o serviço do catálogo)
    pub oferta: Option<String>,
    /// Canais de abordagem.
    #[ts(as = "Vec<Canal>")]
    pub canais: Json<Vec<Canal>>,
    /// Tom das mensagens.
    #[ts(as = "Tom")]
    pub tom: String,
    /// Gancho da abordagem.
    pub gancho: Option<String>,
    /// Nota mínima para escrever as mensagens (vazio = a da configuração)
    pub nota_minima: Option<i32>,
    /// Modelos de mensagem do engenheiro por canal (usados sem IA, ou como base para a IA).
    #[ts(as = "Option<BTreeMap<String, ModeloMensagem>>")]
    pub modelos: Option<Json<BTreeMap<String, ModeloMensagem>>>,
    /// A IA lê a pesquisa e dá a nota.
    pub usar_ia_pesquisa: bool,
    /// A IA escreve as mensagens.
    pub usar_ia_mensagens: bool,
    /// Piloto: amostra pequena para testar uma hipótese antes de escalar.
    pub piloto: bool,
    /// Hipótese (id).
    pub hipotese_id: Option<i64>,
    /// Código da hipótese testada (piloto)
    pub hipotese_codigo: Option<String>,
    /// Segmento (id).
    pub segmento_id: Option<i64>,
    /// Tamanho da amostra (piloto)
    pub amostra: Option<i32>,
    /// Meta de taxa de resposta, em % (piloto)
    pub meta_resposta_pct: Option<i32>,
    /// Meta de propostas (piloto)
    pub meta_propostas: Option<i32>,
    /// Prazo do piloto.
    pub prazo: Option<NaiveDate>,
    /// Quando foi concluída.
    pub concluida_em: Option<NaiveDateTime>,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
    /// Quando foi arquivado (`None` = ativo).
    pub arquivado_em: Option<NaiveDateTime>,
    /// Os toques depois do primeiro contato (ADR 0035).
    #[ts(as = "Vec<super::cadencia::PassoCadencia>")]
    pub cadencia: Json<Vec<super::cadencia::PassoCadencia>>,
    /// Para quem a campanha fala (ADR 0038).
    pub persona_id: Option<i64>,
    /// Nome da persona.
    pub persona_nome: Option<String>,
}

/// Um modelo de mensagem do engenheiro (assunto e texto).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct ModeloMensagem {
    /// Assunto (e-mail)
    pub assunto: Option<String>,
    /// Texto, com campos como `{primeiro_nome}` e `{empresa}`
    pub texto: String,
}

impl Campanha {
    /// Modelo de mensagem do engenheiro para o canal (se houver texto).
    pub fn modelo(&self, canal: Canal) -> Option<&ModeloMensagem> {
        self.modelos
            .as_ref()?
            .0
            .get(canal.as_str())
            .filter(|m| !m.texto.trim().is_empty())
    }
}

/// Campos que podem ser usados nos modelos de mensagem.
pub const CAMPOS_MODELO: &[(&str, &str)] = &[
    ("{primeiro_nome}", "primeiro nome do decisor"),
    ("{empresa}", "nome da empresa"),
    ("{cidade}", "cidade da empresa"),
    ("{servico}", "serviço oferecido"),
    ("{gancho}", "argumento da campanha"),
    ("{remetente}", "seu nome"),
    ("{escritorio}", "nome do escritório"),
    ("{telefone}", "seu telefone"),
];

/// Preenche um modelo de mensagem com os dados do lead, da campanha e do escritório.
/// Campos sem valor somem sem deixar ", ," ou espaços duplos.
pub fn aplicar_modelo(
    texto: &str,
    lead: &Lead,
    camp: &Campanha,
    esc: &eng_base::escritorio::Escritorio,
) -> String {
    let decisor = lead
        .decisor
        .clone()
        .or_else(|| lead.decisor_receita().map(|(n, _)| n));
    let primeiro = decisor
        .as_deref()
        .and_then(|d| d.split_whitespace().next())
        .map(capitalizar)
        .unwrap_or_default();
    let servico = camp
        .servico_nome
        .clone()
        .or_else(|| camp.oferta.clone())
        .unwrap_or_default();
    let escritorio_nome = esc
        .nome_fantasia
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| esc.razao_social.clone());
    let pares = [
        ("{primeiro_nome}", primeiro),
        ("{empresa}", lead.nome()),
        (
            "{cidade}",
            lead.cidade.as_deref().map(capitalizar).unwrap_or_default(),
        ),
        ("{servico}", servico),
        ("{gancho}", camp.gancho.clone().unwrap_or_default()),
        ("{remetente}", esc.responsavel.clone().unwrap_or_default()),
        ("{escritorio}", escritorio_nome),
        ("{telefone}", esc.telefone.clone().unwrap_or_default()),
    ];
    let mut out = texto.to_string();
    for (k, v) in pares {
        out = out.replace(k, v.trim());
    }
    limpar_texto(&out)
}

/// Tira espaços e vírgulas sobrando dos campos vazios.
fn limpar_texto(s: &str) -> String {
    s.lines()
        .map(|l| {
            let mut l = l.to_string();
            loop {
                let antes = l.len();
                l = l
                    .replace("  ", " ")
                    .replace(" ,", ",")
                    .replace(",,", ",")
                    .replace(" .", ".")
                    .replace(" !", "!")
                    .replace(" ?", "?")
                    .replace("( )", "")
                    .replace("()", "");
                if l.len() == antes {
                    break;
                }
            }
            l.trim_end().trim_start_matches([',', ' ']).to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// O que a tela manda para criar ou editar uma campanha.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosCampanha {
    /// Nome da campanha.
    #[ts(optional = nullable, as = "Option<String>")]
    pub nome: String,
    /// O público na base da Receita.
    #[ts(optional = nullable, as = "Option<Filtros>")]
    pub filtros: Filtros,
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// O que está sendo oferecido (texto livre; complementa o serviço do catálogo).
    pub oferta: Option<String>,
    /// Canais de abordagem.
    #[ts(optional = nullable, as = "Option<Vec<Canal>>")]
    pub canais: Vec<Canal>,
    /// Tom das mensagens (padrão: consultivo)
    pub tom: Option<Tom>,
    /// Gancho/argumento da abordagem ("NR-12 com fiscalização intensificada…").
    pub gancho: Option<String>,
    /// Nota mínima para escrever as mensagens.
    pub nota_minima: Option<i32>,
    /// Modelos de mensagem por canal ("email", "whatsapp", "ligacao", "visita"...).
    pub modelos: Option<BTreeMap<String, ModeloMensagem>>,
    /// None = sim (padrão).
    pub usar_ia_pesquisa: Option<bool>,
    /// A IA escreve as mensagens (padrão: sim)
    pub usar_ia_mensagens: Option<bool>,
    /// Campanha piloto (amostra aleatória de uma hipótese).
    #[ts(optional = nullable, as = "Option<bool>")]
    pub piloto: bool,
    /// Hipótese (id).
    pub hipotese_id: Option<i64>,
    /// Segmento (id).
    pub segmento_id: Option<i64>,
    /// Tamanho da amostra do piloto (padrão 25).
    pub amostra: Option<i32>,
    /// Meta de taxa de resposta, em % (piloto)
    pub meta_resposta_pct: Option<i32>,
    /// Meta de propostas (piloto)
    pub meta_propostas: Option<i32>,
    /// Prazo do piloto.
    pub prazo: Option<NaiveDate>,
}

impl DadosCampanha {
    /// Os modelos por canal válidos e com texto.
    pub fn modelos_limpos(&self) -> Option<BTreeMap<String, ModeloMensagem>> {
        let m: BTreeMap<String, ModeloMensagem> = self
            .modelos
            .clone()
            .unwrap_or_default()
            .into_iter()
            .filter(|(k, v)| Canal::de_texto(k).is_ok() && !v.texto.trim().is_empty())
            .map(|(k, v)| {
                (
                    k,
                    ModeloMensagem {
                        assunto: v.assunto.filter(|a| !a.trim().is_empty()),
                        texto: v.texto.trim().to_string(),
                    },
                )
            })
            .collect();
        (!m.is_empty()).then_some(m)
    }

    /// Nome obrigatório, canais (todos, se nenhum), nota mínima e o que oferecer.
    pub fn validar(&self) -> Resultado<(String, Vec<Canal>, Tom)> {
        let nome = obrigatorio("nome", "Nome", &self.nome)?;
        let mut canais = self.canais.clone();
        canais.dedup();
        if canais.is_empty() {
            canais = Canal::TODOS.to_vec();
        }
        if let Some(n) = self.nota_minima {
            if !(0..=100).contains(&n) {
                return Err(Erro::validacao("nota_minima", "Nota mínima entre 0 e 100"));
            }
        }
        if self.servico_id.is_none() && db::opcional(&self.oferta).is_none() {
            return Err(Erro::validacao(
                "oferta",
                "Escolha um serviço do catálogo ou descreva o que vai oferecer",
            ));
        }
        Ok((nome, canais, self.tom.unwrap_or(Tom::Consultivo)))
    }
}
/// Quantos leads em cada etapa e validação.
#[derive(Debug, Clone, Serialize, FromRow, Default, TS)]
pub struct Numeros {
    /// Todos os leads.
    pub total: i64,
    /// Novos (na fila)
    pub novo: i64,
    /// Sendo pesquisados agora.
    pub pesquisando: i64,
    /// Pesquisados.
    pub pesquisado: i64,
    /// Com mensagens prontas.
    pub mensagens: i64,
    /// Aprovados para contato.
    pub aprovado: i64,
    /// Contatados.
    pub contatado: i64,
    /// Convertidos em empresa.
    pub convertido: i64,
    /// Descartados.
    pub descartado: i64,
    /// Com erro na fila.
    pub com_erro: i64,
    /// Pesquisados com nota abaixo da mínima.
    pub abaixo_nota: i64,
    /// Nota média dos pesquisados.
    pub nota_media: Option<f64>,
    /// Validação dos contatos.
    pub validados: i64,
    /// Contatos confirmados.
    pub val_confirmado: i64,
    /// Contatos divergentes (achados fora da Receita)
    pub val_divergente: i64,
    /// Sem confirmação.
    pub val_sem_confirmacao: i64,
    /// Com problema (inválido, empresa fechada)
    pub val_problema: i64,
}
/// A campanha com os números.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(rename = "Campanha")]
pub struct CampanhaVer {
    /// A campanha.
    #[serde(flatten)]
    pub campanha: Campanha,
    /// Os números.
    pub numeros: Numeros,
    /// Nota mínima efetiva (da campanha ou de Configurações).
    pub nota_minima_efetiva: i32,
}
/// Filtro da lista de campanhas.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct FiltroCampanha {
    /// Inclui as arquivadas.
    #[ts(optional = nullable, as = "Option<bool>")]
    pub incluir_arquivadas: bool,
    /// Só as campanhas nesta situação.
    pub status: Option<StatusCampanha>,
}
/// Codifica para URL (componente).
pub fn codificar_url(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
/// 4120400 → "4120-4/00".
pub fn formatar_cnae(c: i32) -> String {
    let s = format!("{c:07}");
    format!("{}-{}/{}", &s[..4], &s[4..5], &s[5..])
}
