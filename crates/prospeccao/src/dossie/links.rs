//! Consultas que você abre no navegador: as fontes pedem captcha ou login, e o Eng não tenta
//! burlar (ADR 0026). Os endereços foram conferidos em 05/11/2026; o Jusbrasil e as redes entram
//! pela busca do Google, que é pública.

use super::Alvo;
use super::LinkConsulta;

fn google(q: &str) -> String {
    let q: String = q
        .chars()
        .map(|c| match c {
            ' ' => "+".to_string(),
            '"' => "%22".to_string(),
            ':' => "%3A".to_string(),
            '&' => "%26".to_string(),
            c => c.to_string(),
        })
        .collect();
    format!("https://www.google.com/search?q={q}")
}

fn link(rotulo: &str, url: String, motivo: &str) -> LinkConsulta {
    LinkConsulta {
        rotulo: rotulo.into(),
        url,
        motivo: motivo.into(),
    }
}

/// Os links para a empresa (os de certidão pedem o CNPJ, que a tela copia).
pub fn links(alvo: &Alvo, lugar: Option<&super::maps::Lugar>) -> Vec<LinkConsulta> {
    let nome = alvo.nome.trim();
    let mut v = Vec::new();
    if alvo.cnpj.is_some() {
        v.push(link(
            "Certidão de débitos trabalhistas (TST)",
            "https://cndt-certidao.tst.jus.br/inicio.faces".into(),
            "Condenação ou acordo trabalhista não pago: risco de não receber e impede licitar",
        ));
        if alvo.uf.as_deref() == Some("MG") {
            v.push(link(
                "Ações trabalhistas no TRT da 3ª Região (CEAT)",
                "https://pje.trt3.jus.br/certidoes/trabalhista/emissao".into(),
                "Processos trabalhistas contra o CNPJ; acidente ou insalubridade indicam falta de laudo e NR",
            ));
            v.push(link(
                "Regularidade nos Bombeiros de MG (Infoscip)",
                "https://www.prevencaobombeiros.mg.gov.br/".into(),
                "Consultas > Regularidade de Edificação, pelo CNPJ: AVCB vencido ou ausente",
            ));
        }
        v.push(link(
            "Tanque próprio de combustível (ANP)",
            "https://spa.anp.gov.br/".into(),
            "Relatório de PAs Ativos, pelo CNPJ (tem captcha): tanque de 15 m³ ou mais pede NR-20 e SPDA",
        ));
    }
    if alvo.uf.as_deref() == Some("MG") {
        v.push(link(
            "Licitações das prefeituras de MG (TCE-MG)",
            "https://dadosabertos.tce.mg.gov.br/".into(),
            "Quem participou de cada licitação municipal, inclusive quem perdeu (o PNCP só mostra quem ganhou)",
        ));
    }
    v.push(link(
        "Processos na Justiça (Jusbrasil, pelo Google)",
        google(&format!(
            "\"{}\" site:jusbrasil.com.br",
            alvo.razao_social.trim()
        )),
        "Reclamações trabalhistas e ações civis; olhe só o que é da empresa",
    ));
    v.push(link(
        "Instagram e Facebook",
        google(&format!(
            "\"{nome}\" {} (site:instagram.com OR site:facebook.com)",
            alvo.cidade.clone().unwrap_or_default()
        )),
        "Fotos de obra, equipamento e novidades",
    ));
    v.push(link(
        "LinkedIn da empresa",
        google(&format!("\"{nome}\" site:linkedin.com/company")),
        "Funcionários, cargos e vagas (o LinkedIn não permite coleta automática)",
    ));
    v.push(link(
        "Vagas abertas",
        google(&format!(
            "\"{nome}\" vagas {}",
            alvo.cidade.clone().unwrap_or_default()
        )),
        "A vaga diz o que a empresa opera (caldeira, munck, manutenção elétrica)",
    ));
    if let Some(l) = lugar.and_then(|l| l.link()) {
        v.push(link("Google Maps", l, "Fotos, avaliações e horário"));
    }
    v
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn links_de_certidao_so_com_cnpj_e_de_mg_so_em_mg() {
        let mut a = Alvo {
            nome: "Acme".into(),
            razao_social: "Acme Ltda".into(),
            ..Default::default()
        };
        assert!(links(&a, None).iter().all(|l| !l.rotulo.contains("TST")));
        a.cnpj = Some("12345678000199".into());
        a.uf = Some("SP".into());
        let l = links(&a, None);
        assert!(l.iter().any(|x| x.rotulo.contains("TST")));
        assert!(l.iter().all(|x| !x.rotulo.contains("Bombeiros")));
        a.uf = Some("MG".into());
        let l = links(&a, None);
        assert!(l.iter().any(|x| x.rotulo.contains("Bombeiros")));
        let j = l.iter().find(|x| x.rotulo.contains("Jusbrasil")).unwrap();
        assert_eq!(
            j.url,
            "https://www.google.com/search?q=%22Acme+Ltda%22+site%3Ajusbrasil.com.br"
        );
    }
}
