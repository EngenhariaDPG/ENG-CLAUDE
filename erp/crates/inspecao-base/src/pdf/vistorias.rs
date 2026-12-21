//! O resumo do relatório de vistorias do período (fase 31, F31-R02): a empresa, o RT, o período, os filtros, os
//! totais e uma tabela por grupo (cliente, obra, equipamento ou mês, como a aba Vistorias mostra).
//!
//! Sem banco: o ERP junta os dados ([`ResumoDoPeriodo`]) e este arquivo só desenha. O relatório completo de cada
//! vistoria, quando pedido, vem depois deste resumo ([`super::juntar`]).

use super::relatorio::{CINZA, VERDE, VERMELHO};
use super::{Cor, Fonte, Pdf, LARGURA, MARGEM};
use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use eng_plataforma::tempo::data_br;
use std::collections::HashSet;

/// O texto comum.
const TEXTO: Cor = Cor::hex(0x111827);
/// O fundo do cabeçalho da tabela e do título do grupo.
const CINZA_CLARO: Cor = Cor::hex(0xf3f4f6);
/// As linhas finas entre as vistorias.
const FILETE: Cor = Cor::hex(0xd1d5db);
/// A largura entre as margens.
const UTIL: f32 = LARGURA - 2.0 * MARGEM;
/// O tamanho da letra da tabela.
const T: f32 = 8.0;
/// A entrelinha da tabela.
const ENTRELINHA: f32 = 10.0;

/// Uma vistoria no resumo.
#[derive(Debug, Clone, Default)]
pub struct LinhaDoResumo {
    /// O dia.
    pub data: NaiveDate,
    /// O código (INS-2026-0001).
    pub codigo: String,
    /// O equipamento (para contar os diferentes).
    pub equipamento_id: i64,
    /// Como o RT chama o equipamento, com o tipo.
    pub equipamento: String,
    /// A obra.
    pub obra: String,
    /// O cliente (a locadora, dona do equipamento).
    pub cliente: String,
    /// Itens conformes.
    pub conformes: i64,
    /// Itens não conformes.
    pub nao_conformes: i64,
    /// Itens que não se aplicam.
    pub nao_se_aplica: i64,
    /// Pendências que abriram nesta vistoria.
    pub pendencias_abertas: i64,
    /// Pendências corrigidas nesta vistoria.
    pub pendencias_corrigidas: i64,
}

/// Um grupo do resumo (o título já diz o quê: "Cliente: JF Locações").
#[derive(Debug, Clone, Default)]
pub struct GrupoDoResumo {
    /// O título.
    pub titulo: String,
    /// As vistorias do grupo, na ordem do relatório.
    pub linhas: Vec<LinhaDoResumo>,
}

/// A coluna que sai da tabela porque o grupo já diz o valor dela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColunaDoGrupo {
    /// Agrupado por mês: todas as colunas ficam.
    #[default]
    Nenhuma,
    /// Agrupado por equipamento.
    Equipamento,
    /// Agrupado por obra.
    Obra,
    /// Agrupado por cliente.
    Cliente,
}

/// Tudo o que o resumo mostra.
#[derive(Debug, Clone, Default)]
pub struct ResumoDoPeriodo {
    /// A empresa (razão social).
    pub empresa: String,
    /// O CNPJ da empresa.
    pub cnpj: Option<String>,
    /// O RT e o CREA ("Fulano · CREA-MG 123").
    pub rt: Option<String>,
    /// O começo do período.
    pub de: NaiveDate,
    /// O fim do período.
    pub ate: NaiveDate,
    /// Os filtros em texto ("Cliente: JF Locações"); vazio = sem filtro.
    pub filtros: Vec<String>,
    /// O agrupamento em texto ("cliente").
    pub agrupado_por: String,
    /// A coluna que o grupo dispensa.
    pub sem_coluna: ColunaDoGrupo,
    /// Os grupos.
    pub grupos: Vec<GrupoDoResumo>,
    /// O dia em que o relatório foi gerado.
    pub gerado_em: NaiveDate,
    /// A cor do título (#rrggbb do modelo padrão).
    pub cor: u32,
}

/// Os totais do período.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TotaisDoResumo {
    /// Vistorias.
    pub vistorias: i64,
    /// Equipamentos diferentes.
    pub equipamentos: i64,
    /// Itens não conformes.
    pub nao_conformes: i64,
    /// Pendências que abriram.
    pub pendencias_abertas: i64,
    /// Pendências corrigidas.
    pub pendencias_corrigidas: i64,
}

impl ResumoDoPeriodo {
    /// Os totais somados de todos os grupos.
    pub fn totais(&self) -> TotaisDoResumo {
        let linhas = self.grupos.iter().flat_map(|g| g.linhas.iter());
        let mut t = TotaisDoResumo::default();
        let mut equipamentos = HashSet::new();
        for l in linhas {
            t.vistorias += 1;
            equipamentos.insert(l.equipamento_id);
            t.nao_conformes += l.nao_conformes;
            t.pendencias_abertas += l.pendencias_abertas;
            t.pendencias_corrigidas += l.pendencias_corrigidas;
        }
        t.equipamentos = equipamentos.len() as i64;
        t
    }
}

/// Uma coluna da tabela: o título, a largura e o valor de cada vistoria.
struct Coluna {
    titulo: &'static str,
    largura: f32,
    valor: fn(&LinhaDoResumo) -> String,
}

/// As colunas, sem a que o grupo dispensa. As de texto (equipamento, obra, cliente) dividem a sobra da largura.
fn colunas(sem: ColunaDoGrupo) -> Vec<Coluna> {
    let mut textos: Vec<Coluna> = Vec::new();
    if sem != ColunaDoGrupo::Equipamento {
        textos.push(Coluna {
            titulo: "Equipamento",
            largura: 0.0,
            valor: |l| l.equipamento.clone(),
        });
    }
    if sem != ColunaDoGrupo::Obra {
        textos.push(Coluna {
            titulo: "Obra",
            largura: 0.0,
            valor: |l| l.obra.clone(),
        });
    }
    if sem != ColunaDoGrupo::Cliente {
        textos.push(Coluna {
            titulo: "Cliente",
            largura: 0.0,
            valor: |l| l.cliente.clone(),
        });
    }
    // as colunas de largura fixa: a data, o código, os itens e as pendências
    let fixas = 50.0 + 66.0 + 70.0 + 66.0;
    let sobra = (UTIL - fixas) / textos.len() as f32;
    for c in &mut textos {
        c.largura = sobra;
    }
    let mut v = vec![
        Coluna {
            titulo: "Data",
            largura: 50.0,
            valor: |l| data_br(l.data),
        },
        Coluna {
            titulo: "Código",
            largura: 66.0,
            valor: |l| l.codigo.clone(),
        },
    ];
    v.extend(textos);
    v.push(Coluna {
        titulo: "Itens C / NC / NA",
        largura: 70.0,
        valor: |l| {
            format!(
                "{} / {} / {}",
                l.conformes, l.nao_conformes, l.nao_se_aplica
            )
        },
    });
    v.push(Coluna {
        titulo: "Pend. A / C",
        largura: 66.0,
        valor: |l| format!("{} / {}", l.pendencias_abertas, l.pendencias_corrigidas),
    });
    v
}

/// Gera o PDF do resumo.
pub fn gerar(r: &ResumoDoPeriodo) -> Resultado<Vec<u8>> {
    let mut pdf = Pdf::novo();
    // sem a razão social no cadastro, o rodapé fica só com o título e a data
    let empresa = Some(r.empresa.trim()).filter(|e| !e.is_empty());
    pdf.rodape = Some(match empresa {
        Some(e) => format!(
            "Relatório de vistorias · {e} · gerado em {}",
            data_br(r.gerado_em)
        ),
        None => format!(
            "Relatório de vistorias · gerado em {}",
            data_br(r.gerado_em)
        ),
    });
    cabecalho(&mut pdf, r);
    quadro_dos_totais(&mut pdf, r.totais(), Cor::hex(r.cor));
    let cols = colunas(r.sem_coluna);
    for g in &r.grupos {
        grupo(&mut pdf, g, &cols);
    }
    pdf.gravar()
}

/// O título, a empresa, o RT, o período, os filtros e o agrupamento.
fn cabecalho(pdf: &mut Pdf, r: &ResumoDoPeriodo) {
    pdf.y -= 18.0;
    pdf.texto(
        MARGEM,
        pdf.y,
        "Relatório de vistorias",
        Fonte::Negrito,
        18.0,
        Cor::hex(r.cor),
    );
    pdf.y -= 6.0;
    let empresa = match &r.cnpj {
        Some(c) => format!("{} · CNPJ {c}", r.empresa),
        None => r.empresa.clone(),
    };
    if !empresa.trim().is_empty() {
        pdf.paragrafo(MARGEM, UTIL, &empresa, Fonte::Negrito, 10.0, TEXTO);
    }
    if let Some(rt) = &r.rt {
        pdf.paragrafo(
            MARGEM,
            UTIL,
            &format!("Responsável técnico: {rt}"),
            Fonte::Normal,
            9.0,
            TEXTO,
        );
    }
    pdf.y -= 4.0;
    let periodo = format!("Período: {} a {}", data_br(r.de), data_br(r.ate));
    pdf.paragrafo(MARGEM, UTIL, &periodo, Fonte::Negrito, 10.0, TEXTO);
    let filtros = if r.filtros.is_empty() {
        "Filtros: nenhum (todos os clientes, obras e equipamentos)".to_string()
    } else {
        format!("Filtros: {}", r.filtros.join(" · "))
    };
    pdf.paragrafo(MARGEM, UTIL, &filtros, Fonte::Normal, 9.0, CINZA);
    pdf.paragrafo(
        MARGEM,
        UTIL,
        &format!("Agrupado por {}", r.agrupado_por),
        Fonte::Normal,
        9.0,
        CINZA,
    );
    pdf.y -= 10.0;
}

/// Os cinco totais lado a lado: o número grande e o rótulo embaixo.
fn quadro_dos_totais(pdf: &mut Pdf, t: TotaisDoResumo, cor: Cor) {
    let itens = [
        ("vistorias", t.vistorias, cor),
        ("equipamentos", t.equipamentos, cor),
        (
            "itens não conformes",
            t.nao_conformes,
            if t.nao_conformes > 0 { VERMELHO } else { VERDE },
        ),
        (
            "pendências abertas",
            t.pendencias_abertas,
            if t.pendencias_abertas > 0 {
                VERMELHO
            } else {
                VERDE
            },
        ),
        ("pendências corrigidas", t.pendencias_corrigidas, VERDE),
    ];
    let altura = 46.0;
    pdf.garantir(altura + 12.0);
    let largura = UTIL / itens.len() as f32;
    let base = pdf.y - altura;
    pdf.retangulo(MARGEM, base, UTIL, altura, CINZA_CLARO);
    for (k, (rotulo, n, c)) in itens.iter().enumerate() {
        let x = MARGEM + k as f32 * largura + 8.0;
        pdf.texto(x, base + 22.0, &n.to_string(), Fonte::Negrito, 18.0, *c);
        pdf.texto(x, base + 9.0, rotulo, Fonte::Normal, 7.5, CINZA);
    }
    pdf.y = base - 2.0;
    // a legenda das siglas das duas últimas colunas
    let legenda = "Itens C / NC / NA: conformes, não conformes e não se aplica. Pend. A / C: pendências que abriram e \
                   que foram corrigidas na vistoria.";
    pdf.paragrafo(MARGEM, UTIL, legenda, Fonte::Normal, 7.5, CINZA);
    pdf.y -= 6.0;
}

/// O título do grupo, o cabeçalho da tabela e uma linha por vistoria (o cabeçalho volta a cada página nova).
fn grupo(pdf: &mut Pdf, g: &GrupoDoResumo, cols: &[Coluna]) {
    // o título não fica sozinho no pé da página: cabe com o cabeçalho e uma linha
    pdf.garantir(18.0 + 16.0 + 2.0 * ENTRELINHA + 8.0);
    let n = g.linhas.len();
    let titulo = format!(
        "{} — {n} vistoria{}",
        g.titulo,
        if n == 1 { "" } else { "s" }
    );
    pdf.y -= 16.0;
    pdf.retangulo(MARGEM, pdf.y - 4.0, UTIL, 18.0, CINZA_CLARO);
    pdf.texto(
        MARGEM + 6.0,
        pdf.y + 1.0,
        &titulo,
        Fonte::Negrito,
        10.0,
        TEXTO,
    );
    pdf.y -= 8.0;
    cabecalho_da_tabela(pdf, cols);
    for l in &g.linhas {
        linha(pdf, l, cols);
    }
    pdf.y -= 8.0;
}

/// Os títulos das colunas, em negrito e cinza, com um filete embaixo.
fn cabecalho_da_tabela(pdf: &mut Pdf, cols: &[Coluna]) {
    pdf.y -= ENTRELINHA + 2.0;
    let mut x = MARGEM;
    for c in cols {
        pdf.texto(x + 2.0, pdf.y + 2.0, c.titulo, Fonte::Negrito, 7.5, CINZA);
        x += c.largura;
    }
    pdf.y -= 3.0;
    pdf.linha((MARGEM, pdf.y), (MARGEM + UTIL, pdf.y), FILETE, 0.8);
}

/// Uma vistoria: cada célula quebra na largura da coluna; a linha tem a altura da célula mais alta. Itens não
/// conformes e pendências abertas saem em vermelho.
fn linha(pdf: &mut Pdf, l: &LinhaDoResumo, cols: &[Coluna]) {
    let celulas: Vec<Vec<String>> = cols
        .iter()
        .map(|c| pdf.quebrar(&(c.valor)(l), Fonte::Normal, T, c.largura - 4.0))
        .collect();
    let linhas = celulas.iter().map(Vec::len).max().unwrap_or(1).max(1);
    let altura = linhas as f32 * ENTRELINHA + 5.0;
    if pdf.y - altura < super::FUNDO {
        pdf.nova_pagina();
        cabecalho_da_tabela(pdf, cols);
    }
    let topo = pdf.y;
    let mut x = MARGEM;
    for (k, (c, texto)) in cols.iter().zip(&celulas).enumerate() {
        // as duas últimas colunas são os itens e as pendências
        let alerta = (k + 2 == cols.len() && l.nao_conformes > 0)
            || (k + 1 == cols.len() && l.pendencias_abertas > 0);
        let cor = if alerta { VERMELHO } else { TEXTO };
        for (i, t) in texto.iter().enumerate() {
            let y = topo - ENTRELINHA * (i as f32 + 1.0);
            pdf.texto(x + 2.0, y, t, Fonte::Normal, T, cor);
        }
        x += c.largura;
    }
    pdf.y = topo - altura;
    pdf.linha(
        (MARGEM, pdf.y + 2.0),
        (MARGEM + UTIL, pdf.y + 2.0),
        FILETE,
        0.4,
    );
}
