//! Coleta dos contatos fora da Receita: o que a pesquisa guardou (site, busca, redes sociais).

use super::*;

#[derive(Debug, Clone, Default)]
pub(super) struct Achado {
    pub(super) tipo: String,
    pub(super) valor: String,
    pub(super) da_receita: bool,
    pub(super) fontes: Vec<FonteContato>,
}

#[derive(Default)]
pub(super) struct Achados {
    pub(super) itens: Vec<Achado>,
}

impl Achados {
    pub(super) fn chave(tipo: &str, valor: &str) -> Option<String> {
        match tipo {
            "telefone" | "whatsapp" => chave_telefone(valor),
            _ => normalizar_email(valor),
        }
    }

    pub(super) fn achar(&mut self, tipo: &str, valor: &str) -> Option<&mut Achado> {
        let k = Self::chave(tipo, valor)?;
        self.itens
            .iter_mut()
            .find(|a| a.tipo == tipo && Self::chave(&a.tipo, &a.valor).as_deref() == Some(&k))
    }

    /// Junta o contato (mesmo número com/sem 9 = o mesmo contato).
    pub(super) fn somar(&mut self, tipo: &str, valor: &str, fonte: FonteContato, da_receita: bool) {
        let normal = match tipo {
            "telefone" | "whatsapp" => normalizar_telefone(valor),
            _ => normalizar_email(valor),
        };
        let Some(normal) = normal else { return };
        if let Some(a) = self.achar(tipo, &normal) {
            if normal.len() > a.valor.len() && tipo != "email" {
                a.valor = normal; // prefere o número com o 9
            }
            a.da_receita |= da_receita;
            if !a
                .fontes
                .iter()
                .any(|f| f.tipo == fonte.tipo && f.url == fonte.url)
            {
                a.fontes.push(fonte);
            }
            return;
        }
        if self.itens.len() >= 30 {
            return;
        }
        self.itens.push(Achado {
            tipo: tipo.into(),
            valor: normal,
            da_receita,
            fontes: vec![fonte],
        });
    }

    /// Credita uma fonte num contato que já existe (não cria contato novo).
    pub(super) fn creditar(&mut self, tipo: &str, valor: &str, fonte: FonteContato) {
        if let Some(a) = self.achar(tipo, valor) {
            if !a
                .fontes
                .iter()
                .any(|f| f.tipo == fonte.tipo && f.url == fonte.url)
            {
                a.fontes.push(fonte);
            }
        }
    }
}

/// Classifica um resultado de busca pelo endereço.
pub(super) fn tipo_resultado(url: &str) -> &'static str {
    match host(url) {
        Some(h) if pesquisa::e_rede(&h) => "rede_social",
        Some(h) if pesquisa::e_diretorio(&h) || h.ends_with(".gov.br") => "diretorio",
        Some(_) => "busca",
        None => "diretorio",
    }
}

/// Lê o texto guardado de uma busca ("título — url\ntrecho", separados por linha em branco).
pub(super) fn blocos_busca(texto: &str) -> Vec<(String, String, String)> {
    texto
        .split("\n\n")
        .filter_map(|b| {
            let (primeira, resto) = b.split_once('\n').unwrap_or((b, ""));
            let (titulo, url) = primeira.rsplit_once(" — ")?;
            Some((titulo.trim().into(), url.trim().into(), resto.into()))
        })
        .collect()
}

/// Telefones e e-mails de um texto, creditados a uma fonte (resultado de busca ou página).
fn somar_do_texto(a: &mut Achados, textos: &[&str], tipo: &str, url: &str, titulo: String) {
    let c = extrair_contatos(textos, &[]);
    let fonte = FonteContato {
        tipo: tipo.into(),
        url: Some(url.to_string()),
        titulo,
    };
    for t in c.telefones {
        a.somar("telefone", &t, fonte.clone(), false);
    }
    for e in c.emails {
        a.somar("email", &e, fonte.clone(), false);
    }
}

pub(super) async fn coletar_web(db: &Db, lead: &Lead, a: &mut Achados) -> Resultado<()> {
    let fontes = ApoioValidacao::fontes(db, lead.id).await?;
    for f in &fontes {
        let texto = f.texto.as_deref().unwrap_or("");
        // páginas do escritório de contabilidade (pesquisas antigas seguiam o e-mail do contador)
        if f.tipo != "busca" && super::do_contador(&host(&f.url).unwrap_or_default(), lead) {
            continue;
        }
        // página dos primeiros resultados: só dá contato se tiver o CNPJ (o trecho em volta dele)
        if f.tipo == "resultado" {
            if pesquisa::menciona_cnpj(texto, &lead.cnpj) {
                let titulo = f.titulo.clone().unwrap_or_default();
                somar_do_texto(a, &[texto], tipo_resultado(&f.url), &f.url, titulo);
            }
            continue;
        }
        // o Maps lido da página entra pela validação (campo maps do lead), não como site
        if f.tipo == "maps" {
            continue;
        }
        if f.tipo == "busca" {
            for (titulo, url, trecho) in blocos_busca(texto) {
                if !super::do_contador(&host(&url).unwrap_or_default(), lead) {
                    let textos = [trecho.as_str(), titulo.as_str()];
                    somar_do_texto(a, &textos, tipo_resultado(&url), &url, titulo.clone());
                }
            }
            continue;
        }
        let tipo = if f.tipo == "rede_social" {
            "rede_social"
        } else {
            "site"
        };
        let c = extrair_contatos(&[texto], &[]);
        let fonte = FonteContato {
            tipo: tipo.into(),
            url: Some(f.url.clone()),
            titulo: f.titulo.clone().unwrap_or_default(),
        };
        for t in c.telefones {
            a.somar("telefone", &t, fonte.clone(), false);
        }
        for e in c.emails {
            a.somar("email", &e, fonte.clone(), false);
        }
        for w in c.whatsapp {
            a.somar("whatsapp", &w, fonte.clone(), false);
        }
    }
    // o que a pesquisa juntou dos links do site (wa.me, mailto) ou o engenheiro anotou
    if let Some(c) = &lead.contatos {
        let fonte = |t: &str| FonteContato {
            tipo: if lead.site.is_some() {
                "site"
            } else {
                "pesquisa"
            }
            .into(),
            url: lead.site.clone(),
            titulo: t.into(),
        };
        for w in &c.0.whatsapp {
            a.somar("whatsapp", w, fonte("Link de WhatsApp no site"), false);
            a.creditar("telefone", w, fonte("Link de WhatsApp no site"));
        }
        for e in &c.0.emails {
            if a.achar("email", e).is_none() {
                a.somar("email", e, fonte("Encontrado na pesquisa"), false);
            }
        }
        for t in &c.0.telefones {
            if a.achar("telefone", t).is_none() {
                a.somar("telefone", t, fonte("Encontrado na pesquisa"), false);
            }
        }
    }
    Ok(())
}
