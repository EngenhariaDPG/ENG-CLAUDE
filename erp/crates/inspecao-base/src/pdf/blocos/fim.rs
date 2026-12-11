//! Os blocos do fim do relatório (fase 11 e fase 12): a conclusão do laudo, a galeria de fotos, o texto livre e as
//! assinaturas. Ficam aqui para o `blocos.rs` não passar do tamanho; usam o estilo e as ajudas de lá.

use super::*;
use crate::checklist::Responsavel;

/// A conclusão do laudo (F12-R02): a situação numa faixa da cor dela, o parecer e as recomendações numeradas. Sem
/// conclusão (o relatório da inspeção), o bloco some.
pub(super) fn conclusao(pdf: &mut Pdf, d: &DadosRelatorio, titulo: Option<&str>, e: Estilo) {
    let Some(c) = &d.conclusao else { return };
    if let Some(t) = titulo {
        titulo_de_secao(pdf, t, e);
    }
    let altura = e.subtitulo.t + 16.0;
    pdf.garantir(altura + 30.0);
    pdf.retangulo(
        MARGEM,
        pdf.y - altura,
        UTIL,
        altura,
        Cor::hex(c.situacao.cor()),
    );
    let l = e.subtitulo;
    let y = pdf.y - altura / 2.0 - l.t * 0.35;
    let rotulo = c.situacao.rotulo().to_uppercase();
    escrever(pdf, e, l, |pdf| {
        pdf.texto(MARGEM + 10.0, y, &rotulo, Fonte::Negrito, l.t, BRANCO)
    });
    pdf.y -= altura + 8.0;
    if !c.parecer.trim().is_empty() {
        pdf.paragrafo(MARGEM, UTIL, c.parecer.trim(), Fonte::Normal, e.t, e.tx);
        pdf.y -= 6.0;
    }
    if c.recomendacoes.is_empty() {
        return;
    }
    let t = (l.t - 1.5).max(e.t);
    escrever(pdf, e, l, |pdf| {
        pdf.paragrafo(MARGEM, UTIL, "Recomendações", l.fonte, t, l.cor)
    });
    for (k, r) in c.recomendacoes.iter().enumerate() {
        pdf.paragrafo(
            MARGEM + 12.0,
            UTIL - 12.0,
            &format!("{}. {}", k + 1, r.trim()),
            Fonte::Normal,
            e.t,
            e.tx,
        );
    }
    pdf.y -= 6.0;
}

/// O resumo das pendências em aberto (F14-R01): as novas e as que continuam, numeradas, só com o texto; a que continua
/// diz desde quando está aberta.
pub(super) fn resumo_pendencias(
    pdf: &mut Pdf,
    d: &DadosRelatorio,
    titulo: Option<&str>,
    e: Estilo,
) {
    if let Some(t) = titulo {
        titulo_de_secao(pdf, t, e);
    }
    // as abertas depois da inspeção (as novas e as que continuam), com quem resolve
    let abertas: Vec<(Responsavel, String)> = d
        .novas
        .iter()
        .map(|p| (p.responsavel, p.texto.trim().to_string()))
        .chain(d.continuam.iter().map(|p| {
            let t = match p.aberta_em {
                Some(desde) => format!("{} (aberta desde {})", p.texto.trim(), data_br(desde)),
                None => p.texto.trim().to_string(),
            };
            (p.responsavel, t)
        }))
        .collect();
    if abertas.is_empty() {
        pdf.paragrafo(
            MARGEM,
            UTIL,
            "Nenhuma pendência em aberto.",
            Fonte::Normal,
            e.t,
            CINZA,
        );
        pdf.y -= 6.0;
        return;
    }
    // F18-R03: uma lista para o dono do equipamento e outra para a obra (só as que têm alguma)
    for (quem, titulo) in [
        (
            Responsavel::Dono,
            format!("Pendências de {}", d.nome_do_responsavel(Responsavel::Dono)),
        ),
        (Responsavel::Obra, "Pendências da obra".to_string()),
    ] {
        let lista: Vec<&String> = abertas
            .iter()
            .filter(|(r, _)| *r == quem)
            .map(|(_, t)| t)
            .collect();
        if lista.is_empty() {
            continue;
        }
        pdf.garantir(e.t * 4.0 + 8.0);
        pdf.paragrafo(MARGEM, UTIL, &titulo, Fonte::Negrito, e.t, e.tx);
        for (k, t) in lista.iter().enumerate() {
            pdf.garantir(e.t * 2.0 + 4.0);
            pdf.paragrafo(
                MARGEM + 12.0,
                UTIL - 12.0,
                &format!("{}. {t}", k + 1),
                Fonte::Normal,
                e.t,
                e.tx,
            );
        }
        pdf.y -= 4.0;
    }
    pdf.y -= 2.0;
}

/// Todas as fotos das perguntas juntas, com o número e o texto da pergunta embaixo.
pub(super) fn galeria(
    pdf: &mut Pdf,
    itens: &[ItemDoRelatorio],
    titulo: Option<&str>,
    por_linha: usize,
    e: Estilo,
) {
    let todas: Vec<(usize, &str, &Vec<u8>)> = itens
        .iter()
        .enumerate()
        .flat_map(|(k, i)| i.fotos.iter().map(move |f| (k + 1, i.texto.as_str(), f)))
        .collect();
    if todas.is_empty() {
        return;
    }
    if let Some(t) = titulo {
        titulo_de_secao(pdf, t, e);
    }
    let coluna = coluna_de_foto(por_linha, 0.0);
    let guardadas: Vec<(FotoNaPagina, String)> = todas
        .iter()
        .filter_map(|(n, texto, b)| {
            let (num, l, a) = pdf.guardar_imagem(b)?;
            let escala = (coluna / l as f32).min(ALTURA_MAXIMA_FOTO / a as f32);
            Some((
                (num, l as f32 * escala, a as f32 * escala),
                format!("{n}. {texto}"),
            ))
        })
        .collect();
    for fila in guardadas.chunks(por_linha) {
        let altura = fila.iter().map(|(f, _)| f.2).fold(0.0, f32::max);
        pdf.garantir(altura + 30.0);
        pdf.y -= ESPACO_FOTOS;
        for (k, ((num, l, a), legenda)) in fila.iter().enumerate() {
            let x = MARGEM + k as f32 * (coluna + ESPACO_FOTOS);
            pdf.imagem(*num, x, pdf.y - a, *l, *a);
            let linha = pdf
                .quebrar(legenda, Fonte::Normal, e.t - 2.0, coluna)
                .into_iter()
                .next()
                .unwrap_or_default();
            pdf.texto(
                x,
                pdf.y - altura - 10.0,
                &linha,
                Fonte::Normal,
                e.t - 2.0,
                CINZA,
            );
        }
        pdf.y -= altura + 14.0;
    }
}

/// O texto livre (com as variáveis já trocadas); some quando fica vazio.
pub(super) fn texto_livre(pdf: &mut Pdf, titulo: Option<&str>, texto: &str, e: Estilo) {
    if texto.trim().is_empty() {
        return;
    }
    if let Some(t) = titulo {
        titulo_de_secao(pdf, t, e);
    }
    pdf.paragrafo(MARGEM, UTIL, texto.trim(), Fonte::Normal, e.t, e.tx);
    pdf.y -= 6.0;
}

/// As assinaturas em `colunas`: o desenho, a linha, o nome, o cargo e o papel. Sem assinatura, o bloco some.
pub(super) fn assinaturas(
    pdf: &mut Pdf,
    lista: &[AssinaturaDoRelatorio],
    titulo: Option<&str>,
    colunas: usize,
    e: Estilo,
) {
    if lista.is_empty() {
        return;
    }
    let altura = 64.0 + 3.0 * e.t * 1.3 + 10.0;
    if let Some(t) = titulo {
        // o título não fica sozinho no pé da página: ele e a primeira fileira de assinaturas cabem juntos
        pdf.garantir(altura + e.subtitulo.t + 34.0);
        titulo_de_secao(pdf, t, e);
    }
    let w = (UTIL - 24.0 * (colunas - 1) as f32) / colunas as f32;
    for fila in lista.chunks(colunas) {
        pdf.garantir(altura);
        let topo = pdf.y;
        for (k, a) in fila.iter().enumerate() {
            let x = MARGEM + k as f32 * (w + 24.0);
            if let Some((n, l, al)) = pdf.guardar_imagem(&a.imagem) {
                let escala = (w / l as f32).min(56.0 / al as f32);
                let (lw, ah) = (l as f32 * escala, al as f32 * escala);
                pdf.imagem(
                    n,
                    x + (w - lw) / 2.0,
                    topo - 60.0 + (56.0 - ah) / 2.0,
                    lw,
                    ah,
                );
            }
            pdf.linha((x, topo - 62.0), (x + w, topo - 62.0), e.tx, 0.6);
            pdf.y = topo - 62.0;
            pdf.paragrafo(x, w, &a.nome, Fonte::Negrito, e.t, e.tx);
            let baixo: Vec<&str> = [a.cargo.as_deref(), Some(a.papel.as_str())]
                .into_iter()
                .flatten()
                .collect();
            pdf.paragrafo(x, w, &baixo.join(" · "), Fonte::Normal, e.t - 1.5, CINZA);
        }
        pdf.y = topo - altura;
    }
}
