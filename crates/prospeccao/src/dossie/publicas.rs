//! As fontes públicas da fase 23 no Raio-X do lead (`docs/acabamento/fase-23.md`), pela crate comum `eng-fontes`
//! (o Raio-X da obra do Eng ERP usa as mesmas):
//!
//! - F23-R01: os contratos de obra federal em que a empresa é a fornecedora (Obrasgov.br);
//! - F23-R02: os diários oficiais municipais que citam o CNPJ ou a razão social (Querido Diário, dois anos);
//! - F24-R01: os contratos federais pelo Portal da Transparência (só com a chave gratuita nas configurações);
//! - F24-R07: os atos do Diário Oficial de Juiz de Fora (a prefeitura; o Querido Diário não lê Juiz de Fora);
//! - F23-R08: o prédio no endereço, com a área do contorno e os andares (OpenStreetMap). O ponto vem da busca do
//!   endereço no OpenStreetMap (`eng_geo`, a mesma do mapa), um pedido por Raio-X.
//!
//! Cada fonte registra a consulta (ok, nada, pulado, falhou) e nunca derruba o Raio-X.

use super::{curto, evidencia, reais, Alvo, Evidencia, Extras};
use chrono::{Duration, NaiveDate};
use eng_fontes::diario_jf::AtoJf;
use eng_fontes::diarios::Mencao;
use eng_fontes::obrasgov::ContratoFederal;
use eng_fontes::predio::{self, Predio};
use eng_fontes::transparencia::ContratoTransparencia;
use eng_sistema::db;

/// Quantos contratos e menções viram evidência (os mais novos).
const MAX: usize = 3;

/// A data no jeito brasileiro.
fn br(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// [F23-R01] Um contrato federal vira evidência forte, de obras, com o link da transparência.
pub fn evidencia_do_contrato(c: &ContratoFederal) -> Evidencia {
    let mut f = format!(
        "Contrato federal {} com {}: {}",
        c.numero, c.orgao, c.objeto
    );
    if let Some(v) = c.valor {
        f.push_str(&format!(" ({})", reais(v)));
    }
    if let Some(fim) = c.fim {
        f.push_str(&format!(", vigente até {}", br(fim)));
    }
    let mut e = evidencia("obrasgov", f, "forte", c.link.clone());
    e.tema = Some("obras".into());
    e.data = c.assinatura;
    e
}

/// [F23-R02] Uma menção num diário oficial vira evidência forte (é o diário do município), com o arquivo.
pub fn evidencia_da_mencao(m: &Mencao) -> Evidencia {
    let quando = m.data.map(br).unwrap_or_default();
    let trecho = if m.trecho.is_empty() {
        String::new()
    } else {
        format!(": \"{}\"", curto(&m.trecho, 220))
    };
    let mut e = evidencia(
        "diarios",
        format!(
            "Diário oficial de {}/{} de {quando}{trecho}",
            m.cidade, m.uf
        ),
        "forte",
        Some(m.url.clone()),
    );
    e.data = m.data;
    e
}

/// [F23-R08] O prédio no endereço vira evidência média (o mapa é feito por voluntários e pode estar incompleto).
pub fn evidencia_do_predio(p: &Predio) -> Evidencia {
    let mut f = format!(
        "Prédio no endereço (OpenStreetMap): contorno de {} m², {}",
        eng_plataforma::dinheiro::milhar(p.area_m2.round() as u64),
        predio::tipo_em_portugues(&p.tipo)
    );
    if let Some(a) = p.andares {
        f.push_str(&format!(", {a} andar(es)"));
    }
    if let Some(n) = &p.nome {
        f.push_str(&format!(", \"{n}\""));
    }
    if !p.contem_o_ponto {
        f.push_str(" (o prédio mais perto do ponto do endereço)");
    }
    evidencia("osm", f + ".", "media", Some(p.link.clone()))
}

/// [F23-R01] Os contratos de obra federal pelo CNPJ.
async fn obrasgov(http: &reqwest::Client, alvo: &Alvo, x: &mut Extras) {
    let Some(cnpj) = &alvo.cnpj else {
        return x.consulta("obrasgov", "pulado", "Empresa sem CNPJ");
    };
    match eng_fontes::obrasgov::contratos_do_fornecedor(http, cnpj).await {
        Ok((0, _)) => x.consulta("obrasgov", "nada", "Nenhum contrato de obra federal"),
        Ok((n, l)) => {
            x.consulta("obrasgov", "ok", format!("{n} contrato(s) de obra federal"));
            x.evidencias
                .extend(l.iter().take(MAX).map(evidencia_do_contrato));
        }
        Err(e) => x.consulta("obrasgov", "falhou", e.to_string()),
    }
}

/// [F23-R02] Os diários oficiais dos últimos dois anos que citam o CNPJ ou a razão social.
async fn diarios(http: &reqwest::Client, alvo: &Alvo, x: &mut Extras) {
    let cnpj = alvo.cnpj.as_deref().and_then(eng_fontes::cnpj_formatado);
    let mut termos: Vec<&str> = cnpj.iter().map(String::as_str).collect();
    if !alvo.razao_social.trim().is_empty() {
        termos.push(alvo.razao_social.trim());
    }
    if termos.is_empty() {
        return x.consulta("diarios", "pulado", "Sem CNPJ e sem razão social");
    }
    let desde = db::hoje() - Duration::days(730);
    match eng_fontes::diarios::mencoes(http, &termos, desde, &[]).await {
        Ok((0, _)) => x.consulta(
            "diarios",
            "nada",
            "Nenhum diário oficial lido cita a empresa (Juiz de Fora tem a fonte própria, diario_jf)",
        ),
        Ok((n, l)) => {
            x.consulta(
                "diarios",
                "ok",
                format!("{n} diário(s) oficial(is) citam a empresa"),
            );
            x.evidencias
                .extend(l.iter().take(MAX).map(evidencia_da_mencao));
        }
        Err(e) => x.consulta("diarios", "falhou", e.to_string()),
    }
}

/// [F24-R01] Um contrato do Portal da Transparência vira evidência forte, com o link do contrato.
pub fn evidencia_do_contrato_federal(c: &ContratoTransparencia) -> Evidencia {
    let mut f = format!(
        "Contrato federal {} com {}: {}",
        c.numero, c.orgao, c.objeto
    );
    if let Some(v) = c.valor {
        f.push_str(&format!(" ({})", reais(v)));
    }
    if let (Some(i), Some(fim)) = (c.inicio, c.fim) {
        f.push_str(&format!(", de {} a {}", br(i), br(fim)));
    }
    if let Some(s) = &c.situacao {
        f.push_str(&format!(", {}", s.to_lowercase()));
    }
    let mut e = evidencia("transparencia", f, "forte", Some(c.link.clone()));
    e.data = c.inicio;
    e
}

/// [F24-R01] Os contratos federais pelo CNPJ, quando há a chave do Portal.
async fn transparencia(http: &reqwest::Client, alvo: &Alvo, x: &mut Extras) {
    let Some(chave) = &alvo.transparencia_chave else {
        return x.consulta(
            "transparencia",
            "pulado",
            "Sem a chave do Portal da Transparência (Configurações)",
        );
    };
    let Some(cnpj) = &alvo.cnpj else {
        return x.consulta("transparencia", "pulado", "Empresa sem CNPJ");
    };
    match eng_fontes::transparencia::contratos(http, chave, cnpj).await {
        Ok(l) if l.is_empty() => x.consulta("transparencia", "nada", "Nenhum contrato federal"),
        Ok(l) => {
            x.consulta(
                "transparencia",
                "ok",
                format!("{} contrato(s) federal(is)", l.len()),
            );
            x.evidencias
                .extend(l.iter().take(MAX).map(evidencia_do_contrato_federal));
        }
        Err(e) => x.consulta("transparencia", "falhou", e.to_string()),
    }
}

/// [F24-R01] Testa a chave do Portal da Transparência (o botão "Testar" das configurações).
pub async fn testar_transparencia(chave: &str) -> eng_plataforma::erro::Resultado<String> {
    eng_fontes::transparencia::testar(&eng_fontes::cliente("Eng CRM")?, chave).await
}

/// [F24-R07] Um ato do diário de Juiz de Fora vira evidência forte, com o link do ato.
pub fn evidencia_do_ato_jf(a: &AtoJf) -> Evidencia {
    let quando = a.data.map(br).unwrap_or_default();
    let mut e = evidencia(
        "diario_jf",
        format!(
            "Diário Oficial de Juiz de Fora de {quando}, {}: \"{}\"",
            a.tipo,
            curto(&a.trecho, 220)
        ),
        "forte",
        Some(a.url.clone()),
    );
    e.data = a.data;
    e
}

/// [F24-R07] Os atos do Diário Oficial de Juiz de Fora dos últimos dois anos que citam o CNPJ (com a máscara) ou a
/// razão social: dois pedidos, sem repetir o mesmo ato.
async fn diario_jf(http: &reqwest::Client, alvo: &Alvo, x: &mut Extras) {
    let cnpj = alvo.cnpj.as_deref().and_then(eng_fontes::cnpj_formatado);
    let termos: Vec<&str> = cnpj
        .iter()
        .map(String::as_str)
        .chain([alvo.razao_social.trim()])
        .filter(|t| t.len() >= 3)
        .collect();
    if termos.is_empty() {
        return x.consulta("diario_jf", "pulado", "Sem CNPJ e sem razão social");
    }
    let (ate, mut atos, mut erro) = (db::hoje(), Vec::<AtoJf>::new(), None);
    for t in termos {
        match eng_fontes::diario_jf::buscar(http, t, ate - Duration::days(730), ate).await {
            Ok(l) => atos.extend(l),
            Err(e) => erro = Some(e.to_string()),
        }
    }
    atos.sort_by_key(|a| std::cmp::Reverse(a.data));
    atos.dedup_by(|a, b| a.url == b.url);
    match (atos.len(), erro) {
        (0, Some(e)) => x.consulta("diario_jf", "falhou", e),
        (0, None) => x.consulta(
            "diario_jf",
            "nada",
            "Nenhum ato do diário de Juiz de Fora cita a empresa",
        ),
        (n, _) => {
            x.consulta(
                "diario_jf",
                "ok",
                format!("{n} ato(s) do diário de Juiz de Fora citam a empresa"),
            );
            x.evidencias
                .extend(atos.iter().take(MAX).map(evidencia_do_ato_jf));
        }
    }
}

/// O ponto do endereço, pela busca no OpenStreetMap (`None` = sem a rua no cadastro ou não achado).
async fn ponto(alvo: &Alvo) -> Result<Option<(f64, f64)>, String> {
    let e = eng_geo::Endereco {
        logradouro: alvo.endereco.as_deref(),
        bairro: alvo.bairro.as_deref(),
        cidade: alvo.cidade.as_deref(),
        uf: alvo.uf.as_deref(),
        cep: alvo.cep.as_deref(),
    };
    // sem a rua, o ponto seria o centro da cidade ou do CEP: não diz qual é o prédio
    if alvo.endereco.as_deref().is_none_or(|r| r.trim().is_empty()) || !e.procuravel() {
        return Ok(None);
    }
    let http = eng_geo::cliente_http("Eng CRM").map_err(|e| e.to_string())?;
    Ok(eng_geo::localizar(&http, &e)
        .await
        .map_err(|e| e.to_string())?
        .map(|p| (p.lat, p.lon)))
}

/// [F23-R08] O prédio no endereço.
async fn planta(http: &reqwest::Client, alvo: &Alvo, x: &mut Extras) {
    let (lat, lon) = match ponto(alvo).await {
        Ok(Some(p)) => p,
        Ok(None) => {
            return x.consulta(
                "osm",
                "pulado",
                "Sem a rua no cadastro ou o endereço não foi achado no mapa",
            )
        }
        Err(e) => return x.consulta("osm", "falhou", e),
    };
    match predio::no_ponto(http, lat, lon).await {
        Ok(Some(p)) => {
            x.consulta(
                "osm",
                "ok",
                format!("Prédio de {} m² no mapa", p.area_m2.round()),
            );
            x.evidencias.push(evidencia_do_predio(&p));
        }
        Ok(None) => x.consulta(
            "osm",
            "nada",
            "O prédio não está desenhado no OpenStreetMap",
        ),
        Err(e) => x.consulta("osm", "falhou", e.to_string()),
    }
}

/// As três fontes da fase 23, uma depois da outra.
pub async fn coletar(alvo: &Alvo, x: &mut Extras) {
    let http = match eng_fontes::cliente("Eng CRM") {
        Ok(h) => h,
        Err(e) => {
            for f in ["obrasgov", "diarios", "diario_jf", "osm", "transparencia"] {
                x.consulta(f, "falhou", e.to_string());
            }
            return;
        }
    };
    obrasgov(&http, alvo, x).await;
    diarios(&http, alvo, x).await;
    diario_jf(&http, alvo, x).await;
    transparencia(&http, alvo, x).await;
    planta(&http, alvo, x).await;
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn f23_evidencias_das_fontes_publicas() {
        let c = ContratoFederal {
            numero: "00002/2024".into(),
            orgao: "INSTITUTO EXEMPLO".into(),
            objeto: "REFORMA DO CAMPUS".into(),
            categoria: Some("Obras".into()),
            assinatura: NaiveDate::from_ymd_opt(2024, 3, 27),
            fim: NaiveDate::from_ymd_opt(2026, 9, 27),
            valor: Some(2_405_127.2),
            link: Some("https://exemplo/c".into()),
        };
        let e = evidencia_do_contrato(&c);
        // [F23-R01]
        assert_eq!(e.fonte, "obrasgov");
        assert!(
            e.fato.contains("00002/2024")
                && e.fato.contains("R$ 2.405.127")
                && e.fato.contains("27/09/2026"),
            "{}",
            e.fato
        );
        assert_eq!(
            (e.forca.as_str(), e.tema.as_deref()),
            ("forte", Some("obras"))
        );
        // [F23-R02]
        let m = Mencao {
            cidade: "Cidade Exemplo".into(),
            uf: "MG".into(),
            data: NaiveDate::from_ymd_opt(2026, 11, 3),
            trecho: "Alvará de construção".into(),
            url: "https://exemplo/d.pdf".into(),
        };
        let e = evidencia_da_mencao(&m);
        assert_eq!(
            e.fato,
            "Diário oficial de Cidade Exemplo/MG de 03/11/2026: \"Alvará de construção\""
        );
        // [F23-R08]
        let p = Predio {
            tipo: "industrial".into(),
            nome: None,
            area_m2: 1250.4,
            andares: Some(2),
            contem_o_ponto: true,
            link: "https://www.openstreetmap.org/way/1".into(),
        };
        let e = evidencia_do_predio(&p);
        assert_eq!(
            e.fato,
            "Prédio no endereço (OpenStreetMap): contorno de 1.250 m², industrial, 2 andar(es)."
        );
        assert_eq!(e.forca, "media");
    }

    #[test]
    fn f24_r01_evidencia_do_contrato_do_portal() {
        let c = ContratoTransparencia {
            numero: "3/2025".into(),
            objeto: "PMOC".into(),
            orgao: "Ministério Exemplo".into(),
            situacao: Some("Ativo".into()),
            inicio: NaiveDate::from_ymd_opt(2025, 1, 10),
            fim: NaiveDate::from_ymd_opt(2026, 1, 9),
            valor: Some(2500.5),
            link: "https://portaldatransparencia.gov.br/contratos/1".into(),
        };
        let e = evidencia_do_contrato_federal(&c);
        assert_eq!(e.fonte, "transparencia");
        assert!(
            e.fato.contains("Ministério Exemplo: PMOC")
                && e.fato.contains("10/01/2025 a 09/01/2026")
                && e.fato.ends_with(", ativo"),
            "{}",
            e.fato
        );
    }

    #[test]
    fn f24_r07_evidencia_do_ato_de_juiz_de_fora() {
        let a = AtoJf {
            data: NaiveDate::from_ymd_opt(2026, 12, 9),
            tipo: "Extrato de Contrato".into(),
            trecho: "EXTRATO DO CONTRATO Nº 1. Contratada: EXEMPLO LTDA".into(),
            url: "https://www.pjf.mg.gov.br/e_atos/e_atos_vis.php?id=1".into(),
        };
        let e = evidencia_do_ato_jf(&a);
        assert_eq!((e.fonte.as_str(), e.forca.as_str()), ("diario_jf", "forte"));
        assert_eq!(e.fato, "Diário Oficial de Juiz de Fora de 09/12/2026, Extrato de Contrato: \"EXTRATO DO CONTRATO Nº 1. Contratada: EXEMPLO LTDA\"");
        assert_eq!(
            e.url.as_deref(),
            Some("https://www.pjf.mg.gov.br/e_atos/e_atos_vis.php?id=1")
        );
    }
}
