//! Fontes públicas do dossiê da empresa (ADR 0026): cada fonte recebe o [`Alvo`] e devolve
//! evidências e a situação da consulta, sem nunca derrubar o Raio-X (falha vira consulta
//! "falhou" com o motivo).
//!
//! | Fonte | Arquivo | O quê |
//! | --- | --- | --- |
//! | Google Maps | [`maps`] | busca `tbm=map` pelo navegador: categorias, nota, site, telefone, endereço |
//! | CNES | [`cnes`] | estabelecimentos de saúde (API aberta), guardados por município |
//! | Autocompletar | [`autocompletar`] | o que as pessoas pesquisam junto com o nome |
//! | Licitações | [`licitacoes`] | itens ganhos no PNCP (API do Compras.gov) e o objeto das compras |
//! | BNDES | [`bndes`] | financiamentos (portal de dados abertos do BNDES) |
//! | Diário de Justiça | [`djen`] | processos em que a empresa é parte (API Comunica do PJe, só do Brasil) |
//! | Redes sociais | [`redes`] | Instagram e Facebook com a conta do escritório (opcional) |
//! | Bases em lote | [`bases`] | PGFN, SIF e Semad, importadas e cruzadas pelo CNPJ |
//! | Fase 24 | [`vagas`] | vagas de emprego que citam equipamento, pela busca |
//! | Fase 23 | [`publicas`] | obras federais (Obrasgov.br), diários oficiais (Querido Diário), planta do prédio (OSM) |
//! | Links | [`links`] | consultas que você abre (captcha ou login) |
//! | Modelo | este módulo | [`Evidencia`], [`Consulta`], [`LinkConsulta`] (o Raio-X usa os mesmos) |
//!
//! Ritmo: uma consulta por fonte por empresa, sempre a pedido (gerar o Raio-X), nunca em massa.

pub mod autocompletar;
pub mod bases;
pub mod bndes;
pub mod cnes;
pub mod djen;
pub mod licitacoes;
pub mod links;
pub mod maps;
mod modelo;
pub mod publicas;
pub mod redes;
pub mod repositorio;
pub mod vagas;

use eng_plataforma::erro::Resultado;
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::db::{self, Db};
pub use modelo::{Consulta, Evidencia, LinkConsulta};

/// A empresa que as fontes procuram.
#[derive(Debug, Clone, Default)]
pub struct Alvo {
    /// Nome para buscar (fantasia ou razão social).
    pub nome: String,
    /// Razão social.
    pub razao_social: String,
    /// CNPJ (14 dígitos), se houver.
    pub cnpj: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF.
    pub uf: Option<String>,
    /// CNAE principal (7 dígitos).
    pub cnae: Option<i32>,
    /// Município (código IBGE de 7 dígitos), quando a cidade está na lista do IBGE.
    pub municipio_ibge: Option<i32>,
    /// Perfis em redes sociais achados no site ou na busca.
    pub redes: Vec<String>,
    /// Rua e número (fase 23: a planta do prédio no endereço).
    pub endereco: Option<String>,
    /// Bairro.
    pub bairro: Option<String>,
    /// CEP.
    pub cep: Option<String>,
    /// A chave do Portal da Transparência (fase 24, F24-R01); sem ela, a fonte é pulada.
    pub transparencia_chave: Option<String>,
}

/// O que as fontes públicas acharam.
#[derive(Debug, Clone, Default)]
pub struct Extras {
    /// Evidências (sem número: o Raio-X numera).
    pub evidencias: Vec<Evidencia>,
    /// Consultas feitas.
    pub consultas: Vec<Consulta>,
    /// Links para você abrir.
    pub links: Vec<LinkConsulta>,
    /// O lugar no Google Maps, quando achou.
    pub lugar: Option<maps::Lugar>,
}

impl Extras {
    /// Registra como terminou a consulta a uma fonte.
    pub fn consulta(&mut self, fonte: &str, situacao: &str, detalhe: impl Into<String>) {
        self.consultas.push(Consulta {
            fonte: fonte.into(),
            situacao: situacao.into(),
            detalhe: detalhe.into(),
            em: Some(db::agora()),
        });
    }
}

/// O texto em uma linha, cortado em `n` letras com "…" quando passa.
pub fn curto(s: &str, n: usize) -> String {
    let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= n {
        s
    } else {
        format!("{}…", s.chars().take(n).collect::<String>().trim_end())
    }
}

/// Valor em reais sem centavos ("R$ 18.216").
pub fn reais(v: f64) -> String {
    format!(
        "R$ {}",
        eng_plataforma::dinheiro::milhar(v.max(0.0).round() as u64)
    )
}

/// Uma evidência de fonte pública (o tema sai das palavras quando não vem).
pub fn evidencia(fonte: &str, fato: String, forca: &str, url: Option<String>) -> Evidencia {
    Evidencia {
        fonte: fonte.into(),
        fato,
        forca: forca.into(),
        url,
        ..Default::default()
    }
}

/// [F27-R01] O cruzamento do CNPJ com as bases importadas no computador (sem internet, só consultas ao banco). O
/// dossiê inteiro usa; a fila das campanhas usa sozinho na análise e no Raio-X do lead, que não pesquisam na internet.
pub async fn coletar_bases_locais(db: &Db, alvo: &Alvo, x: &mut Extras) {
    bases::pgfn::coletar(db, alvo, x).await;
    bases::sif::coletar(db, alvo, x).await;
    bases::semad::coletar(db, alvo, x).await;
    // fase 10 (F10-R01 a F10-R04): as bases públicas novas
    bases::sancoes::coletar(db, alvo, x).await;
    bases::rntrc::coletar(db, alvo, x).await;
    bases::cadastur::coletar(db, alvo, x).await;
    bases::saude_equip::coletar(db, alvo, x).await;
    bases::obras::coletar(db, alvo, x).await;
    // fase 24 (F24-R02, F24-R03): o CTF do IBAMA e as escolas do Censo Escolar
    bases::ibama::coletar(db, alvo, x).await;
    bases::escolas::coletar(db, alvo, x).await;
}

/// Consulta todas as fontes públicas, uma depois da outra, e devolve o que achou. O Maps é lido
/// pelo navegador do pesquisador quando há um (o Google recusa o cliente HTTP do Eng); as redes
/// sociais, pelo navegador das redes, só com a opção ligada.
pub async fn coletar(
    db: &Db,
    pesq: &mut crate::pesquisa::Pesquisador,
    alvo: &Alvo,
    t: &Trabalho,
) -> Resultado<Extras> {
    let mut alvo = alvo.clone();
    if let (Some(c), Some(u)) = (&alvo.cidade, &alvo.uf) {
        alvo.municipio_ibge = eng_base::cadastros::validar_municipio(db, c, u)
            .await
            .ok()
            .map(|m| m.codigo_ibge);
    }
    let alvo = &alvo;
    let mut x = Extras::default();
    t.texto("Procurando a empresa no Google Maps");
    maps::coletar(pesq, alvo, &mut x).await;
    let http = pesq.http().clone();
    t.texto("Vendo o que as pessoas pesquisam sobre a empresa");
    autocompletar::coletar(&http, alvo, &mut x).await;
    if cnes::e_de_saude(alvo, x.lugar.as_ref()) {
        t.texto("Consultando o cadastro de estabelecimentos de saúde (CNES)");
        cnes::coletar(db, &http, alvo, &mut x, t).await;
    } else {
        x.consulta("cnes", "pulado", "Não é empresa de saúde");
    }
    t.texto("Procurando licitações ganhas (PNCP)");
    licitacoes::coletar(&http, alvo, &mut x).await;
    t.texto("Procurando financiamentos do BNDES");
    bndes::coletar(&http, alvo, &mut x).await;
    t.texto("Procurando processos no Diário de Justiça");
    djen::coletar(&http, alvo, &mut x).await;
    t.texto("Cruzando com as bases públicas (PGFN, SIF, Semad)");
    coletar_bases_locais(db, alvo, &mut x).await;
    // fase 23 (F23-R01, F23-R02, F23-R08): obras federais, diários oficiais e a planta do prédio
    t.texto("Procurando obras federais, diários oficiais e a planta do prédio");
    publicas::coletar(alvo, &mut x).await;
    // fase 24 (F24-R04): as vagas que citam equipamento, só pela busca
    t.texto("Procurando vagas de emprego que citam equipamento");
    vagas::coletar(pesq, alvo, &mut x).await;
    let cfg = pesq.config().clone();
    if cfg.redes_com_login {
        t.texto("Lendo as redes sociais com a conta do escritório");
    }
    redes::coletar(&cfg, alvo, &mut x).await;
    x.links = links::links(alvo, x.lugar.as_ref());
    Ok(x)
}
