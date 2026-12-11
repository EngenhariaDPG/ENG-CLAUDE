//! O relatório de cada inspeção no ERP (F8-R06 e F8-R08): junta o que a inspeção gravou (dentro da mesma
//! transação, porque as linhas novas ainda não aparecem fora dela), gera o PDF com [`crate::pdf::relatorio`],
//! guarda no cofre e cria o documento do cliente (a locadora), tipo "relatório", ligado à inspeção.
//!
//! O ERP gera o próprio PDF com o mesmo código do celular: o celular não precisa mandar o PDF pela rede.

use crate::imagens;
use crate::inspecao::{Foto, NovaInspecao, Pendencia, PlanoPendencias};
use crate::inspecoes;
use crate::inspecoes_repositorio::Inspecoes;
use crate::modelo::{Ajustes, TipoCampo};
use crate::pdf::layout::CHAVES;
use crate::pdf::relatorio::{
    self, AssinaturaDoRelatorio, DadosRelatorio, ItemDoRelatorio, PendenciaDoRelatorio, Valor,
};
use crate::repositorio::{Equipamentos, Estadias, Obras, Tipos};
use eng_erp_cadastro::empresa::modelo::Empresa;
use eng_erp_documentos::modelo::{AlvoDocumento, DadosDocumento};
use eng_erp_inspecao_base::checklist::valor_para_ler;
use eng_erp_inspecao_base::modelo_checklist::DadosModelo;
use eng_erp_inspecao_base::pdf::layout::Layout;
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
    /// O modelo que a inspeção seguiu (F11-R03): o relatório sai pelos blocos dele.
    pub modelo: Option<&'a DadosModelo>,
}

/// O nome da empresa no relatório: o nome fantasia ou a razão social.
pub(crate) fn nome_da_empresa(e: &Empresa) -> String {
    e.nome_fantasia
        .clone()
        .filter(|x| !x.is_empty())
        .unwrap_or_else(|| e.razao_social.clone())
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
pub(crate) async fn logo(a: &Ajustes) -> Option<Vec<u8>> {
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

/// A ficha do relatório: os dados pela chave (o bloco de dados e as variáveis, F11-R03) e as linhas de sempre.
struct Ficha {
    /// As linhas da ficha de sempre (F8-R06).
    linhas: Vec<(String, String)>,
    /// Os dados pela chave.
    valores: Vec<Valor>,
    /// A locadora (o documento fica nela).
    locadora: i64,
    /// A identificação do equipamento.
    identificacao: String,
}

/// Um dado pela chave, com o rótulo de [`CHAVES`]; o valor vazio fica de fora.
fn guardar(valores: &mut Vec<Valor>, chave: &str, valor: Option<String>) {
    let Some(v) = valor
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
    else {
        return;
    };
    let rotulo = CHAVES
        .iter()
        .find(|(k, _)| *k == chave)
        .map(|(_, r)| *r)
        .unwrap_or(chave);
    valores.push(Valor {
        chave: chave.into(),
        rotulo: rotulo.into(),
        valor: v,
    });
}

/// O valor de uma chave já guardada.
fn achar(valores: &[Valor], chave: &str) -> Option<String> {
    valores
        .iter()
        .find(|v| v.chave == chave)
        .map(|v| v.valor.clone())
}

/// Os dados da inspeção, da locadora, da obra, do equipamento e do RT.
async fn ficha(tx: &mut Tx<'_>, n: &NovaInspecao, f: &Fontes<'_>) -> Resultado<Ficha> {
    let e = Equipamentos::travar(tx, n.equipamento_id).await?;
    let s = Estadias::travar(tx, f.estadia_id).await?;
    let obra = Obras::travar(tx, s.obra_id).await?.dados();
    let tipo = Tipos::travar(tx, e.tipo_id).await?.dados()?;
    let d = e.dados();
    let cidade = obra.cidade.map(|c| {
        format!(
            "{c}{}",
            obra.uf.map(|u| format!("/{u}")).unwrap_or_default()
        )
    });
    let endereco: Vec<String> = [obra.endereco, cidade].into_iter().flatten().collect();
    let rt = match (&f.empresa.responsavel_tecnico, &f.empresa.registro_crea) {
        (Some(nome), Some(crea)) => Some(format!("{nome} — CREA {crea}")),
        (nome, crea) => nome.clone().or(crea.clone()),
    };
    let mut v = Vec::new();
    guardar(&mut v, "inspecao", Some(f.codigo.to_string()));
    guardar(&mut v, "data", Some(data_br(n.data)));
    guardar(&mut v, "cliente", Some(e.parceiro_nome.clone()));
    guardar(&mut v, "obra", Some(s.obra_nome.clone()));
    guardar(&mut v, "endereco", Some(endereco.join(" — ")));
    guardar(&mut v, "construtora", s.construtora.clone());
    guardar(&mut v, "equipamento", Some(d.identificacao.clone()));
    guardar(&mut v, "codigo", Some(e.codigo.clone()));
    guardar(&mut v, "tipo", Some(tipo.nome.clone()));
    guardar(&mut v, "fabricante", d.fabricante.clone());
    guardar(&mut v, "modelo", d.modelo.clone());
    guardar(&mut v, "numero_serie", d.numero_serie.clone());
    guardar(&mut v, "capacidade", d.capacidade.clone());
    guardar(&mut v, "inspetor", f.empresa.responsavel_tecnico.clone());
    guardar(&mut v, "crea", f.empresa.registro_crea.clone());
    guardar(&mut v, "observacoes", n.observacoes.clone());
    let proxima = s.periodicidade().ok().and_then(|p| p.somar(n.data));
    guardar(&mut v, "proxima", proxima.map(data_br));
    // os campos próprios do tipo: "campo:ID" no bloco de dados
    let mut campos: Vec<(String, String)> = Vec::new();
    for c in &tipo.campos {
        let Some(valor) = d
            .campos
            .get(&c.id)
            .map(|x| valor_de_campo(c.tipo, x))
            .filter(|x| !x.is_empty())
        else {
            continue;
        };
        v.push(Valor {
            chave: format!("campo:{}", c.id),
            rotulo: c.rotulo.clone(),
            valor: valor.clone(),
        });
        campos.push((c.rotulo.clone(), valor));
    }
    let linhas = linhas_de_sempre(&v, &campos, rt);
    Ok(Ficha {
        linhas,
        valores: v,
        locadora: e.parceiro_id,
        identificacao: d.identificacao,
    })
}

/// As linhas da ficha de sempre (F8-R06): a inspeção, a locadora, a obra, o equipamento, os campos e o RT.
fn linhas_de_sempre(
    v: &[Valor],
    campos: &[(String, String)],
    rt: Option<String>,
) -> Vec<(String, String)> {
    let junto = |chaves: &[&str], sep: &str| {
        let partes: Vec<String> = chaves.iter().filter_map(|c| achar(v, c)).collect();
        (!partes.is_empty()).then(|| partes.join(sep))
    };
    let mut linhas: Vec<(String, String)> = Vec::new();
    let mut por = |rotulo: &str, valor: Option<String>| {
        if let Some(x) = valor.filter(|x| !x.is_empty()) {
            linhas.push((rotulo.into(), x));
        }
    };
    por("Inspeção", junto(&["inspecao", "data"], " · "));
    por("Locadora", achar(v, "cliente"));
    por("Obra", achar(v, "obra"));
    por("Endereço da obra", achar(v, "endereco"));
    por("Construtora", achar(v, "construtora"));
    por(
        "Equipamento",
        junto(&["equipamento", "codigo", "tipo"], " · "),
    );
    por("Fabricante e modelo", junto(&["fabricante", "modelo"], " "));
    por("Número de série", achar(v, "numero_serie"));
    por("Capacidade", achar(v, "capacidade"));
    for (rotulo, valor) in campos {
        por(rotulo, Some(valor.clone()));
    }
    por("Responsável técnico", rt);
    linhas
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
            responsavel: i.definicao.responsavel,
        });
    }
    // F14-R02: as fora do checklist também são novas
    for p in &n.fora_do_checklist {
        novas.push(PendenciaDoRelatorio {
            texto: p.texto_da_pendencia(),
            aberta_em: Some(n.data),
            observacao: p.observacao.clone(),
            fotos: bytes(&p.fotos).await,
            responsavel: p.responsavel,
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
                // a troca desta visita vale já neste relatório (F18-R01)
                responsavel: r.responsavel.unwrap_or(p.responsavel),
            });
        }
    }
    let [corrigidas, continuam] = outras;
    [novas, corrigidas, continuam]
}

/// As perguntas respondidas (com o valor pronto para ler) e as assinaturas, com os arquivos lidos do cofre.
async fn itens_e_assinaturas(
    n: &NovaInspecao,
) -> (Vec<ItemDoRelatorio>, Vec<AssinaturaDoRelatorio>) {
    let mut itens = Vec::new();
    for i in &n.itens {
        itens.push(ItemDoRelatorio {
            texto: i.texto.clone(),
            resposta: Some(i.resposta),
            secao: i.definicao.secao.clone(),
            referencia: i.definicao.referencia.clone(),
            valor: valor_para_ler(&i.definicao, i.valor.as_deref()),
            observacao: i.observacao.clone(),
            fotos: bytes(&i.fotos).await,
            responsavel: i.definicao.responsavel,
        });
    }
    let mut assinaturas = Vec::new();
    for a in &n.assinaturas {
        // a assinatura cujo desenho sumiu do cofre fica de fora; o relatório não para por ela
        let Ok(imagem) = inspecoes::ler_foto(&a.imagem).await else {
            continue;
        };
        assinaturas.push(AssinaturaDoRelatorio {
            papel: a.papel.clone(),
            nome: a.nome.clone(),
            cargo: a.cargo.clone(),
            imagem,
        });
    }
    (itens, assinaturas)
}

/// O relatório montado: os dados para o PDF, a locadora (o documento fica nela) e a identificação do equipamento.
pub(crate) struct Montado {
    /// Os dados do PDF.
    pub dados: DadosRelatorio,
    /// A locadora.
    pub locadora: i64,
    /// A identificação do equipamento.
    pub identificacao: String,
}

/// Monta os dados do relatório da inspeção: a ficha, as perguntas, as `pendencias` (novas, corrigidas, continuam),
/// as assinaturas e as imagens do modelo. O mesmo serve ao PDF da inspeção e ao laudo (fase 12).
pub(crate) async fn montar(
    tx: &mut Tx<'_>,
    n: &NovaInspecao,
    f: &Fontes<'_>,
    pendencias: [Vec<PendenciaDoRelatorio>; 3],
) -> Resultado<Montado> {
    let Ficha {
        linhas,
        valores,
        locadora,
        identificacao,
    } = ficha(tx, n, f).await?;
    let (itens, assinaturas) = itens_e_assinaturas(n).await;
    let [novas, corrigidas, continuam] = pendencias;
    // as imagens do modelo (o logo do cliente e as da biblioteca, do relatório e do laudo)
    let imagens = match f.modelo {
        Some(m) => imagens::do_relatorio(tx, m, locadora).await?,
        None => vec![],
    };
    let dono = valores
        .iter()
        .find(|v| v.chave == "cliente")
        .map(|v| v.valor.clone());
    let dados = DadosRelatorio {
        titulo: f.ajustes.relatorio_titulo.clone(),
        rodape: f.ajustes.relatorio_rodape.clone(),
        logo: logo(f.ajustes).await,
        empresa: nome_da_empresa(f.empresa),
        ficha: linhas,
        itens,
        novas,
        corrigidas,
        continuam,
        observacoes: n.observacoes.clone(),
        valores,
        imagens,
        assinaturas,
        conclusao: None,
        // o nome do dono do equipamento (o cliente) nos títulos das pendências (F18-R03)
        dono,
    };
    Ok(Montado {
        dados,
        locadora,
        identificacao,
    })
}

/// O PDF da inspeção guardado no cofre: o arquivo, o nome, a locadora, a identificação e a obra.
struct PdfGuardado {
    g: arquivos::Guardado,
    nome: String,
    locadora: i64,
    identificacao: String,
    obra: String,
}

/// Monta o relatório com as `pendencias`, gera o PDF pelo modelo (sem modelo, o de sempre) e guarda no cofre.
async fn gerar_e_guardar(
    tx: &mut Tx<'_>,
    n: &NovaInspecao,
    f: &Fontes<'_>,
    pendencias: [Vec<PendenciaDoRelatorio>; 3],
) -> Resultado<PdfGuardado> {
    let Montado {
        dados,
        locadora,
        identificacao,
    } = montar(tx, n, f, pendencias).await?;
    // o relatório do modelo (sem modelo, o de sempre)
    let layout = f
        .modelo
        .map(|m| m.relatorio.clone())
        .unwrap_or_else(Layout::padrao);
    let dados_obra = dados.valores.clone();
    let pdf = tokio::task::spawn_blocking(move || relatorio::gerar_com(&dados, &layout))
        .await
        .map_err(|e| Erro::Regra(e.to_string()))??;
    let nome = format!("inspecao-{}.pdf", f.codigo);
    let n2 = nome.clone();
    let g = tokio::task::spawn_blocking(move || arquivos::guardar_bytes(&n2, &pdf))
        .await
        .map_err(|e| Erro::Regra(e.to_string()))??;
    Ok(PdfGuardado {
        g,
        nome,
        locadora,
        identificacao,
        obra: achar(&dados_obra, "obra").unwrap_or_default(),
    })
}

/// O PDF da inspeção corrigida (fase 15, F15-R05): gerado de novo com as `pendencias` gravadas e posto como a
/// revisão nova do mesmo documento da locadora (sem documento, cria um). Na transação da correção.
pub(crate) async fn regravar(
    tx: &mut Tx<'_>,
    n: &NovaInspecao,
    f: &Fontes<'_>,
    pendencias: [Vec<PendenciaDoRelatorio>; 3],
    documento_id: Option<i64>,
) -> Resultado<()> {
    let Some(doc) = documento_id else {
        let p = gerar_e_guardar(tx, n, f, pendencias).await?;
        return guardar_documento(tx, n, f, p).await;
    };
    let p = gerar_e_guardar(tx, n, f, pendencias).await?;
    let obs = Some("Correção da inspeção feita no Eng Campo".to_string());
    eng_erp_documentos::servico::revisar_na_transacao(tx, doc, &p.nome, &p.g, obs).await?;
    Inspecoes::ligar_pdf(tx, f.inspecao_id, doc, &p.g.sha256).await?;
    let registro = serde_json::json!({ "documento_id": doc, "pdf_sha256": p.g.sha256 });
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

/// Gera o PDF da inspeção, guarda no cofre e cria o documento da locadora, tudo na transação da inspeção.
pub(crate) async fn gravar(tx: &mut Tx<'_>, n: &NovaInspecao, f: &Fontes<'_>) -> Resultado<()> {
    let pendencias = pendencias(n, f).await;
    let p = gerar_e_guardar(tx, n, f, pendencias).await?;
    guardar_documento(tx, n, f, p).await
}

/// Cria o documento da locadora com o PDF e liga à inspeção.
async fn guardar_documento(
    tx: &mut Tx<'_>,
    n: &NovaInspecao,
    f: &Fontes<'_>,
    p: PdfGuardado,
) -> Resultado<()> {
    let PdfGuardado {
        g,
        nome,
        locadora,
        identificacao,
        obra,
    } = p;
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
