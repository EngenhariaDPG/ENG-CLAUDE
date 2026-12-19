//! Os leads da campanha: o lead, a lista, a ficha e os contatos escolhidos (WhatsApp, e-mail,
//! telefone) com os links prontos.

use super::codificar_url;
use super::modelo::{Canal, EtapaLead};
use super::repositorio::Leads;
use crate::receita;
use chrono::{NaiveDate, NaiveDateTime};
use eng_base::cnpj::capitalizar;
use eng_plataforma::erro::Resultado;
use eng_plataforma::Repositorio;
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::FromRow;
use ts_rs::TS;

/// Um sócio da Receita.
#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
pub struct SocioLead {
    /// Nome do sócio.
    pub nome: String,
    /// Qualificação do sócio (código da Receita)
    pub qualificacao: Option<i32>,
    /// Tipo: 1 pessoa jurídica, 2 pessoa física, 3 estrangeiro.
    #[serde(default)]
    pub tipo: Option<i32>,
}

/// O lead: a empresa da base da Receita e tudo o que a campanha descobriu dela.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct Lead {
    /// Identificador no banco.
    pub id: i64,
    /// Campanha (id).
    pub campanha_id: i64,
    /// CNPJ.
    pub cnpj: String,
    /// Razão social.
    pub razao_social: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// CNAE principal.
    pub cnae: Option<i32>,
    /// Descrição do CNAE principal.
    pub cnae_descricao: Option<String>,
    /// Endereço (rua, número, complemento).
    pub endereco: Option<String>,
    /// Bairro.
    pub bairro: Option<String>,
    /// CEP.
    pub cep: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF (sigla do estado).
    pub uf: Option<String>,
    /// Porte da empresa na Receita.
    pub porte: Option<String>,
    /// Capital social.
    #[ts(type = "string | null")]
    pub capital_social: Option<Decimal>,
    /// Data de abertura na Receita.
    pub data_abertura: Option<NaiveDate>,
    /// É a matriz.
    pub matriz: bool,
    /// Telefone 1 da Receita.
    pub telefone1: Option<String>,
    /// Telefone 2 da Receita.
    pub telefone2: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Sócios na Receita.
    #[ts(as = "Option<Vec<SocioLead>>")]
    pub socios: Option<Json<Vec<SocioLead>>>,
    /// Prioridade (maior = mais urgente).
    pub prioridade: i32,
    /// Etapa na campanha.
    #[ts(as = "EtapaLead")]
    pub etapa: String,
    /// Nota final (0–100)
    pub nota: Option<i32>,
    /// Aderência dada pela IA (0–100)
    pub aderencia_ia: Option<i32>,
    /// O que a empresa faz, pela pesquisa.
    pub resumo: Option<String>,
    /// Pontos que a pesquisa achou (ganchos para a abordagem)
    #[ts(as = "Option<Vec<String>>")]
    pub pontos: Option<Json<Vec<String>>>,
    /// Por que a nota.
    pub justificativa: Option<String>,
    /// Serviços do catálogo que combinam com a empresa.
    #[ts(as = "Option<Vec<String>>")]
    pub servicos_sugeridos: Option<Json<Vec<String>>>,
    /// Quem decide a compra.
    pub decisor: Option<String>,
    /// Site.
    pub site: Option<String>,
    /// Contatos achados na pesquisa.
    #[ts(as = "Option<crate::pesquisa::Contatos>")]
    pub contatos: Option<Json<crate::pesquisa::Contatos>>,
    /// O último erro da fila.
    pub erro: Option<String>,
    /// Tentativas da fila.
    pub tentativas: i32,
    /// Vai na frente da fila.
    pub urgente: bool,
    /// Escreve as mensagens mesmo abaixo da nota mínima.
    pub forcar_mensagens: bool,
    /// Quando a pesquisa terminou.
    pub pesquisado_em: Option<NaiveDateTime>,
    /// Quando as mensagens ficaram prontas.
    pub mensagens_em: Option<NaiveDateTime>,
    /// Quando foi contatado pela primeira vez.
    pub contatado_em: Option<NaiveDateTime>,
    /// Por que foi descartado.
    pub motivo_descarte: Option<String>,
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Oportunidade (id).
    pub oportunidade_id: Option<i64>,
    /// Anotações livres.
    pub notas: Option<String>,
    /// Respondeu a algum contato.
    pub respondeu: bool,
    /// Resultado do último contato.
    pub ultimo_resultado: Option<String>,
    /// Resultado da validação dos contatos (confirmado, divergente, sem_confirmacao, problema, fechada).
    pub validacao: Option<String>,
    /// Os contatos escolhidos pela validação (telefone, WhatsApp, e-mail)
    #[ts(as = "Option<eng_base::contato::ContatosValidos>")]
    pub contatos_validos: Option<Json<eng_base::contato::ContatosValidos>>,
    /// Quando os contatos foram validados.
    pub validado_em: Option<NaiveDateTime>,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
    /// Quando foi alterado pela última vez.
    pub atualizado_em: NaiveDateTime,
}

impl Lead {
    /// Nome para exibir (fantasia, senão razão social), sem CAIXA ALTA.
    pub fn nome(&self) -> String {
        capitalizar(
            self.nome_fantasia
                .as_deref()
                .filter(|f| !f.trim().is_empty())
                .unwrap_or(&self.razao_social),
        )
    }

    /// Provável decisor pelos sócios da Receita (sócio-administrador primeiro).
    pub fn decisor_receita(&self) -> Option<(String, &'static str)> {
        decisor_dos_socios(&self.socios.as_ref()?.0)
    }

    /// A etapa como enum (desconhecida = novo).
    pub fn etapa(&self) -> EtapaLead {
        EtapaLead::de_texto(&self.etapa).unwrap_or(EtapaLead::Novo)
    }
}

/// Provável decisor pelos sócios da Receita: a pessoa física, o sócio-administrador primeiro (o lead e o Raio-X
/// do CNPJ, F30-R03).
pub fn decisor_dos_socios(socios: &[SocioLead]) -> Option<(String, &'static str)> {
    // a ordem das qualificações da Receita: sócio-administrador, administrador, diretor, presidente...
    let ordem = [49, 5, 65, 50, 28, 16, 10, 22];
    let mut v: Vec<&SocioLead> = socios.iter().filter(|s| s.tipo.unwrap_or(2) == 2).collect();
    v.sort_by_key(|s| {
        ordem
            .iter()
            .position(|o| Some(*o) == s.qualificacao)
            .unwrap_or(99)
    });
    v.first()
        .map(|s| (capitalizar(&s.nome), receita::qualificacao(s.qualificacao)))
}

/// O lead na lista.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct LeadLista {
    /// Identificador no banco.
    pub id: i64,
    /// Campanha (id).
    pub campanha_id: i64,
    /// CNPJ.
    pub cnpj: String,
    /// Razão social.
    pub razao_social: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF (sigla do estado).
    pub uf: Option<String>,
    /// Descrição do CNAE principal.
    pub cnae_descricao: Option<String>,
    /// Porte da empresa na Receita.
    pub porte: Option<String>,
    /// Prioridade (maior = mais urgente).
    pub prioridade: i32,
    /// Etapa na campanha.
    #[ts(as = "EtapaLead")]
    pub etapa: String,
    /// Nota final.
    pub nota: Option<i32>,
    /// Telefone 1 da Receita.
    pub telefone1: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Site.
    pub site: Option<String>,
    /// O último erro da fila.
    pub erro: Option<String>,
    /// Tentativas da fila.
    pub tentativas: i32,
    /// Resultado da validação dos contatos.
    pub validacao: Option<String>,
    /// Mensagens escritas.
    pub mensagens: i64,
    /// Vai na frente da fila.
    pub urgente: bool,
    /// Quando foi alterado pela última vez.
    pub atualizado_em: NaiveDateTime,
}

/// Filtro da lista de leads.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct FiltroLead {
    /// Campanha (id).
    pub campanha_id: Option<i64>,
    /// Só os leads nesta etapa.
    pub etapa: Option<EtapaLead>,
    /// Nota mínima.
    pub nota_min: Option<i32>,
    /// Busca na razão social, nome fantasia, CNPJ ou cidade.
    pub texto: Option<String>,
    /// "prioridade" (padrão), "nota", "recentes", "nome"
    pub ordem: Option<String>,
    /// Só os que deram erro na fila.
    #[ts(optional = nullable, as = "Option<bool>")]
    pub com_erro: bool,
    /// Situação da validação; "pendente" = ainda não validado.
    pub validacao: Option<String>,
    /// Só estes leads (a seleção feita na tela).
    pub ids: Option<Vec<i64>>,
    /// UFs (vazio = todas).
    pub ufs: Option<Vec<String>>,
    /// Parte do nome da cidade.
    pub cidade: Option<String>,
    /// Portes da Receita ("01" ME, "03" EPP, "05" demais).
    pub portes: Option<Vec<String>>,
    /// Nota máxima.
    pub nota_max: Option<i32>,
    /// Contato que o lead tem: "whatsapp", "email", "telefone" ou "nenhum".
    pub contato: Option<String>,
    /// Tem site (`true`) ou não tem (`false`).
    pub com_site: Option<bool>,
    /// Respondeu algum contato.
    pub respondeu: Option<bool>,
    /// Resultado do último contato ("sem_resposta", "retornar"…).
    pub ultimo_resultado: Option<String>,
    /// Necessidade apontada no Raio-X (tema).
    pub tema: Option<String>,
    /// Serviço do catálogo indicado no Raio-X.
    pub servico_id: Option<i64>,
    /// Raio-X: "com", "sem" ou "falhou" (alguma fonte não respondeu).
    pub raio_x: Option<String>,
    /// Tipo de erro da fila (o grupo de [`super::GrupoDeErro`]).
    pub erro_tipo: Option<String>,
    /// Pesquisados há mais de tantos dias.
    pub pesquisa_dias: Option<i32>,
    /// Começo do CNAE principal (2 a 7 dígitos).
    pub cnae: Option<String>,
    /// Só os marcados como urgentes (vão na frente da fila).
    pub urgente: Option<bool>,
    /// Linhas por página.
    pub limite: Option<i64>,
    /// Página (começa em 1)
    pub pagina: Option<i64>,
}

/// Uma página de leads e o total.
#[derive(Debug, Clone, Serialize, TS)]
pub struct PaginaLeads {
    /// Os leads da página.
    pub itens: Vec<LeadLista>,
    /// Total com os filtros.
    pub total: i64,
}
/// Uma fonte lida na pesquisa do lead.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct FonteLead {
    /// Identificador no banco.
    pub id: i64,
    /// Posição na lista.
    pub ordem: i32,
    /// Site, busca ou rede social.
    pub tipo: String,
    /// Endereço.
    pub url: String,
    /// Título da página.
    pub titulo: Option<String>,
    /// Texto lido.
    pub texto: Option<String>,
    /// Quando foi lida.
    pub coletado_em: NaiveDateTime,
}

/// Uma mensagem para o lead (por canal).
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct Mensagem {
    /// Identificador no banco.
    pub id: i64,
    /// Lead (id).
    pub lead_id: i64,
    /// Canal.
    #[ts(as = "Canal")]
    pub canal: String,
    /// Assunto (e-mail)
    pub assunto: Option<String>,
    /// Texto da mensagem.
    pub conteudo: String,
    /// Rascunho, aprovada ou enviada.
    pub status: String,
    /// O engenheiro mudou o texto.
    pub editada: bool,
    /// A IA escreveu (corrigir ensina as próximas, ADR 0038).
    pub pela_ia: bool,
    /// Quando foi escrita.
    pub gerada_em: NaiveDateTime,
    /// Quando foi enviada.
    pub enviada_em: Option<NaiveDateTime>,
}

/// Um acontecimento na linha do tempo do lead.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
#[ts(rename = "EventoLead")]
pub struct Evento {
    /// Identificador no banco.
    pub id: i64,
    /// Tipo (pesquisa, mensagem, contato, nota, erro…)
    pub tipo: String,
    /// Canal, quando é contato.
    pub canal: Option<String>,
    /// O que aconteceu.
    pub descricao: String,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
}

/// O lead com tudo o que a campanha sabe dele (a tela junta a validação dos contatos por cima, em
/// `comandos::campanhas::LeadVer`, porque a validação depende da campanha e não o contrário).
#[derive(Debug, Clone, Serialize, TS)]
pub struct FichaDoLead {
    /// O lead.
    pub lead: Lead,
    /// O nome para mostrar (fantasia ou razão social)
    pub nome: String,
    /// Razão social.
    pub razao_social: String,
    /// O sócio que provavelmente decide (pela Receita)
    pub decisor_receita: Option<DecisorReceita>,
    /// Porte por extenso.
    pub porte_texto: &'static str,
    /// A campanha do lead.
    pub campanha: CampanhaDoLead,
    /// Fontes lidas na pesquisa.
    pub fontes: Vec<FonteLead>,
    /// Mensagens por canal.
    pub mensagens: Vec<Mensagem>,
    /// Linha do tempo.
    pub eventos: Vec<Evento>,
    /// Links prontos (WhatsApp, e-mail) com a mensagem.
    pub links: LinksLead,
    /// Lead anterior na lista da campanha.
    pub anterior: Option<i64>,
    /// Próximo lead na lista da campanha.
    pub proximo: Option<i64>,
}

/// Sócio que a Receita aponta como quem decide (o administrador).
#[derive(Debug, Clone, Serialize, TS)]
pub struct DecisorReceita {
    /// nome do sócio
    pub nome: String,
    /// qualificação na Receita (Sócio-Administrador, Diretor…)
    pub qualificacao: String,
}

/// A campanha do lead, resumida.
#[derive(Debug, Clone, Serialize, TS)]
pub struct CampanhaDoLead {
    /// id da campanha
    pub id: i64,
    /// código (CAM-…)
    pub codigo: String,
    /// nome da campanha
    pub nome: String,
    /// canais em que a campanha fala com o lead
    pub canais: Vec<Canal>,
}

/// Links prontos para falar com o lead.
#[derive(Debug, Clone, Serialize, TS)]
pub struct LinksLead {
    /// wa.me com a mensagem de WhatsApp
    pub whatsapp: Option<String>,
    /// mailto com o assunto e o texto do e-mail
    pub email: Option<String>,
    /// telefones conhecidos (sem repetidos nem os descartados)
    pub telefones: Vec<String>,
    /// busca do endereço no Google Maps
    pub mapa: Option<String>,
}
/// Valor descartado pela validação (contador, inválido, marcado como errado)?
fn descartado(lead: &Lead, valor: &str) -> bool {
    let Some(v) = &lead.contatos_validos else {
        return false;
    };
    let k = eng_base::contato::chave_telefone(valor);
    v.0.descartados.iter().any(|d| {
        d.eq_ignore_ascii_case(valor) || (k.is_some() && eng_base::contato::chave_telefone(d) == k)
    })
}

/// Número de WhatsApp: o escolhido pela validação; sem validação, celular do site, senão da Receita.
pub fn whatsapp_do_lead(lead: &Lead) -> Option<String> {
    if let Some(v) = &lead.contatos_validos {
        return v.0.whatsapp.clone();
    }
    let site = lead.contatos.as_ref().and_then(|c| {
        c.0.whatsapp
            .first()
            .cloned()
            .or_else(|| c.0.telefones.iter().find(|t| t.len() == 11).cloned())
    });
    site.or_else(|| {
        [&lead.telefone1, &lead.telefone2]
            .into_iter()
            .flatten()
            .find(|t| t.len() == 11 && t.as_bytes()[2] == b'9')
            .cloned()
    })
}

/// E-mail para abordar: o escolhido pela validação; sem validação, o do site, senão o da Receita.
pub fn email_do_lead(lead: &Lead) -> Option<String> {
    if let Some(v) = &lead.contatos_validos {
        return v.0.email.clone();
    }
    lead.contatos
        .as_ref()
        .and_then(|c| c.0.emails.first().cloned())
        .or_else(|| lead.email.clone())
}

/// Telefone para ligar: o escolhido pela validação; sem validação, o primeiro da Receita.
pub fn telefone_do_lead(lead: &Lead) -> Option<String> {
    if let Some(v) = &lead.contatos_validos {
        return v.0.telefone.clone();
    }
    lead.telefone1.clone().or_else(|| lead.telefone2.clone())
}

/// Algum e-mail do lead foi descartado na validação (para explicar por que não envia).
pub fn email_descartado(lead: &Lead) -> bool {
    lead.contatos_validos
        .as_ref()
        .is_some_and(|v| v.0.email.is_none() && v.0.descartados.iter().any(|d| d.contains('@')))
}

/// Os links prontos (WhatsApp e e-mail com a mensagem, telefones, mapa).
fn links_contato(lead: &Lead, msgs: &[Mensagem]) -> LinksLead {
    let msg = |c: &str| msgs.iter().find(|m| m.canal == c);
    let wa = whatsapp_do_lead(lead).map(|n| {
        let texto = msg("whatsapp")
            .map(|m| codificar_url(&m.conteudo))
            .unwrap_or_default();
        format!(
            "https://wa.me/55{n}{}",
            if texto.is_empty() {
                String::new()
            } else {
                format!("?text={texto}")
            }
        )
    });
    let email = email_do_lead(lead).map(|e| match msg("email") {
        Some(m) => format!(
            "mailto:{e}?subject={}&body={}",
            codificar_url(m.assunto.as_deref().unwrap_or("")),
            codificar_url(&m.conteudo)
        ),
        None => format!("mailto:{e}"),
    });
    let mut telefones: Vec<String> = Vec::new();
    if let Some(t) = telefone_do_lead(lead) {
        telefones.push(t);
    }
    if let Some(c) = &lead.contatos {
        telefones.extend(c.0.telefones.iter().cloned());
    }
    for t in [&lead.telefone1, &lead.telefone2].into_iter().flatten() {
        telefones.push(t.clone());
    }
    let mut vistos: Vec<Option<String>> = Vec::new();
    telefones.retain(|t| {
        let k = eng_base::contato::chave_telefone(t).or_else(|| Some(t.clone()));
        let novo = !vistos.contains(&k) && !descartado(lead, t);
        vistos.push(k);
        novo
    });
    let endereco = [
        lead.endereco.clone(),
        lead.bairro.clone(),
        lead.cidade.clone(),
        lead.uf.clone(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ");
    LinksLead {
        whatsapp: wa,
        email,
        telefones,
        mapa: (!endereco.is_empty()).then(|| {
            format!(
                "https://www.google.com/maps/search/?api=1&query={}",
                codificar_url(&endereco)
            )
        }),
    }
}

/// O lead `id`.
pub async fn lead_buscar(db: &Db, id: i64) -> Resultado<Lead> {
    Leads::buscar(db, id).await
}

/// A página de leads com filtro (nomes sem CAIXA ALTA).
pub async fn leads_listar(db: &Db, f: FiltroLead) -> Resultado<PaginaLeads> {
    let (mut itens, total) = Leads::listar(db, &f).await?;
    for i in &mut itens {
        i.razao_social = capitalizar(&i.razao_social);
        i.nome_fantasia = i.nome_fantasia.as_deref().map(capitalizar);
    }
    Ok(PaginaLeads { itens, total })
}

/// A ficha do lead: campanha, fontes, mensagens, linha do tempo, links e os vizinhos.
pub async fn lead_ficha(db: &Db, id: i64) -> Resultado<FichaDoLead> {
    let lead = lead_buscar(db, id).await?;
    let c = super::buscar(db, lead.campanha_id).await?;
    let fontes = Leads::fontes(db, id).await?;
    let mensagens = mensagens(db, id).await?;
    let eventos = Leads::eventos(db, id).await?;
    let anterior = Leads::vizinho(db, &lead, true).await?;
    let proximo = Leads::vizinho(db, &lead, false).await?;
    let links = links_contato(&lead, &mensagens);
    let mut lead = lead;
    lead.endereco = lead.endereco.as_deref().map(capitalizar);
    lead.bairro = lead.bairro.as_deref().map(capitalizar);
    if let Some(s) = lead.socios.as_mut() {
        for x in s.0.iter_mut() {
            x.nome = capitalizar(&x.nome);
        }
    }
    Ok(FichaDoLead {
        nome: lead.nome(),
        razao_social: capitalizar(&lead.razao_social),
        decisor_receita: lead
            .decisor_receita()
            .map(|(nome, qualificacao)| DecisorReceita {
                nome: nome.to_string(),
                qualificacao: qualificacao.to_string(),
            }),
        porte_texto: receita::porte_texto(lead.porte.as_deref()),
        campanha: CampanhaDoLead {
            id: c.id,
            codigo: c.codigo,
            nome: c.nome,
            canais: c.canais.0,
        },
        fontes,
        mensagens,
        eventos,
        links,
        anterior,
        proximo,
        lead,
    })
}

/// As mensagens do lead.
pub async fn mensagens(db: &Db, lead_id: i64) -> Resultado<Vec<Mensagem>> {
    Leads::mensagens(db, lead_id).await
}

/// Anota um acontecimento na linha do tempo do lead (transação própria).
pub async fn evento_db(db: &Db, lead_id: i64, tipo: &str, descricao: &str) -> Resultado<()> {
    let mut tx = db.begin().await?;
    Leads::registrar_evento(&mut tx, lead_id, tipo, None, descricao).await?;
    tx.commit().await?;
    Ok(())
}
