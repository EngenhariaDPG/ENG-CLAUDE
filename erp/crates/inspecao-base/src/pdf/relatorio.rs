//! O relatório de inspeção em PDF, um por equipamento (F8-R06): o cabeçalho dos ajustes, a locadora, a
//! obra, a construtora, o equipamento, a data e o RT com o CREA; cada item do checklist com a resposta, a
//! observação e as fotos; as pendências novas, as corrigidas e as que continuam. Sem banco: quem chama
//! (o ERP ou o celular) junta os dados e as fotos em [`DadosRelatorio`]. Ninguém assina (limite da fase).

use super::{largura, Cor, Fonte, Pdf, LARGURA, MARGEM};
use crate::inspecao::Resposta;
use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use eng_plataforma::tempo::data_br;

const TEXTO: Cor = Cor::hex(0x111827);
const CINZA: Cor = Cor::hex(0x6b7280);
const FILETE: Cor = Cor::hex(0xd1d5db);
const FUNDO_ROTULO: Cor = Cor::hex(0xf3f4f6);
const VERDE: Cor = Cor::hex(0x2f9e6e);
const VERMELHO: Cor = Cor::hex(0xd64545);
const AZUL: Cor = Cor::hex(0x3b82f6);
const ESPACO_FOTOS: f32 = 8.0;
const ALTURA_MAXIMA_FOTO: f32 = 210.0;

/// Um item do checklist no relatório.
#[derive(Debug, Clone, Default)]
pub struct ItemDoRelatorio {
    /// O que foi verificado.
    pub texto: String,
    /// A resposta (vazia = sem resposta).
    pub resposta: Option<Resposta>,
    /// A observação.
    pub observacao: Option<String>,
    /// As fotos (JPEG ou PNG).
    pub fotos: Vec<Vec<u8>>,
}

/// Uma pendência no relatório.
#[derive(Debug, Clone, Default)]
pub struct PendenciaDoRelatorio {
    /// O que está errado.
    pub texto: String,
    /// Quando abriu.
    pub aberta_em: Option<NaiveDate>,
    /// A observação desta inspeção.
    pub observacao: Option<String>,
    /// As fotos desta inspeção.
    pub fotos: Vec<Vec<u8>>,
}

/// Tudo o que o relatório mostra.
#[derive(Debug, Clone, Default)]
pub struct DadosRelatorio {
    /// O título (dos ajustes).
    pub titulo: String,
    /// O texto do rodapé (dos ajustes).
    pub rodape: Option<String>,
    /// O logotipo (JPEG ou PNG).
    pub logo: Option<Vec<u8>>,
    /// Quem faz a inspeção (a empresa do RT).
    pub empresa: String,
    /// As linhas da ficha, na ordem: ("Locadora", "…"), ("Obra", "…")…
    pub ficha: Vec<(String, String)>,
    /// Os itens do checklist.
    pub itens: Vec<ItemDoRelatorio>,
    /// As pendências que abriram nesta inspeção.
    pub novas: Vec<PendenciaDoRelatorio>,
    /// As corrigidas nesta inspeção.
    pub corrigidas: Vec<PendenciaDoRelatorio>,
    /// As que continuam.
    pub continuam: Vec<PendenciaDoRelatorio>,
    /// Observações gerais.
    pub observacoes: Option<String>,
}

/// O rótulo e a cor de uma resposta.
fn selo(r: Option<Resposta>) -> (&'static str, Cor) {
    match r {
        Some(Resposta::Conforme) => ("Conforme", VERDE),
        Some(Resposta::NaoConforme) => ("Não conforme", VERMELHO),
        Some(Resposta::NaoSeAplica) => ("Não se aplica", CINZA),
        None => ("Sem resposta", CINZA),
    }
}

/// Gera o PDF.
pub fn gerar(d: &DadosRelatorio) -> Resultado<Vec<u8>> {
    let mut pdf = Pdf::novo();
    pdf.rodape = d.rodape.clone();
    cabecalho(&mut pdf, d);
    ficha(&mut pdf, &d.ficha);
    resumo(&mut pdf, &d.itens);
    titulo_de_secao(&mut pdf, "Checklist");
    for (k, i) in d.itens.iter().enumerate() {
        item(&mut pdf, k + 1, i);
    }
    pendencias(&mut pdf, d);
    if let Some(o) = &d.observacoes {
        titulo_de_secao(&mut pdf, "Observações");
        pdf.paragrafo(
            MARGEM,
            LARGURA - 2.0 * MARGEM,
            o,
            Fonte::Normal,
            10.0,
            TEXTO,
        );
    }
    pdf.gravar()
}

/// O logotipo, o título e a empresa, com um filete embaixo.
fn cabecalho(pdf: &mut Pdf, d: &DadosRelatorio) {
    let topo = pdf.y;
    let mut x_titulo = MARGEM;
    if let Some((n, l, a)) = d.logo.as_deref().and_then(|b| pdf.guardar_imagem(b)) {
        // o logo cabe em 110 × 48 pontos, sem distorcer
        let escala = (110.0 / l as f32).min(48.0 / a as f32);
        let (lw, ah) = (l as f32 * escala, a as f32 * escala);
        pdf.imagem(n, MARGEM, topo - ah, lw, ah);
        x_titulo = MARGEM + lw + 14.0;
    }
    pdf.texto(
        x_titulo,
        topo - 18.0,
        &d.titulo,
        Fonte::Negrito,
        16.0,
        TEXTO,
    );
    pdf.texto(
        x_titulo,
        topo - 36.0,
        &d.empresa,
        Fonte::Normal,
        10.0,
        CINZA,
    );
    pdf.y = topo - 56.0;
    pdf.linha((MARGEM, pdf.y), (LARGURA - MARGEM, pdf.y), FILETE, 0.8);
    pdf.y -= 10.0;
}

/// A ficha em duas colunas: o rótulo cinza à esquerda, o valor à direita (quebrando a linha).
fn ficha(pdf: &mut Pdf, linhas: &[(String, String)]) {
    let col = 118.0;
    let largura_valor = LARGURA - 2.0 * MARGEM - col - 8.0;
    for (rotulo, valor) in linhas {
        let n = super::quebrar(valor, Fonte::Normal, 10.0, largura_valor).len();
        let altura = n as f32 * 13.0 + 6.0;
        pdf.garantir(altura);
        let base = pdf.y - altura;
        pdf.retangulo(MARGEM, base, col, altura, FUNDO_ROTULO);
        pdf.texto(
            MARGEM + 6.0,
            pdf.y - 13.0,
            rotulo,
            Fonte::Negrito,
            8.5,
            CINZA,
        );
        let y = pdf.y;
        pdf.y -= 1.0;
        pdf.paragrafo(
            MARGEM + col + 8.0,
            largura_valor,
            valor,
            Fonte::Normal,
            10.0,
            TEXTO,
        );
        pdf.y = y - altura;
        pdf.linha((MARGEM, pdf.y), (LARGURA - MARGEM, pdf.y), FILETE, 0.4);
    }
    pdf.y -= 8.0;
}

/// "N conformes · N não conformes · N não se aplicam".
fn resumo(pdf: &mut Pdf, itens: &[ItemDoRelatorio]) {
    let conta = |r: Resposta| itens.iter().filter(|i| i.resposta == Some(r)).count();
    let texto = format!(
        "{} itens: {} conformes · {} não conformes · {} não se aplicam",
        itens.len(),
        conta(Resposta::Conforme),
        conta(Resposta::NaoConforme),
        conta(Resposta::NaoSeAplica)
    );
    pdf.paragrafo(
        MARGEM,
        LARGURA - 2.0 * MARGEM,
        &texto,
        Fonte::Negrito,
        10.0,
        TEXTO,
    );
    pdf.y -= 6.0;
}

/// O título de uma seção, com um filete azul.
fn titulo_de_secao(pdf: &mut Pdf, titulo: &str) {
    pdf.garantir(60.0);
    pdf.y -= 10.0;
    pdf.retangulo(MARGEM, pdf.y - 16.0, 3.0, 14.0, AZUL);
    pdf.texto(
        MARGEM + 9.0,
        pdf.y - 13.0,
        titulo,
        Fonte::Negrito,
        12.0,
        TEXTO,
    );
    pdf.y -= 24.0;
}

/// Um item: o número e o texto, o selo da resposta à direita, a observação e as fotos.
fn item(pdf: &mut Pdf, numero: usize, i: &ItemDoRelatorio) {
    let (rotulo, cor) = selo(i.resposta);
    let largura_selo = largura(rotulo, Fonte::Negrito, 8.5) + 12.0;
    let largura_texto = LARGURA - 2.0 * MARGEM - largura_selo - 30.0;
    let guardadas = preparar_fotos(pdf, &i.fotos);
    pdf.garantir(36.0 + primeira_fileira(&guardadas));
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
        8.5,
        Cor(1.0, 1.0, 1.0),
    );
    pdf.texto(
        MARGEM,
        topo - 12.5,
        &format!("{numero}."),
        Fonte::Negrito,
        10.0,
        CINZA,
    );
    pdf.y -= 2.0;
    pdf.paragrafo(
        MARGEM + 22.0,
        largura_texto,
        &i.texto,
        Fonte::Negrito,
        10.0,
        TEXTO,
    );
    if let Some(o) = &i.observacao {
        pdf.paragrafo(
            MARGEM + 22.0,
            LARGURA - 2.0 * MARGEM - 22.0,
            o,
            Fonte::Normal,
            9.5,
            CINZA,
        );
    }
    fotos(pdf, &guardadas);
    pdf.y -= 6.0;
    pdf.linha((MARGEM, pdf.y), (LARGURA - MARGEM, pdf.y), FILETE, 0.4);
    pdf.y -= 4.0;
}

/// Uma foto guardada no documento: o número, a largura e a altura na página.
type FotoNaPagina = (usize, f32, f32);

/// Guarda as fotos no documento e calcula o tamanho de cada uma na coluna (sem distorcer).
fn preparar_fotos(pdf: &mut Pdf, fotos: &[Vec<u8>]) -> Vec<FotoNaPagina> {
    let coluna = (LARGURA - 2.0 * MARGEM - 22.0 - ESPACO_FOTOS) / 2.0;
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
fn primeira_fileira(fotos: &[FotoNaPagina]) -> f32 {
    fotos
        .iter()
        .take(2)
        .map(|f| f.2 + ESPACO_FOTOS)
        .fold(0.0, f32::max)
}

/// As fotos em duas colunas; página nova quando a fileira não cabe.
fn fotos(pdf: &mut Pdf, guardadas: &[FotoNaPagina]) {
    let coluna = (LARGURA - 2.0 * MARGEM - 22.0 - ESPACO_FOTOS) / 2.0;
    for par in guardadas.chunks(2) {
        let altura = par.iter().map(|f| f.2).fold(0.0, f32::max);
        pdf.garantir(altura + ESPACO_FOTOS);
        pdf.y -= ESPACO_FOTOS;
        for (k, (n, l, a)) in par.iter().enumerate() {
            let x = MARGEM + 22.0 + k as f32 * (coluna + ESPACO_FOTOS);
            pdf.imagem(*n, x, pdf.y - a, *l, *a);
        }
        pdf.y -= altura;
    }
}

/// As três listas de pendências (só as que têm alguma).
fn pendencias(pdf: &mut Pdf, d: &DadosRelatorio) {
    titulo_de_secao(pdf, "Pendências");
    if d.novas.is_empty() && d.corrigidas.is_empty() && d.continuam.is_empty() {
        pdf.paragrafo(
            MARGEM,
            LARGURA - 2.0 * MARGEM,
            "Nenhuma pendência.",
            Fonte::Normal,
            10.0,
            CINZA,
        );
        return;
    }
    for (titulo, lista, cor) in [
        ("Novas nesta inspeção", &d.novas, VERMELHO),
        ("Continuam pendentes", &d.continuam, Cor::hex(0xd97706)),
        ("Corrigidas nesta inspeção", &d.corrigidas, VERDE),
    ] {
        if lista.is_empty() {
            continue;
        }
        pdf.garantir(40.0);
        pdf.y -= 4.0;
        pdf.paragrafo(
            MARGEM,
            LARGURA - 2.0 * MARGEM,
            titulo,
            Fonte::Negrito,
            10.5,
            cor,
        );
        for p in lista.iter() {
            pendencia(pdf, p);
        }
    }
}

/// Uma pendência: o texto, desde quando, a observação e as fotos.
fn pendencia(pdf: &mut Pdf, p: &PendenciaDoRelatorio) {
    let largura_texto = LARGURA - 2.0 * MARGEM - 22.0;
    let guardadas = preparar_fotos(pdf, &p.fotos);
    pdf.garantir(30.0 + primeira_fileira(&guardadas));
    pdf.paragrafo(
        MARGEM + 22.0,
        largura_texto,
        &format!("• {}", p.texto),
        Fonte::Negrito,
        10.0,
        TEXTO,
    );
    if let Some(d) = p.aberta_em {
        pdf.paragrafo(
            MARGEM + 30.0,
            largura_texto,
            &format!("Aberta em {}", data_br(d)),
            Fonte::Normal,
            9.0,
            CINZA,
        );
    }
    if let Some(o) = &p.observacao {
        pdf.paragrafo(
            MARGEM + 30.0,
            largura_texto - 8.0,
            o,
            Fonte::Normal,
            9.5,
            CINZA,
        );
    }
    fotos(pdf, &guardadas);
    pdf.y -= 4.0;
}
