//! Detalhes típicos (sem escala): suporte de duto, dreno com sifão e instalação de split. São
//! esquemas de referência para a obra, com as notas; o projetista edita no CAD se precisar.

use crate::folha::Area;
use crate::{Alinhamento, Desenho, P};

/// Tamanho de cada detalhe desenhado em [`suporte`], [`dreno`] e [`split`] (mm, antes de ampliar).
const LARGURA_DETALHE: f64 = 200.0;
const ALTURA_DETALHE: f64 = 180.0;

/// Desenha os três detalhes lado a lado na área, ampliados para ocupar a folha.
pub fn desenhar(d: &mut Desenho, area: Area) {
    let (x0, y0, x1, y1) = area;
    let w = (x1 - x0) / 3.0;
    let s = (w / LARGURA_DETALHE)
        .min((y1 - y0) / ALTURA_DETALHE)
        .max(0.3);
    let funcoes: [fn(&mut Desenho, P); 3] = [suporte, dreno, split];
    for (i, f) in funcoes.iter().enumerate() {
        let mut parte = Desenho::novo(LARGURA_DETALHE, ALTURA_DETALHE);
        f(&mut parte, (0.0, 30.0));
        let o = (
            x0 + i as f64 * w,
            y0 + ((y1 - y0) - ALTURA_DETALHE * s) / 2.0,
        );
        d.entidades
            .extend(parte.entidades.into_iter().map(|e| e.transformada(s, o)));
    }
}

/// Título e linha de baixo de um detalhe.
fn titulo(d: &mut Desenho, o: P, numero: u32, texto: &str) {
    d.texto(
        "detalhe",
        (o.0, o.1 - 15.0),
        4.0,
        format!("DETALHE {numero} — {texto}"),
        Alinhamento::Esquerda,
    );
    d.linha("detalhe", (o.0, o.1 - 17.0), (o.0 + 120.0, o.1 - 17.0));
    d.texto(
        "detalhe",
        (o.0, o.1 - 22.0),
        2.5,
        "SEM ESCALA",
        Alinhamento::Esquerda,
    );
}

/// Nota com chamada: texto na posição `t` e linha até o ponto `alvo`.
fn chamada(d: &mut Desenho, t: P, alvo: P, texto: &str) {
    d.linha("detalhe", alvo, (t.0 - 1.0, t.1 + 1.0));
    d.texto("detalhe", t, 2.5, texto, Alinhamento::Esquerda);
}

/// 1. Suporte de duto retangular com tirantes e cantoneira.
fn suporte(d: &mut Desenho, o: P) {
    titulo(d, o, 1, "SUPORTE DE DUTO");
    let (x, y) = (o.0 + 20.0, o.1 + 20.0);
    // laje
    d.linha("detalhe", (x - 15.0, y + 110.0), (x + 95.0, y + 110.0));
    for i in 0..11 {
        let xi = x - 15.0 + i as f64 * 10.0;
        d.linha("detalhe", (xi, y + 110.0), (xi + 6.0, y + 116.0));
    }
    // tirantes, cantoneira e duto
    for xt in [x, x + 80.0] {
        d.linha("detalhe", (xt, y + 110.0), (xt, y - 4.0));
        d.retangulo("detalhe", (xt - 3.0, y - 7.0), (xt + 3.0, y - 4.0));
    }
    d.poli(
        "detalhe",
        vec![
            (x - 8.0, y - 4.0),
            (x + 88.0, y - 4.0),
            (x + 88.0, y),
            (x - 8.0, y),
        ],
        true,
        false,
    );
    d.retangulo("duto", (x + 10.0, y), (x + 70.0, y + 35.0));
    d.poli(
        "duto",
        vec![
            (x + 8.0, y),
            (x + 8.0, y + 37.0),
            (x + 72.0, y + 37.0),
            (x + 72.0, y),
        ],
        false,
        true,
    );
    chamada(
        d,
        (x + 100.0, y + 80.0),
        (x + 80.0, y + 70.0),
        "Tirante roscado com porcas e arruelas",
    );
    chamada(
        d,
        (x + 100.0, y + 50.0),
        (x + 70.0, y + 20.0),
        "Duto em chapa galvanizada (seção no desenho)",
    );
    chamada(
        d,
        (x + 100.0, y + 30.0),
        (x + 72.0, y + 37.0),
        "Isolamento térmico, quando indicado",
    );
    chamada(
        d,
        (x + 100.0, y + 5.0),
        (x + 88.0, y - 2.0),
        "Cantoneira de apoio",
    );
    chamada(
        d,
        (x + 100.0, y + 112.0),
        (x + 90.0, y + 112.0),
        "Laje ou estrutura",
    );
    d.texto(
        "detalhe",
        (o.0, o.1 - 28.0),
        2.5,
        "Espaçamento e bitolas conforme ABNT NBR 16401-1 e SMACNA.",
        Alinhamento::Esquerda,
    );
}

/// 2. Dreno da evaporadora com sifão.
fn dreno(d: &mut Desenho, o: P) {
    titulo(d, o, 2, "DRENO COM SIFÃO");
    let (x, y) = (o.0 + 20.0, o.1 + 40.0);
    d.retangulo("detalhe", (x, y + 70.0), (x + 70.0, y + 95.0));
    d.texto(
        "detalhe",
        (x + 35.0, y + 80.0),
        3.0,
        "EVAPORADORA",
        Alinhamento::Centro,
    );
    // saída, descida, sifão em U e trecho inclinado até o ralo
    let tubo = vec![
        (x + 60.0, y + 70.0),
        (x + 60.0, y + 40.0),
        (x + 60.0, y + 20.0),
        (x + 72.0, y + 20.0),
        (x + 72.0, y + 40.0),
        (x + 84.0, y + 40.0),
        (x + 150.0, y + 30.0),
        (x + 150.0, y + 5.0),
    ];
    d.poli("detalhe", tubo, false, false);
    d.linha("detalhe", (x + 140.0, y), (x + 160.0, y));
    chamada(
        d,
        (x + 90.0, y + 15.0),
        (x + 66.0, y + 20.0),
        "Sifão (altura maior que a pressão no ponto de saída)",
    );
    chamada(
        d,
        (x + 110.0, y + 50.0),
        (x + 117.0, y + 35.0),
        "Inclinação mínima conforme as regras do projeto",
    );
    chamada(
        d,
        (x + 165.0, y + 3.0),
        (x + 152.0, y + 3.0),
        "Ralo sifonado ou ponto de descarga",
    );
    d.texto(
        "detalhe",
        (o.0, o.1 - 28.0),
        2.5,
        "Diâmetro do dreno pela tabela do memorial; tubo de PVC rígido com isolamento até o sifão.",
        Alinhamento::Esquerda,
    );
}

/// 3. Instalação de split: evaporadora, condensadora, linhas e dreno.
fn split(d: &mut Desenho, o: P) {
    titulo(d, o, 3, "INSTALAÇÃO DE SPLIT");
    let (x, y) = (o.0 + 10.0, o.1 + 30.0);
    // parede
    d.retangulo("detalhe", (x + 80.0, y - 10.0), (x + 90.0, y + 120.0));
    d.retangulo("detalhe", (x, y + 85.0), (x + 70.0, y + 105.0));
    d.texto(
        "detalhe",
        (x + 35.0, y + 93.0),
        3.0,
        "EVAPORADORA",
        Alinhamento::Centro,
    );
    d.retangulo("detalhe", (x + 110.0, y), (x + 170.0, y + 50.0));
    d.circulo("detalhe", (x + 140.0, y + 25.0), 18.0);
    d.texto(
        "detalhe",
        (x + 140.0, y - 6.0),
        3.0,
        "CONDENSADORA",
        Alinhamento::Centro,
    );
    // linhas frigorígenas (líquido e sucção) com isolamento
    for (dy, nome) in [
        (0.0, "Linha de sucção isolada"),
        (4.0, "Linha de líquido isolada"),
    ] {
        d.poli(
            "frigorigena",
            vec![
                (x + 70.0, y + 90.0 + dy),
                (x + 100.0, y + 90.0 + dy),
                (x + 100.0, y + 35.0 + dy),
                (x + 110.0, y + 35.0 + dy),
            ],
            false,
            false,
        );
        chamada(
            d,
            (x + 115.0, y + 70.0 + dy * 3.0),
            (x + 100.0, y + 60.0 + dy),
            nome,
        );
    }
    d.poli(
        "detalhe",
        vec![
            (x + 10.0, y + 85.0),
            (x + 10.0, y + 30.0),
            (x + 40.0, y + 30.0),
        ],
        false,
        true,
    );
    chamada(
        d,
        (x + 5.0, y + 20.0),
        (x + 10.0, y + 40.0),
        "Dreno (detalhe 2)",
    );
    d.texto("detalhe", (o.0, o.1 - 28.0), 2.5, "Diâmetros, comprimento e desnível máximos e carga de fluido: manual do fabricante (memorial).", Alinhamento::Esquerda);
}
