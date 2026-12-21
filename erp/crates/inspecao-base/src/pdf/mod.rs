//! Um gerador de PDF pequeno, em Rust puro e sem internet (fase 8, F8-R06 e F8-R08): o mesmo código roda
//! no ERP e no celular (Eng Campo). Usa o `lopdf` só para montar e gravar o arquivo.
//!
//! - Letras: Helvetica e Helvetica-Bold, as fontes que todo leitor de PDF já tem (o arquivo não embute
//!   fonte), na codificação WinAnsi (cp1252): os acentos do português saem certos. As larguras para
//!   quebrar a linha estão em [`metricas`] (gerado por `tools/gerar_metricas_pdf.py`).
//! - Fotos: o JPEG entra como está (o leitor de PDF decodifica: `/DCTDecode`); o PNG é aberto e regravado
//!   comprimido. A tela já manda a foto de pé (o canvas aplica a rotação do celular).
//! - Página A4 em pontos (1/72 de polegada), com a origem embaixo à esquerda, como o PDF usa. Quem desenha
//!   (o [`relatorio`]) trabalha com um cursor `y` que desce e pede página nova com [`Pdf::garantir`].

pub mod blocos;
pub mod exemplo;
pub mod imagem;
pub mod juntar;
pub mod layout;
pub mod metricas;
pub mod relatorio;
pub mod vistorias;

use eng_plataforma::erro::{Erro, Resultado};
use imagem::Imagem;
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Dictionary, Document, Object, Stream, StringFormat};

/// Largura da página A4 em pontos.
pub const LARGURA: f32 = 595.28;
/// Altura da página A4 em pontos.
pub const ALTURA: f32 = 841.89;
/// A margem dos quatro lados.
pub const MARGEM: f32 = 42.0;
/// Onde o conteúdo para embaixo (acima do rodapé).
pub const FUNDO: f32 = MARGEM + 34.0;

/// Normal ou negrito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fonte {
    /// Helvetica.
    Normal,
    /// Helvetica-Bold.
    Negrito,
}

/// A família da letra (F11-R03): as três que todo leitor de PDF tem, sem embutir.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize, ts_rs::TS,
)]
#[serde(rename_all = "snake_case")]
#[ts(rename = "FontePdf")]
pub enum Familia {
    /// Helvetica (sem serifa, a de sempre).
    #[default]
    Helvetica,
    /// Times (com serifa).
    Times,
    /// Courier (de máquina de escrever).
    Courier,
}

/// Uma cor RGB de 0 a 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cor(pub f32, pub f32, pub f32);

impl Cor {
    /// A cor de `#rrggbb`.
    pub const fn hex(c: u32) -> Cor {
        Cor(
            ((c >> 16) & 0xff) as f32 / 255.0,
            ((c >> 8) & 0xff) as f32 / 255.0,
            (c & 0xff) as f32 / 255.0,
        )
    }
}

/// O texto em WinAnsi (cp1252); a letra que não existe lá vira "?". Os símbolos das medições que o cp1252 não tem
/// viram texto: Ω → "ohm", ≤ → "<=", ≥ → ">=", ± → "+/-" já existe.
pub fn winansi(texto: &str) -> Vec<u8> {
    let texto = texto
        .replace('Ω', "ohm")
        .replace('≤', "<=")
        .replace('≥', ">=");
    // as letras de 0x80 a 0x9F do cp1252 (a posição 0 é 0x80; 0 = não usada)
    const ESPECIAIS: [u32; 32] = [
        0x20AC, 0, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039,
        0x0152, 0, 0x017D, 0, 0, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC,
        0x2122, 0x0161, 0x203A, 0x0153, 0, 0x017E, 0x0178,
    ];
    texto
        .chars()
        .map(|c| {
            let u = c as u32;
            match u {
                0x20..=0x7E | 0xA0..=0xFF => u as u8,
                _ => ESPECIAIS
                    .iter()
                    .position(|&e| e != 0 && e == u)
                    .map(|p| 0x80 + p as u8)
                    .unwrap_or(b'?'),
            }
        })
        .collect()
}

/// A largura do texto em pontos (Helvetica).
pub fn largura(texto: &str, fonte: Fonte, tamanho: f32) -> f32 {
    largura_em(Familia::Helvetica, texto, fonte, tamanho)
}

/// A largura do texto em pontos, na família pedida.
pub fn largura_em(familia: Familia, texto: &str, fonte: Fonte, tamanho: f32) -> f32 {
    let tabela = match (familia, fonte) {
        (Familia::Helvetica, Fonte::Normal) => &metricas::HELVETICA,
        (Familia::Helvetica, Fonte::Negrito) => &metricas::HELVETICA_NEGRITO,
        (Familia::Times, Fonte::Normal) => &metricas::TIMES,
        (Familia::Times, Fonte::Negrito) => &metricas::TIMES_NEGRITO,
        (Familia::Courier, Fonte::Normal) => &metricas::COURIER,
        (Familia::Courier, Fonte::Negrito) => &metricas::COURIER_NEGRITO,
    };
    let milesimos: u32 = winansi(texto)
        .iter()
        .map(|b| u32::from(tabela[usize::from(b.saturating_sub(32))]))
        .sum();
    milesimos as f32 * tamanho / 1000.0
}

/// Quebra o texto em linhas que cabem na `largura_max` (respeita as quebras de linha do texto; a palavra
/// maior que a linha é cortada em pedaços).
pub fn quebrar(texto: &str, fonte: Fonte, tamanho: f32, largura_max: f32) -> Vec<String> {
    quebrar_em(Familia::Helvetica, texto, fonte, tamanho, largura_max)
}

/// Como [`quebrar`], na família pedida.
pub fn quebrar_em(
    familia: Familia,
    texto: &str,
    fonte: Fonte,
    tamanho: f32,
    largura_max: f32,
) -> Vec<String> {
    let cabe = |s: &str| largura_em(familia, s, fonte, tamanho) <= largura_max;
    let mut linhas = Vec::new();
    for paragrafo in texto.lines() {
        let mut atual = String::new();
        for palavra in paragrafo.split_whitespace() {
            let junto = if atual.is_empty() {
                palavra.to_string()
            } else {
                format!("{atual} {palavra}")
            };
            if cabe(&junto) {
                atual = junto;
                continue;
            }
            if !atual.is_empty() {
                linhas.push(std::mem::take(&mut atual));
            }
            // a palavra sozinha não cabe: corta letra a letra
            for c in palavra.chars() {
                atual.push(c);
                if !cabe(&atual) {
                    let ultima = atual.pop().unwrap_or(' ');
                    linhas.push(std::mem::take(&mut atual));
                    atual.push(ultima);
                }
            }
        }
        linhas.push(atual);
    }
    if linhas.is_empty() {
        linhas.push(String::new());
    }
    linhas
}

/// O documento sendo montado: as páginas (a lista de operações de cada uma), as fotos e o cursor.
pub struct Pdf {
    paginas: Vec<Vec<Operation>>,
    imagens: Vec<Imagem>,
    /// O cursor: a altura (de baixo para cima) onde o próximo bloco começa.
    pub y: f32,
    /// O texto do rodapé de todas as páginas.
    pub rodape: Option<String>,
    /// A família da letra de todo o documento (F11-R03).
    pub familia: Familia,
}

impl Default for Pdf {
    fn default() -> Self {
        Self::novo()
    }
}

impl Pdf {
    /// Um documento com a primeira página vazia e o cursor no alto.
    pub fn novo() -> Pdf {
        Pdf {
            paginas: vec![Vec::new()],
            imagens: Vec::new(),
            y: ALTURA - MARGEM,
            rodape: None,
            familia: Familia::Helvetica,
        }
    }

    /// Quantas páginas já tem.
    pub fn paginas(&self) -> usize {
        self.paginas.len()
    }

    /// Começa uma página nova e põe o cursor no alto.
    pub fn nova_pagina(&mut self) {
        self.paginas.push(Vec::new());
        self.y = ALTURA - MARGEM;
    }

    /// Garante `altura` livre abaixo do cursor; senão, página nova.
    pub fn garantir(&mut self, altura: f32) {
        if self.y - altura < FUNDO {
            self.nova_pagina();
        }
    }

    fn ops(&mut self) -> &mut Vec<Operation> {
        self.paginas.last_mut().expect("sempre há uma página")
    }

    /// Escreve uma linha de texto com a base em (`x`, `y`).
    pub fn texto(&mut self, x: f32, y: f32, texto: &str, fonte: Fonte, tamanho: f32, cor: Cor) {
        // F1/F2 Helvetica, F3/F4 Times, F5/F6 Courier (normal/negrito)
        let base = match self.familia {
            Familia::Helvetica => 1,
            Familia::Times => 3,
            Familia::Courier => 5,
        };
        let nome = format!("F{}", base + usize::from(fonte == Fonte::Negrito));
        let ops = vec![
            Operation::new("rg", vec![cor.0.into(), cor.1.into(), cor.2.into()]),
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec![Object::Name(nome.into_bytes()), tamanho.into()]),
            Operation::new("Td", vec![x.into(), y.into()]),
            Operation::new(
                "Tj",
                vec![Object::String(winansi(texto), StringFormat::Literal)],
            ),
            Operation::new("ET", vec![]),
        ];
        self.ops().extend(ops);
    }

    /// Escreve um parágrafo a partir do cursor, quebrando as linhas, e desce o cursor (com página nova
    /// quando não cabe). Devolve quantas linhas escreveu.
    pub fn paragrafo(
        &mut self,
        x: f32,
        largura_max: f32,
        texto: &str,
        fonte: Fonte,
        tamanho: f32,
        cor: Cor,
    ) -> usize {
        let entrelinha = tamanho * 1.3;
        let linhas = quebrar_em(self.familia, texto, fonte, tamanho, largura_max);
        for l in &linhas {
            self.garantir(entrelinha);
            self.y -= entrelinha;
            self.texto(x, self.y + tamanho * 0.25, l, fonte, tamanho, cor);
        }
        linhas.len()
    }

    /// Um retângulo cheio com o canto de baixo em (`x`, `y`).
    pub fn retangulo(&mut self, x: f32, y: f32, l: f32, a: f32, cor: Cor) {
        let ops = vec![
            Operation::new("rg", vec![cor.0.into(), cor.1.into(), cor.2.into()]),
            Operation::new("re", vec![x.into(), y.into(), l.into(), a.into()]),
            Operation::new("f", vec![]),
        ];
        self.ops().extend(ops);
    }

    /// A largura do texto na família do documento.
    pub fn largura(&self, texto: &str, fonte: Fonte, tamanho: f32) -> f32 {
        largura_em(self.familia, texto, fonte, tamanho)
    }

    /// As linhas do texto na família do documento.
    pub fn quebrar(
        &self,
        texto: &str,
        fonte: Fonte,
        tamanho: f32,
        largura_max: f32,
    ) -> Vec<String> {
        quebrar_em(self.familia, texto, fonte, tamanho, largura_max)
    }

    /// Uma linha reta.
    pub fn linha(&mut self, de: (f32, f32), ate: (f32, f32), cor: Cor, espessura: f32) {
        let ops = vec![
            Operation::new("RG", vec![cor.0.into(), cor.1.into(), cor.2.into()]),
            Operation::new("w", vec![espessura.into()]),
            Operation::new("m", vec![de.0.into(), de.1.into()]),
            Operation::new("l", vec![ate.0.into(), ate.1.into()]),
            Operation::new("S", vec![]),
        ];
        self.ops().extend(ops);
    }

    /// Guarda a foto (JPEG ou PNG) para usar com [`Pdf::imagem`]; devolve o número dela, a largura e a
    /// altura em pixels. `None` = formato que o relatório não lê (a foto fica de fora).
    pub fn guardar_imagem(&mut self, bytes: &[u8]) -> Option<(usize, u32, u32)> {
        let i = Imagem::ler(bytes)?;
        let (l, a) = (i.largura, i.altura);
        self.imagens.push(i);
        Some((self.imagens.len() - 1, l, a))
    }

    /// Desenha a foto `numero` no retângulo com o canto de baixo em (`x`, `y`).
    pub fn imagem(&mut self, numero: usize, x: f32, y: f32, l: f32, a: f32) {
        let ops = vec![
            Operation::new("q", vec![]),
            Operation::new(
                "cm",
                vec![l.into(), 0.into(), 0.into(), a.into(), x.into(), y.into()],
            ),
            Operation::new("Do", vec![Object::Name(format!("Im{numero}").into_bytes())]),
            Operation::new("Q", vec![]),
        ];
        self.ops().extend(ops);
    }

    /// O rodapé de uma página: o texto dos ajustes à esquerda e "Página N de M" à direita.
    fn rodape_da_pagina(&mut self, n: usize, total: usize) {
        let cinza = Cor::hex(0x6b7280);
        self.linha(
            (MARGEM, MARGEM + 22.0),
            (LARGURA - MARGEM, MARGEM + 22.0),
            Cor::hex(0xd1d5db),
            0.5,
        );
        let pagina = format!("Página {n} de {total}");
        let lp = self.largura(&pagina, Fonte::Normal, 8.0);
        self.texto(
            LARGURA - MARGEM - lp,
            MARGEM + 10.0,
            &pagina,
            Fonte::Normal,
            8.0,
            cinza,
        );
        if let Some(r) = self.rodape.clone() {
            let linhas = self.quebrar(&r, Fonte::Normal, 7.5, LARGURA - 2.0 * MARGEM - lp - 16.0);
            for (k, l) in linhas.iter().take(2).enumerate() {
                self.texto(
                    MARGEM,
                    MARGEM + 10.0 - k as f32 * 9.0,
                    l,
                    Fonte::Normal,
                    7.5,
                    cinza,
                );
            }
        }
    }

    /// Fecha o documento (o rodapé em cada página) e devolve os bytes do PDF.
    pub fn gravar(mut self) -> Resultado<Vec<u8>> {
        let total = self.paginas.len();
        let corpo = std::mem::take(&mut self.paginas);
        let mut paginas = Vec::with_capacity(total);
        for (k, ops) in corpo.into_iter().enumerate() {
            self.paginas = vec![ops];
            self.rodape_da_pagina(k + 1, total);
            paginas.push(self.paginas.pop().unwrap_or_default());
        }
        montar(paginas, &self.imagens)
    }
}

/// Monta o arquivo: as fontes e as fotos num `Resources` comum, uma página por lista de operações.
fn montar(paginas: Vec<Vec<Operation>>, imagens: &[Imagem]) -> Resultado<Vec<u8>> {
    let erro = |e: lopdf::Error| Erro::Regra(format!("Não consegui montar o PDF: {e}"));
    let mut doc = Document::with_version("1.5");
    let pai = doc.new_object_id();
    let fonte = |base: &str| dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => base, "Encoding" => "WinAnsiEncoding" };
    let mut fontes = Dictionary::new();
    let nomes = [
        "Helvetica",
        "Helvetica-Bold",
        "Times-Roman",
        "Times-Bold",
        "Courier",
        "Courier-Bold",
    ];
    for (k, base) in nomes.iter().enumerate() {
        fontes.set(format!("F{}", k + 1), doc.add_object(fonte(base)));
    }
    let mut xobjetos = Dictionary::new();
    for (k, i) in imagens.iter().enumerate() {
        let id = doc.add_object(i.stream());
        xobjetos.set(format!("Im{k}"), id);
    }
    let recursos = doc.add_object(dictionary! { "Font" => fontes, "XObject" => xobjetos });
    let mut filhas: Vec<Object> = Vec::new();
    for ops in paginas {
        let conteudo = Content { operations: ops }.encode().map_err(erro)?;
        let c = doc.add_object(Stream::new(dictionary! {}, conteudo));
        let p = doc.add_object(dictionary! { "Type" => "Page", "Parent" => pai, "Contents" => c });
        filhas.push(p.into());
    }
    let quantas = filhas.len() as i64;
    let caixa: Vec<Object> = vec![0.into(), 0.into(), LARGURA.into(), ALTURA.into()];
    doc.objects.insert(
        pai,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => filhas, "Count" => quantas, "Resources" => recursos, "MediaBox" => caixa }),
    );
    let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pai });
    doc.trailer.set("Root", catalogo);
    doc.compress();
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes)
        .map_err(|e| Erro::Regra(format!("Não consegui gravar o PDF: {e}")))?;
    Ok(bytes)
}

#[cfg(test)]
#[path = "testes.rs"]
mod testes;

#[cfg(test)]
#[path = "vistorias_testes.rs"]
mod vistorias_testes;
