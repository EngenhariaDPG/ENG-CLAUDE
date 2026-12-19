//! Raio-X: o que se sabe da empresa (lead ou cliente do CRM) antes de analisar.

use super::*;

/// CNAEs secundários, filiais e descrições a partir da base local da Receita (se importada).
async fn complemento_receita(db: &Db, cnpj: &str, e: &mut Entrada) -> Resultado<()> {
    let r = ApoioRaioX::estabelecimento(db, cnpj).await?;
    if let Some((sec, basico)) = r {
        e.secundarios = sec
            .unwrap_or_default()
            .split(',')
            .filter_map(|x| x.trim().parse().ok())
            .take(12)
            .collect();
        let n = ApoioRaioX::estabelecimentos(db, basico).await?;
        e.perfil.estabelecimentos = Some(n);
    }
    if !e.secundarios.is_empty() {
        let descr = eng_base::cadastros::cnaes_por_codigo(db, &e.secundarios).await?;
        e.perfil.atividades_secundarias = descr.into_iter().take(6).map(|c| c.descricao).collect();
    }
    Ok(())
}

/// Tira o que é do escritório de contabilidade quando a empresa não é uma: o e-mail da Receita
/// costuma ser do contador, e pesquisas antigas seguiam esse e-mail até o site dele (páginas, redes
/// e "sinais" que não são da empresa). Devolve o alerta para a tela.
pub(super) fn sem_contador(
    razao_social: &str,
    nome_fantasia: Option<&str>,
    presenca: &mut Presenca,
    fontes: &mut Vec<FonteTexto>,
) -> Option<String> {
    let alvo = crate::pesquisa::Alvo {
        razao_social: razao_social.to_string(),
        nome_fantasia: nome_fantasia.map(str::to_string),
        ..Default::default()
    };
    if crate::pesquisa::e_contabilidade(&alvo) {
        return None;
    }
    let do_contador = |u: &str| {
        crate::pesquisa::host(u).is_some_and(|h| crate::pesquisa::parece_contabilidade(&h))
    };
    let mut tirou = Vec::new();
    if presenca.site.as_deref().is_some_and(do_contador) {
        tirou.push(format!(
            "o site {}",
            presenca.site.take().unwrap_or_default()
        ));
        // as redes vieram dos links do site do contador
        presenca.redes.clear();
    }
    let antes = fontes.len();
    fontes.retain(|f| f.tipo == "busca" || !do_contador(&f.url));
    // na busca, os resultados do site do contador ("título — url\ntrecho", separados por linha em branco)
    for f in fontes.iter_mut().filter(|f| f.tipo == "busca") {
        f.texto = f
            .texto
            .split("\n\n")
            .filter(|b| {
                let primeira = b.lines().next().unwrap_or("");
                !primeira.rsplit(" — ").next().is_some_and(do_contador)
            })
            .collect::<Vec<_>>()
            .join("\n\n");
    }
    if fontes.len() < antes && tirou.is_empty() {
        tirou.push(format!("{} página(s)", antes - fontes.len()));
    }
    presenca.paginas_lidas = fontes.iter().filter(|f| f.tipo == "site").count();
    if presenca
        .email
        .as_deref()
        .is_some_and(crate::pesquisa::parece_contabilidade)
    {
        tirou.push(format!(
            "o e-mail {}",
            presenca.email.take().unwrap_or_default()
        ));
    }
    (!tirou.is_empty()).then(|| {
        format!(
            "Contato do escritório de contabilidade, não da empresa (o contador que fez o cadastro na Receita): ficou de fora {}.",
            tirou.join(", ")
        )
    })
}

/// Aplica [`sem_contador`] na entrada (com o alerta) e marca se ficou sem site.
fn tirar_do_contador(
    (razao, fantasia): (&str, Option<&str>),
    e: &mut Entrada,
    fontes: &mut Vec<FonteTexto>,
) {
    if let Some(a) = sem_contador(razao, fantasia, &mut e.presenca, fontes) {
        e.alertas_contato.push(a);
    }
    e.sem_site = e.presenca.site.is_none();
}

/// O que o Raio-X sabe de um lead.
pub async fn entrada_lead(db: &Db, lead: &Lead) -> Resultado<Entrada> {
    let mut e = Entrada {
        perfil: perfil_do_lead(lead),
        cnae: lead.cnae,
        endereco: (lead.endereco.clone(), lead.bairro.clone(), lead.cep.clone()),
        ..Default::default()
    };
    complemento_receita(db, &lead.cnpj, &mut e).await?;
    let fontes = ApoioRaioX::fontes(db, lead.id).await?;
    e.fontes = fontes
        .into_iter()
        .map(|(tipo, url, titulo, texto)| FonteTexto {
            tipo,
            url,
            titulo: titulo.unwrap_or_default(),
            texto: texto.unwrap_or_default(),
        })
        .collect();
    let v = crate::validacao::ver(db, lead.id).await?;
    e.presenca = Presenca {
        site: lead.site.clone(),
        redes: lead
            .contatos
            .as_ref()
            .map(|c| c.0.redes.clone())
            .unwrap_or_default(),
        maps: v.maps.as_ref().filter(|m| !m.nao_achou).map(|m| {
            format!(
                "{}{}",
                m.nome.clone().unwrap_or_default(),
                match m.situacao.as_deref() {
                    Some("CLOSED_PERMANENTLY") => " — fechada definitivamente",
                    Some("CLOSED_TEMPORARILY") => " — fechada temporariamente",
                    _ => "",
                }
            )
        }),
        contatos: Some(v.situacao.clone()),
        telefone: v
            .escolhidos
            .telefone
            .clone()
            .or_else(|| crate::campanha::telefone_do_lead(lead)),
        whatsapp: v.escolhidos.whatsapp.clone(),
        email: v.escolhidos.email.clone(),
        paginas_lidas: e.fontes.iter().filter(|f| f.tipo == "site").count(),
    };
    let mut fontes = std::mem::take(&mut e.fontes);
    let nomes = (lead.razao_social.as_str(), lead.nome_fantasia.as_deref());
    tirar_do_contador(nomes, &mut e, &mut fontes);
    e.fontes = fontes;
    alertas_da_validacao(&v, &mut e.alertas_contato);
    let camp = crate::campanha::buscar(db, lead.campanha_id).await?;
    if let (Some(id), Some(nome)) = (camp.servico_id, camp.servico_nome.clone()) {
        e.servico_campanha = Some((id, nome));
    }
    e.obrigacoes = super::obrigacoes::da_atividade(db, e.cnae, &e.secundarios).await?;
    // [F27-R01] as bases importadas no computador (PGFN, SIF, Semad, sanções, RNTRC, Cadastur, CNES, obras, IBAMA e
    // escolas), sem internet: a análise da IA, a nota e o Raio-X do lead leem estas evidências e consultas
    let mut x = crate::dossie::Extras::default();
    crate::dossie::coletar_bases_locais(db, &super::alvo_do_dossie(&e), &mut x).await;
    e.extras = x.evidencias;
    e.consultas = x.consultas;
    Ok(e)
}

/// O perfil do lead pelos dados da Receita.
fn perfil_do_lead(lead: &Lead) -> Perfil {
    let decisor = lead
        .decisor
        .clone()
        .or_else(|| lead.decisor_receita().map(|(n, q)| format!("{n} ({q})")));
    Perfil {
        nome: lead.nome(),
        razao_social: capitalizar(&lead.razao_social),
        cnpj: Some(lead.cnpj.clone()),
        cidade: lead.cidade.clone(),
        uf: lead.uf.clone(),
        porte: Some(crate::receita::porte_texto(lead.porte.as_deref()).to_string()),
        capital_social: lead.capital_social.filter(|c| !c.is_zero()),
        abertura: lead.data_abertura,
        idade_anos: lead
            .data_abertura
            .map(|d| (db::hoje() - d).num_days() / 365),
        atividade: lead.cnae_descricao.clone(),
        socios: lead
            .socios
            .as_ref()
            .map(|s| {
                s.0.iter()
                    .take(5)
                    .map(|x| {
                        format!(
                            "{} ({})",
                            capitalizar(&x.nome),
                            crate::receita::qualificacao(x.qualificacao)
                        )
                    })
                    .collect()
            })
            .unwrap_or_default(),
        decisor,
        ..Default::default()
    }
}

/// Alertas da validação dos contatos: contador, empresa fechada, contato sem confirmação.
fn alertas_da_validacao(v: &crate::validacao::Validacao, alertas: &mut Vec<String>) {
    for c in &v.contatos {
        if c.status == "suspeito_contador" {
            alertas.push(format!(
                "O {} {} da Receita parece ser do contador",
                if c.tipo == "email" {
                    "e-mail"
                } else {
                    "telefone"
                },
                if c.tipo == "email" {
                    c.valor.clone()
                } else {
                    eng_base::contato::formatar_telefone(&c.valor)
                }
            ));
        }
    }
    match v.situacao.as_str() {
        "fechada" => alertas.push("O Google Maps diz que a empresa fechou definitivamente".into()),
        "problema" => {
            alertas.push("Nenhum contato confiável: confirme o telefone antes de ligar".into())
        }
        "sem_confirmacao" => {
            alertas.push("Os contatos só aparecem na Receita (podem estar desatualizados)".into())
        }
        _ => {}
    }
}

/// "Nome (cargo)" do contato da empresa.
fn nome_e_cargo((n, c): &(String, Option<String>)) -> String {
    format!(
        "{n}{}",
        c.as_deref().map(|x| format!(" ({x})")).unwrap_or_default()
    )
}

/// O que o Raio-X sabe de uma empresa do CRM.
pub async fn entrada_empresa(
    db: &Db,
    empresa_id: i64,
    fontes: Vec<FonteTexto>,
    site: Option<String>,
    redes: Vec<String>,
) -> Resultado<Entrada> {
    let emp = eng_base::empresa::empresa_buscar(db, empresa_id).await?;
    let mut e = Entrada::default();
    let nome = emp
        .nome_fantasia
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or(emp.razao_social.clone());
    // CNAE: "4120-4/00 - Construção de edifícios" (gravado no cadastro)
    let cnae = emp
        .cnae
        .as_deref()
        .and_then(|c| eng_base::cadastros::ler_cnae(c.split(" - ").next().unwrap_or(c)));
    let contatos = ApoioRaioX::contatos(db, empresa_id).await?;
    e.perfil = Perfil {
        nome,
        razao_social: emp.razao_social.clone(),
        cnpj: emp.cnpj.clone(),
        cidade: emp.cidade.clone(),
        uf: emp.uf.clone(),
        porte: emp.porte.clone(),
        abertura: emp.data_abertura,
        idade_anos: emp.data_abertura.map(|d| (db::hoje() - d).num_days() / 365),
        atividade: emp
            .cnae
            .as_deref()
            .map(|c| c.split(" - ").nth(1).unwrap_or(c).to_string()),
        socios: contatos.iter().map(nome_e_cargo).collect(),
        decisor: contatos.first().map(nome_e_cargo),
        ..Default::default()
    };
    e.cnae = cnae;
    e.endereco = (emp.endereco.clone(), emp.bairro.clone(), emp.cep.clone());
    if let Some(c) = &emp.cnpj {
        complemento_receita(db, c, &mut e).await?;
        let cap = ApoioRaioX::capital_social(db, c).await?;
        e.perfil.capital_social = cap.filter(|x| !x.is_zero());
    }
    e.presenca = Presenca {
        site: site.clone(),
        redes,
        telefone: emp.telefone.clone(),
        email: emp.email.clone(),
        paginas_lidas: fontes.iter().filter(|f| f.tipo == "site").count(),
        ..Default::default()
    };
    let mut fontes = fontes;
    let nomes = (emp.razao_social.as_str(), emp.nome_fantasia.as_deref());
    tirar_do_contador(nomes, &mut e, &mut fontes);
    if let Some(t) = &emp.telefone {
        if let Some(c) = &emp.cnpj {
            let n = crate::validacao::empresas_com_telefone(db, t, c)
                .await
                .unwrap_or(0);
            if n >= 5 {
                e.alertas_contato.push(format!(
                    "O telefone cadastrado aparece em mais {n} empresas da base da Receita (provável contador)"
                ));
            }
        }
    }
    e.fontes = fontes;
    Ok(e)
}

/// [F30-R03] O que o Raio-X sabe de um CNPJ só pela base da Receita e pelas bases importadas (sem internet). Serve
/// para a empresa de uma obra do CNO que ainda não é lead nem empresa do CRM. `None`: o CNPJ não está na base.
pub async fn entrada_cnpj(db: &Db, cnpj: &str) -> Resultado<Option<Entrada>> {
    let Some(r) = ApoioRaioX::da_receita(db, cnpj).await? else {
        return Ok(None);
    };
    let socios = r.socios.as_ref().map(|s| s.0.clone()).unwrap_or_default();
    let mut e = Entrada {
        perfil: perfil_da_receita(&r, &socios),
        cnae: r.cnae,
        endereco: (r.endereco.clone(), r.bairro.clone(), r.cep.clone()),
        ..Default::default()
    };
    // a Receita só guarda os ativos das UFs importadas: a filial da obra pode faltar, e a matriz vale no lugar dela
    if r.cnpj != cnpj {
        e.alertas_contato.push(format!(
            "O CNPJ da obra não está na base da Receita importada: estes são os dados do CNPJ {} (mesma empresa)",
            cnpj_formatado(&r.cnpj)
        ));
    }
    complemento_receita(db, &r.cnpj, &mut e).await?;
    e.presenca = Presenca {
        telefone: r.telefone1.clone().or_else(|| r.telefone2.clone()),
        email: r.email.clone(),
        contatos: Some("sem_confirmacao".into()),
        ..Default::default()
    };
    e.alertas_contato
        .push("Os contatos só aparecem na Receita (podem estar desatualizados)".into());
    e.sem_site = true;
    e.obrigacoes = super::obrigacoes::da_atividade(db, e.cnae, &e.secundarios).await?;
    // as mesmas bases importadas do Raio-X do lead (F27-R01)
    let mut x = crate::dossie::Extras::default();
    crate::dossie::coletar_bases_locais(db, &super::alvo_do_dossie(&e), &mut x).await;
    e.extras = x.evidencias;
    e.consultas = x.consultas;
    Ok(Some(e))
}

/// O perfil pela base da Receita (como o do lead: nomes sem CAIXA ALTA, os 5 primeiros sócios e o decisor).
fn perfil_da_receita(r: &super::repositorio::DaReceita, socios: &[crate::campanha::SocioLead]) -> Perfil {
    let fantasia = r.nome_fantasia.as_deref().filter(|f| !f.trim().is_empty());
    Perfil {
        nome: capitalizar(fantasia.unwrap_or(&r.razao_social)),
        razao_social: capitalizar(&r.razao_social),
        cnpj: Some(r.cnpj.clone()),
        cidade: r.cidade.clone(),
        uf: r.uf.clone(),
        porte: Some(crate::receita::porte_texto(r.porte.as_deref()).to_string()),
        capital_social: r.capital_social.filter(|c| !c.is_zero()),
        abertura: r.data_abertura,
        idade_anos: r.data_abertura.map(|d| (db::hoje() - d).num_days() / 365),
        atividade: r.cnae_descricao.clone(),
        socios: socios
            .iter()
            .take(5)
            .map(|x| {
                format!(
                    "{} ({})",
                    capitalizar(&x.nome),
                    crate::receita::qualificacao(x.qualificacao)
                )
            })
            .collect(),
        decisor: crate::campanha::decisor_dos_socios(socios).map(|(n, q)| format!("{n} ({q})")),
        ..Default::default()
    }
}

/// 12345678000199 → 12.345.678/0001-99 (outro tamanho fica como veio).
fn cnpj_formatado(c: &str) -> String {
    if c.len() != 14 || !c.bytes().all(|b| b.is_ascii_digit()) {
        return c.to_string();
    }
    format!("{}.{}.{}/{}-{}", &c[..2], &c[2..5], &c[5..8], &c[8..12], &c[12..])
}
