//! O relatório de cada inspeção no ERP (F8-R06 e F8-R08): junta o que a inspeção gravou (dentro da mesma
//! transação, porque as linhas novas ainda não aparecem fora dela), gera o PDF com [`crate::pdf::relatorio`],
//! guarda no cofre e cria o documento do cliente (a locadora), tipo "relatório", ligado à inspeção.
//!
//! O ERP gera o próprio PDF com o mesmo código do celular: o celular não precisa mandar o PDF pela rede.

use crate::inspecao::{Foto, NovaInspecao, Pendencia, PlanoPendencias};
use crate::inspecoes;
use crate::inspecoes_repositorio::Inspecoes;
use crate::modelo::{Ajustes, TipoCampo};
use crate::pdf::relatorio::{self, DadosRelatorio, ItemDoRelatorio, PendenciaDoRelatorio};
use crate::repositorio::{Equipamentos, Estadias, Obras, Tipos};
use eng_erp_cadastro::empresa::modelo::Empresa;
use eng_erp_documentos::modelo::{AlvoDocumento, DadosDocumento};
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tempo::data_br;
use eng_plataforma::Tx;
use eng_sistema::arquivos;

/// O que o relatório precisa além da inspeção.
pub(crate) struct Fontes<'a> {
    /// A inspeção gravada agora.
    pub inspecao_id: i64,
    /// O código dela (INS-…).
    pub codigo: &'a str,
    /// A passagem pela obra.
    pub estadia_id: i64,
    /// O plano das pendências desta inspeção.
    pub plano: &'a PlanoPendencias,
    /// As pendências que estavam abertas antes desta inspeção.
    pub abertas: &'a [Pendencia],
    /// O cadastro da empresa (o RT e o CREA).
    pub empresa: &'a Empresa,
    /// Os ajustes (título, rodapé, logo).
    pub ajustes: &'a Ajustes,
}

/// Lê as fotos do cofre (a que sumiu fica de fora; o relatório não para por ela).
async fn bytes(fotos: &[Foto]) -> Vec<Vec<u8>> {
    let mut saida = Vec::new();
    for f in fotos {
        if let Ok(b) = inspecoes::ler_foto(f).await {
            saida.push(b);
        }
    }
    saida
}

/// O logo dos ajustes ("sha256.extensao" no cofre).
async fn logo(a: &Ajustes) -> Option<Vec<u8>> {
    let (sha256, extensao) = a.relatorio_logo.as_deref()?.split_once('.')?;
    let f = Foto {
        sha256: sha256.into(),
        extensao: extensao.into(),
    };
    inspecoes::ler_foto(&f).await.ok()
}

/// O valor de um campo próprio como a pessoa lê (a data em dd/mm/aaaa).
fn valor_de_campo(tipo: TipoCampo, valor: &str) -> String {
    match (tipo, chrono::NaiveDate::parse_from_str(valor, "%Y-%m-%d")) {
        (TipoCampo::Data, Ok(d)) => data_br(d),
        _ => valor.to_string(),
    }
}

/// As linhas da ficha do relatório: a inspeção, a locadora, a obra, o equipamento e o RT.
async fn ficha(
    tx: &mut Tx<'_>,
    n: &NovaInspecao,
    f: &Fontes<'_>,
) -> Resultado<(Vec<(String, String)>, i64, String)> {
    let e = Equipamentos::travar(tx, n.equipamento_id).await?;
    let s = Estadias::travar(tx, f.estadia_id).await?;
    let obra = Obras::travar(tx, s.obra_id).await?.dados();
    let tipo = Tipos::travar(tx, e.tipo_id).await?.dados()?;
    let d = e.dados();
    let mut linhas: Vec<(String, String)> = vec![
        (
            "Inspeção".into(),
            format!("{} · {}", f.codigo, data_br(n.data)),
        ),
        ("Locadora".into(), e.parceiro_nome.clone()),
        ("Obra".into(), s.obra_nome.clone()),
    ];
    let endereco: Vec<String> = [
        obra.endereco,
        obra.cidade.map(|c| {
            format!(
                "{c}{}",
                obra.uf.map(|u| format!("/{u}")).unwrap_or_default()
            )
        }),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut opcional = |rotulo: &str, valor: Option<String>| {
        if let Some(v) = valor.filter(|v| !v.is_empty()) {
            linhas.push((rotulo.into(), v));
        }
    };
    opcional("Endereço da obra", Some(endereco.join(" — ")));
    opcional("Construtora", s.construtora.clone());
    opcional(
        "Equipamento",
        Some(format!(
            "{} · {} · {}",
            d.identificacao, e.codigo, tipo.nome
        )),
    );
    opcional(
        "Fabricante e modelo",
        Some(
            [d.fabricante, d.modelo]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" "),
        ),
    );
    opcional("Número de série", d.numero_serie);
    opcional("Capacidade", d.capacidade);
    for c in &tipo.campos {
        opcional(
            &c.rotulo,
            d.campos.get(&c.id).map(|v| valor_de_campo(c.tipo, v)),
        );
    }
    let rt = match (&f.empresa.responsavel_tecnico, &f.empresa.registro_crea) {
        (Some(nome), Some(crea)) => Some(format!("{nome} — CREA {crea}")),
        (nome, crea) => nome.clone().or(crea.clone()),
    };
    opcional("Responsável técnico", rt);
    Ok((linhas, e.parceiro_id, d.identificacao))
}

/// As pendências do relatório: as novas (dos itens), as corrigidas e as que continuam (das abertas).
async fn pendencias(n: &NovaInspecao, f: &Fontes<'_>) -> [Vec<PendenciaDoRelatorio>; 3] {
    let mut novas = Vec::new();
    for k in &f.plano.novas {
        let i = &n.itens[*k];
        novas.push(PendenciaDoRelatorio {
            texto: i.texto.clone(),
            aberta_em: Some(n.data),
            observacao: i.observacao.clone(),
            fotos: bytes(&i.fotos).await,
        });
    }
    let mut outras = [Vec::new(), Vec::new()];
    for (k, lista) in [&f.plano.corrigidas, &f.plano.continuam]
        .into_iter()
        .enumerate()
    {
        for r in lista {
            let Some(p) = f.abertas.iter().find(|p| p.id == r.pendencia_id) else {
                continue;
            };
            outras[k].push(PendenciaDoRelatorio {
                texto: p.texto.clone(),
                aberta_em: Some(p.aberta_em),
                observacao: r.observacao.clone(),
                fotos: bytes(&r.fotos).await,
            });
        }
    }
    let [corrigidas, continuam] = outras;
    [novas, corrigidas, continuam]
}

/// Gera o PDF da inspeção, guarda no cofre e cria o documento da locadora, tudo na transação da inspeção.
pub(crate) async fn gravar(tx: &mut Tx<'_>, n: &NovaInspecao, f: &Fontes<'_>) -> Resultado<()> {
    let (linhas, locadora, identificacao) = ficha(tx, n, f).await?;
    let mut itens = Vec::new();
    for i in &n.itens {
        itens.push(ItemDoRelatorio {
            texto: i.texto.clone(),
            resposta: Some(i.resposta),
            observacao: i.observacao.clone(),
            fotos: bytes(&i.fotos).await,
        });
    }
    let [novas, corrigidas, continuam] = pendencias(n, f).await;
    let empresa = f
        .empresa
        .nome_fantasia
        .clone()
        .filter(|x| !x.is_empty())
        .unwrap_or_else(|| f.empresa.razao_social.clone());
    let dados = DadosRelatorio {
        titulo: f.ajustes.relatorio_titulo.clone(),
        rodape: f.ajustes.relatorio_rodape.clone(),
        logo: logo(f.ajustes).await,
        empresa,
        ficha: linhas.clone(),
        itens,
        novas,
        corrigidas,
        continuam,
        observacoes: n.observacoes.clone(),
    };
    let pdf = tokio::task::spawn_blocking(move || relatorio::gerar(&dados))
        .await
        .map_err(|e| Erro::Regra(e.to_string()))??;
    let nome = format!("inspecao-{}.pdf", f.codigo);
    let n2 = nome.clone();
    let g = tokio::task::spawn_blocking(move || arquivos::guardar_bytes(&n2, &pdf))
        .await
        .map_err(|e| Erro::Regra(e.to_string()))??;
    let obra = linhas
        .iter()
        .find(|(r, _)| r == "Obra")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    let ficha_doc = DadosDocumento {
        tipo: "relatorio".into(),
        titulo: format!("Inspeção de {identificacao} — {obra} — {}", data_br(n.data)),
        numero: Some(f.codigo.to_string()),
        emitido_em: Some(n.data),
        validade: None,
        alvo: AlvoDocumento::Parceiro,
        alvo_id: Some(locadora),
        observacoes: Some("Relatório gerado pelo Eng ERP a partir da inspeção (fase 8).".into()),
    };
    let documento =
        eng_erp_documentos::servico::criar_na_transacao(tx, ficha_doc, &nome, &g).await?;
    Inspecoes::ligar_pdf(tx, f.inspecao_id, documento, &g.sha256).await?;
    let registro = serde_json::json!({ "documento_id": documento, "pdf_sha256": g.sha256 });
    auditar::<(), _>(
        tx,
        "inspecao",
        f.inspecao_id,
        "relatorio",
        None,
        Some(&registro),
    )
    .await
}
