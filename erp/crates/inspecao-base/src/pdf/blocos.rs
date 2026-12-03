//! O desenho do relatório pelos blocos do modelo (fase 11, F11-R03 e F11-R04). Cada bloco desenha a partir do cursor
//! `y` do [`Pdf`] e desce o cursor; quem não cabe pede página nova. O relatório de sempre (fase 8) é só uma lista de
//! blocos ([`Layout::padrao`]): o mesmo desenho do cabeçalho, da ficha, dos itens com as fotos e das pendências.

use super::layout::{preencher, Alinhamento, Bloco, EstiloTexto, Layout};
use super::relatorio::{
    selo, AssinaturaDoRelatorio, DadosRelatorio, ItemDoRelatorio, PendenciaDoRelatorio,
};
use super::relatorio::{CINZA, VERDE, VERMELHO};
use super::{Cor, Familia, Fonte, Pdf, ALTURA, LARGURA, MARGEM};
use crate::inspecao::Resposta;
use eng_plataforma::erro::Resultado;
use eng_plataforma::tempo::data_br;

const FILETE: Cor = Cor::hex(0xd1d5db);
const FUNDO_ROTULO: Cor = Cor::hex(0xf3f4f6);
const BRANCO: Cor = Cor(1.0, 1.0, 1.0);
const ESPACO_FOTOS: f32 = 8.0;
const ALTURA_MAXIMA_FOTO: f32 = 210.0;
/// A largura entre as margens.
const UTIL: f32 = LARGURA - 2.0 * MARGEM;

/// A letra de uma parte (F11-R07): a família, o tamanho, a cor e o peso.
#[derive(Clone, Copy)]
struct Letra {
    familia: Familia,
    t: f32,
    cor: Cor,
    fonte: Fonte,
}

impl Letra {
    /// A letra da parte do tema.
    fn de(e: &EstiloTexto) -> Self {
        let fonte = if e.negrito {
            Fonte::Negrito
        } else {
            Fonte::Normal
        };
        Letra {
            familia: e.fonte,
            t: e.tamanho,
            cor: Cor::hex(e.cor_hex()),
            fonte,
        }
    }
}

/// O tema do relatório no desenho: a cor principal, o tamanho e a cor do texto comum (os atalhos `t` e `tx`, os
/// mais usados) e a letra de cada parte.
#[derive(Clone, Copy)]
struct Estilo {
    cor: Cor,
    t: f32,
    tx: Cor,
    texto: Letra,
    titulo: Letra,
    subtitulo: Letra,
}

/// Escreve com a letra `l` e volta à letra do texto comum.
fn escrever<T>(pdf: &mut Pdf, e: Estilo, l: Letra, desenho: impl FnOnce(&mut Pdf) -> T) -> T {
    pdf.familia = l.familia;
    let r = desenho(pdf);
    pdf.familia = e.texto.familia;
    r
}

/// Desenha o relatório com os blocos do `layout`.
pub fn desenhar(d: &DadosRelatorio, layout: &Layout) -> Resultado<Vec<u8>> {
    let mut pdf = Pdf::novo();
    let rodape = layout
        .rodape
        .as_deref()
        .map(|r| preencher(r, |k| valor(d, k)))
        .filter(|r| !r.trim().is_empty());
    pdf.rodape = rodape.or_else(|| d.rodape.clone());
    let texto = Letra::de(&layout.texto);
    let e = Estilo {
        cor: Cor::hex(layout.cor_hex()),
        t: texto.t,
        tx: texto.cor,
        texto,
        titulo: Letra::de(&layout.titulos),
        subtitulo: Letra::de(&layout.subtitulos),
    };
    // o texto comum é a letra de partida (o rodapé também sai nela)
    pdf.familia = texto.familia;
    for b in &layout.blocos {
        bloco(&mut pdf, d, b, e);
    }
    pdf.gravar()
}

/// O valor de uma variável `{chave}`.
fn valor(d: &DadosRelatorio, chave: &str) -> Option<String> {
    match chave {
        "titulo" => Some(d.titulo.clone()),
        "empresa" => Some(d.empresa.clone()),
        "observacoes" => d.observacoes.clone(),
        _ => d
            .valores
            .iter()
            .find(|v| v.chave == chave)
            .map(|v| v.valor.clone()),
    }
}

/// Os bytes de uma imagem pela origem.
fn imagem_de<'a>(d: &'a DadosRelatorio, origem: &str) -> Option<&'a [u8]> {
    if origem == "logo_empresa" {
        return d.logo.as_deref();
    }
    d.imagens
        .iter()
        .find(|(o, _)| o == origem)
        .map(|(_, b)| b.as_slice())
}

/// Um bloco.
fn bloco(pdf: &mut Pdf, d: &DadosRelatorio, b: &Bloco, e: Estilo) {
    match b {
        Bloco::Cabecalho {
            imagem,
            titulo,
            subtitulo,
        } => {
            let img = imagem.as_deref().and_then(|o| imagem_de(d, o));
            let sub = subtitulo.as_deref().map(|s| preencher(s, |k| valor(d, k)));
            cabecalho(
                pdf,
                img,
                &preencher(titulo, |k| valor(d, k)),
                sub.as_deref(),
                e,
            );
        }
        Bloco::Imagens {
            imagens,
            alinhamento,
        } => {
            let lista: Vec<(&[u8], f32)> = imagens
                .iter()
                .filter_map(|i| imagem_de(d, &i.origem).map(|b| (b, i.altura)))
                .collect();
            fileira_de_imagens(pdf, &lista, *alinhamento);
        }
        Bloco::Titulo {
            texto,
            tamanho,
            alinhamento,
        } => titulo(
            pdf,
            &preencher(texto, |k| valor(d, k)),
            *tamanho,
            *alinhamento,
            e,
        ),
        Bloco::Dados { .. } => bloco_de_dados(pdf, d, b, e),
        Bloco::Checklist { .. } => bloco_de_checklist(pdf, d, b, e),
        Bloco::Pendencias { titulo } => pendencias(pdf, d, titulo.as_deref(), e),
        Bloco::Fotos { titulo, por_linha } => {
            galeria(pdf, &d.itens, titulo.as_deref(), *por_linha as usize, e)
        }
        Bloco::Texto { titulo, texto } => texto_livre(
            pdf,
            titulo.as_deref(),
            &preencher(texto, |k| valor(d, k)),
            e,
        ),
        Bloco::Assinaturas { titulo, colunas } => {
            assinaturas(pdf, &d.assinaturas, titulo.as_deref(), *colunas as usize, e)
        }
        Bloco::Linha => filete(pdf, e),
        Bloco::Pagina => {
            // a página que acabou de começar não pula de novo
            if pdf.y < ALTURA - MARGEM - 1.0 {
                pdf.nova_pagina();
            }
        }
    }
}

/// O filete de margem a margem, na cor do modelo.
fn filete(pdf: &mut Pdf, e: Estilo) {
    pdf.garantir(14.0);
    pdf.y -= 6.0;
    pdf.linha((MARGEM, pdf.y), (LARGURA - MARGEM, pdf.y), e.cor, 0.8);
    pdf.y -= 8.0;
}

/// O bloco de dados: em uma coluna como a ficha de sempre, ou em grade.
fn bloco_de_dados(pdf: &mut Pdf, d: &DadosRelatorio, b: &Bloco, e: Estilo) {
    let Bloco::Dados {
        titulo,
        chaves,
        colunas,
    } = b
    else {
        return;
    };
    let linhas = dados_do_bloco(d, chaves);
    if let Some(t) = titulo {
        titulo_de_secao(pdf, t, e);
    }
    if *colunas <= 1 {
        ficha(pdf, &linhas, e);
    } else {
        grade(pdf, &linhas, *colunas as usize, e);
    }
}

/// O bloco do checklist: o título, a contagem e as perguntas.
fn bloco_de_checklist(pdf: &mut Pdf, d: &DadosRelatorio, b: &Bloco, e: Estilo) {
    let Bloco::Checklist {
        titulo,
        por_secao,
        referencia,
        observacao,
        fotos,
        resumo: com_resumo,
    } = b
    else {
        return;
    };
    if let Some(t) = titulo {
        titulo_de_secao(pdf, t, e);
    }
    if *com_resumo {
        resumo(pdf, &d.itens, e);
    }
    let opcoes = Opcoes {
        referencia: *referencia,
        observacao: *observacao,
        fotos: *fotos,
    };
    checklist(pdf, &d.itens, *por_secao, opcoes, e);
}

/// As linhas (rótulo, valor) do bloco de dados: as chaves escolhidas, ou toda a ficha.
fn dados_do_bloco(d: &DadosRelatorio, chaves: &[String]) -> Vec<(String, String)> {
    if chaves.is_empty() {
        return d.ficha.clone();
    }
    chaves
        .iter()
        .filter_map(|c| d.valores.iter().find(|v| &v.chave == c))
        .filter(|v| !v.valor.trim().is_empty())
        .map(|v| (v.rotulo.clone(), v.valor.clone()))
        .collect()
}

/// O cabeçalho: a imagem (até 110 × 48), o título e a linha de baixo ao lado, um filete embaixo.
fn cabecalho(pdf: &mut Pdf, img: Option<&[u8]>, titulo: &str, sub: Option<&str>, e: Estilo) {
    pdf.garantir(70.0 + e.titulo.t);
    let topo = pdf.y;
    let mut x = MARGEM;
    if let Some((n, l, a)) = img.and_then(|b| pdf.guardar_imagem(b)) {
        let escala = (110.0 / l as f32).min(48.0 / a as f32);
        let (lw, ah) = (l as f32 * escala, a as f32 * escala);
        pdf.imagem(n, MARGEM, topo - ah, lw, ah);
        x = MARGEM + lw + 14.0;
    }
    // a linha de base do título desce com o tamanho dele; a de baixo vem logo depois
    let base = topo - e.titulo.t - 2.0;
    let l = e.titulo;
    escrever(pdf, e, l, |pdf| {
        pdf.texto(x, base, titulo, l.fonte, l.t, l.cor)
    });
    let mut fim = base - 8.0;
    if let Some(s) = sub.filter(|s| !s.trim().is_empty()) {
        fim = base - e.t - 8.0;
        pdf.texto(x, fim, s, Fonte::Normal, e.t, CINZA);
    }
    pdf.y = (topo - 56.0).min(fim - 12.0);
    pdf.linha((MARGEM, pdf.y), (LARGURA - MARGEM, pdf.y), FILETE, 0.8);
    pdf.y -= 10.0;
}

/// Até três imagens numa fileira, cada uma na altura pedida (sem distorcer e sem passar da margem).
fn fileira_de_imagens(pdf: &mut Pdf, lista: &[(&[u8], f32)], alinhamento: Alinhamento) {
    let cabe = UTIL / lista.len().max(1) as f32 - 8.0;
    let guardadas: Vec<(usize, f32, f32)> = lista
        .iter()
        .filter_map(|(b, alt)| {
            let (n, l, a) = pdf.guardar_imagem(b)?;
            let largura = (l as f32 * alt / a as f32).min(cabe);
            Some((n, largura, largura * a as f32 / l as f32))
        })
        .collect();
    if guardadas.is_empty() {
        return;
    }
    let alta = guardadas.iter().map(|g| g.2).fold(0.0, f32::max);
    pdf.garantir(alta + 10.0);
    let soma_imagens: f32 = guardadas.iter().map(|g| g.1).sum();
    let vaos = (guardadas.len() - 1) as f32;
    // o vão entre as imagens: fixo, ou o que sobra repartido (espalhado)
    let vao = match alinhamento {
        Alinhamento::Espalhado if vaos > 0.0 => (UTIL - soma_imagens) / vaos,
        _ => 12.0,
    };
    let total = soma_imagens + vao * vaos;
    let mut x = match alinhamento {
        Alinhamento::Centro => MARGEM + (UTIL - total) / 2.0,
        Alinhamento::Direita => LARGURA - MARGEM - total,
        _ => MARGEM,
    };
    for (num, l, a) in guardadas {
        // centrada na altura da fileira
        pdf.imagem(num, x, pdf.y - alta + (alta - a) / 2.0, l, a);
        x += l + vao;
    }
    pdf.y -= alta + 10.0;
}

/// Um título, quebrando a linha, no alinhamento pedido.
fn titulo(pdf: &mut Pdf, texto: &str, tamanho: f32, alinhamento: Alinhamento, e: Estilo) {
    if texto.trim().is_empty() {
        return;
    }
    // a letra dos títulos do tema, no tamanho do bloco
    let l = e.titulo;
    pdf.familia = l.familia;
    let linhas = pdf.quebrar(texto, l.fonte, tamanho, UTIL);
    pdf.y -= 4.0;
    for linha in linhas {
        pdf.garantir(tamanho * 1.35);
        pdf.y -= tamanho * 1.3;
        let w = pdf.largura(&linha, l.fonte, tamanho);
        let x = match alinhamento {
            Alinhamento::Centro => MARGEM + (UTIL - w) / 2.0,
            Alinhamento::Direita => LARGURA - MARGEM - w,
            _ => MARGEM,
        };
        pdf.texto(x, pdf.y + tamanho * 0.25, &linha, l.fonte, tamanho, l.cor);
    }
    pdf.familia = e.texto.familia;
    pdf.y -= 6.0;
}

/// O título de um bloco, com o filete na cor do modelo.
fn titulo_de_secao(pdf: &mut Pdf, t: &str, e: Estilo) {
    let l = e.subtitulo;
    pdf.garantir(48.0 + l.t);
    pdf.y -= 10.0;
    // a barra na cor principal, da altura da letra do subtítulo
    pdf.retangulo(MARGEM, pdf.y - l.t - 4.0, 3.0, l.t + 2.0, e.cor);
    let y = pdf.y - l.t - 1.0;
    escrever(pdf, e, l, |pdf| {
        pdf.texto(MARGEM + 9.0, y, t, l.fonte, l.t, l.cor)
    });
    pdf.y -= l.t + 12.0;
}

/// A ficha em uma coluna: o rótulo cinza à esquerda, o valor à direita (quebrando a linha).
fn ficha(pdf: &mut Pdf, linhas: &[(String, String)], e: Estilo) {
    let col = 118.0;
    let largura_valor = UTIL - col - 8.0;
    for (rotulo, v) in linhas {
        let n = pdf.quebrar(v, Fonte::Normal, e.t, largura_valor).len();
        let altura = n as f32 * e.t * 1.3 + 6.0;
        pdf.garantir(altura);
        let base = pdf.y - altura;
        pdf.retangulo(MARGEM, base, col, altura, FUNDO_ROTULO);
        pdf.texto(
            MARGEM + 6.0,
            pdf.y - 13.0,
            rotulo,
            Fonte::Negrito,
            e.t - 1.5,
            CINZA,
        );
        let y = pdf.y;
        pdf.y -= 1.0;
        pdf.paragrafo(
            MARGEM + col + 8.0,
            largura_valor,
            v,
            Fonte::Normal,
            e.t,
            e.tx,
        );
        pdf.y = y - altura;
        pdf.linha((MARGEM, pdf.y), (LARGURA - MARGEM, pdf.y), FILETE, 0.4);
    }
    pdf.y -= 8.0;
}

/// A ficha em grade: cada dado numa célula, o rótulo pequeno em cima e o valor embaixo.
fn grade(pdf: &mut Pdf, linhas: &[(String, String)], colunas: usize, e: Estilo) {
    let w = (UTIL - 10.0 * (colunas - 1) as f32) / colunas as f32;
    for fila in linhas.chunks(colunas) {
        let alturas: Vec<usize> = fila
            .iter()
            .map(|(_, v)| pdf.quebrar(v, Fonte::Normal, e.t, w - 8.0).len())
            .collect();
        let altura = *alturas.iter().max().unwrap_or(&1) as f32 * e.t * 1.3 + e.t + 14.0;
        pdf.garantir(altura);
        let topo = pdf.y;
        for (k, (rotulo, v)) in fila.iter().enumerate() {
            let x = MARGEM + k as f32 * (w + 10.0);
            pdf.retangulo(x, topo - altura, w, altura, FUNDO_ROTULO);
            pdf.texto(
                x + 4.0,
                topo - 11.0,
                rotulo,
                Fonte::Negrito,
                e.t - 2.0,
                CINZA,
            );
            pdf.y = topo - 13.0;
            pdf.paragrafo(x + 4.0, w - 8.0, v, Fonte::Normal, e.t, e.tx);
        }
        pdf.y = topo - altura - 6.0;
    }
    pdf.y -= 4.0;
}

/// "N itens: N conformes · N não conformes · N não se aplicam".
fn resumo(pdf: &mut Pdf, itens: &[ItemDoRelatorio], e: Estilo) {
    let conta = |r: Resposta| itens.iter().filter(|i| i.resposta == Some(r)).count();
    let mut texto = format!(
        "{} itens: {} conformes · {} não conformes · {} não se aplicam",
        itens.len(),
        conta(Resposta::Conforme),
        conta(Resposta::NaoConforme),
        conta(Resposta::NaoSeAplica)
    );
    if conta(Resposta::Informado) > 0 {
        texto.push_str(&format!(" · {} informados", conta(Resposta::Informado)));
    }
    pdf.paragrafo(MARGEM, UTIL, &texto, Fonte::Negrito, e.t, e.tx);
    pdf.y -= 6.0;
}

/// O que cada pergunta mostra.
#[derive(Clone, Copy)]
struct Opcoes {
    referencia: bool,
    observacao: bool,
    fotos: bool,
}

/// As perguntas, numeradas na ordem; com `por_secao`, um subtítulo a cada seção nova.
fn checklist(pdf: &mut Pdf, itens: &[ItemDoRelatorio], por_secao: bool, o: Opcoes, e: Estilo) {
    let mut secao_atual: Option<&str> = None;
    for (k, i) in itens.iter().enumerate() {
        let s = i.secao.as_deref().filter(|s| !s.trim().is_empty());
        if por_secao && s.is_some() && s != secao_atual {
            pdf.garantir(50.0);
            pdf.y -= 6.0;
            // a seção na letra dos subtítulos, um pouco menor que o título do bloco
            let l = e.subtitulo;
            let t = (l.t - 1.5).max(e.t);
            escrever(pdf, e, l, |pdf| {
                pdf.paragrafo(MARGEM, UTIL, s.unwrap_or(""), l.fonte, t, l.cor)
            });
            pdf.y -= 2.0;
            secao_atual = s;
        }
        item(pdf, k + 1, i, o, e);
    }
}

/// Uma pergunta: o número e o texto, o selo à direita, o valor, a referência, a observação e as fotos.
fn item(pdf: &mut Pdf, numero: usize, i: &ItemDoRelatorio, o: Opcoes, e: Estilo) {
    let (rotulo, cor) = selo(i.resposta);
    let largura_selo = pdf.largura(rotulo, Fonte::Negrito, e.t - 1.5) + 12.0;
    let largura_texto = UTIL - largura_selo - 30.0;
    let guardadas = if o.fotos {
        preparar_fotos(pdf, &i.fotos, 2)
    } else {
        vec![]
    };
    pdf.garantir(36.0 + primeira_fileira(&guardadas, 2));
    let topo = pdf.y;
    pdf.retangulo(
        LARGURA - MARGEM - largura_selo,
        topo - 16.0,
        largura_selo,
        14.0,
        cor,
    );
    pdf.texto(
        LARGURA - MARGEM - largura_selo + 6.0,
        topo - 12.0,
        rotulo,
        Fonte::Negrito,
        e.t - 1.5,
        BRANCO,
    );
    pdf.texto(
        MARGEM,
        topo - 12.5,
        &format!("{numero}."),
        Fonte::Negrito,
        e.t,
        CINZA,
    );
    pdf.y -= 2.0;
    pdf.paragrafo(
        MARGEM + 22.0,
        largura_texto,
        &i.texto,
        Fonte::Negrito,
        e.t,
        e.tx,
    );
    detalhes(pdf, i, o, e);
    fotos(pdf, &guardadas, 2, MARGEM + 22.0);
    pdf.y -= 6.0;
    pdf.linha((MARGEM, pdf.y), (LARGURA - MARGEM, pdf.y), FILETE, 0.4);
    pdf.y -= 4.0;
}

/// Embaixo da pergunta: o valor, a referência e a observação (as que o bloco mostra).
fn detalhes(pdf: &mut Pdf, i: &ItemDoRelatorio, o: Opcoes, e: Estilo) {
    let x = MARGEM + 22.0;
    let w = UTIL - 22.0;
    let cheio = |t: &Option<String>| {
        t.as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(String::from)
    };
    if let Some(v) = cheio(&i.valor) {
        pdf.paragrafo(
            x,
            w,
            &format!("Resposta: {v}"),
            Fonte::Normal,
            e.t - 0.5,
            e.tx,
        );
    }
    if let Some(r) = cheio(&i.referencia).filter(|_| o.referencia) {
        pdf.paragrafo(
            x,
            w,
            &format!("Referência: {r}"),
            Fonte::Normal,
            e.t - 1.5,
            CINZA,
        );
    }
    if let Some(obs) = cheio(&i.observacao).filter(|_| o.observacao) {
        pdf.paragrafo(x, w, &obs, Fonte::Normal, e.t - 0.5, CINZA);
    }
}

/// Uma foto guardada no documento: o número, a largura e a altura na página.
type FotoNaPagina = (usize, f32, f32);

/// A largura de cada foto numa fileira de `por_linha` (a partir de `x0`).
fn coluna_de_foto(por_linha: usize, recuo: f32) -> f32 {
    (UTIL - recuo - ESPACO_FOTOS * (por_linha - 1) as f32) / por_linha as f32
}

/// Guarda as fotos no documento e calcula o tamanho de cada uma na coluna (sem distorcer).
fn preparar_fotos(pdf: &mut Pdf, fotos: &[Vec<u8>], por_linha: usize) -> Vec<FotoNaPagina> {
    let coluna = coluna_de_foto(por_linha, 22.0);
    fotos
        .iter()
        .filter_map(|b| pdf.guardar_imagem(b))
        .map(|(n, l, a)| {
            let escala = (coluna / l as f32).min(ALTURA_MAXIMA_FOTO / a as f32);
            (n, l as f32 * escala, a as f32 * escala)
        })
        .collect()
}

/// A altura da primeira fileira de fotos (o item não fica no pé da página longe das fotos dele).
fn primeira_fileira(fotos: &[FotoNaPagina], por_linha: usize) -> f32 {
    fotos
        .iter()
        .take(por_linha)
        .map(|f| f.2 + ESPACO_FOTOS)
        .fold(0.0, f32::max)
}

/// As fotos em fileiras de `por_linha`; página nova quando a fileira não cabe.
fn fotos(pdf: &mut Pdf, guardadas: &[FotoNaPagina], por_linha: usize, x0: f32) {
    let coluna = coluna_de_foto(por_linha, x0 - MARGEM);
    for fila in guardadas.chunks(por_linha) {
        let altura = fila.iter().map(|f| f.2).fold(0.0, f32::max);
        pdf.garantir(altura + ESPACO_FOTOS);
        pdf.y -= ESPACO_FOTOS;
        for (k, (n, l, a)) in fila.iter().enumerate() {
            let x = x0 + k as f32 * (coluna + ESPACO_FOTOS);
            pdf.imagem(*n, x, pdf.y - a, *l, *a);
        }
        pdf.y -= altura;
    }
}

/// As três listas de pendências (só as que têm alguma).
fn pendencias(pdf: &mut Pdf, d: &DadosRelatorio, titulo: Option<&str>, e: Estilo) {
    if let Some(t) = titulo {
        titulo_de_secao(pdf, t, e);
    }
    if d.novas.is_empty() && d.corrigidas.is_empty() && d.continuam.is_empty() {
        pdf.paragrafo(
            MARGEM,
            UTIL,
            "Nenhuma pendência.",
            Fonte::Normal,
            e.t,
            CINZA,
        );
        return;
    }
    for (t, lista, cor) in [
        ("Novas nesta inspeção", &d.novas, VERMELHO),
        ("Continuam pendentes", &d.continuam, Cor::hex(0xd97706)),
        ("Corrigidas nesta inspeção", &d.corrigidas, VERDE),
    ] {
        if lista.is_empty() {
            continue;
        }
        pdf.garantir(40.0);
        pdf.y -= 4.0;
        let l = e.subtitulo;
        let tam = (l.t - 1.5).max(e.t);
        escrever(pdf, e, l, |pdf| {
            pdf.paragrafo(MARGEM, UTIL, t, l.fonte, tam, cor)
        });
        for p in lista.iter() {
            pendencia(pdf, p, e);
        }
    }
}

/// Uma pendência: o texto, desde quando, a observação e as fotos.
fn pendencia(pdf: &mut Pdf, p: &PendenciaDoRelatorio, e: Estilo) {
    let largura_texto = UTIL - 22.0;
    let guardadas = preparar_fotos(pdf, &p.fotos, 2);
    pdf.garantir(30.0 + primeira_fileira(&guardadas, 2));
    pdf.paragrafo(
        MARGEM + 22.0,
        largura_texto,
        &format!("• {}", p.texto),
        Fonte::Negrito,
        e.t,
        e.tx,
    );
    if let Some(d) = p.aberta_em {
        pdf.paragrafo(
            MARGEM + 30.0,
            largura_texto,
            &format!("Aberta em {}", data_br(d)),
            Fonte::Normal,
            e.t - 1.0,
            CINZA,
        );
    }
    if let Some(o) = &p.observacao {
        pdf.paragrafo(
            MARGEM + 30.0,
            largura_texto - 8.0,
            o,
            Fonte::Normal,
            e.t - 0.5,
            CINZA,
        );
    }
    fotos(pdf, &guardadas, 2, MARGEM + 22.0);
    pdf.y -= 4.0;
}

/// Todas as fotos das perguntas juntas, com o número e o texto da pergunta embaixo.
fn galeria(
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
fn texto_livre(pdf: &mut Pdf, titulo: Option<&str>, texto: &str, e: Estilo) {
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
fn assinaturas(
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
