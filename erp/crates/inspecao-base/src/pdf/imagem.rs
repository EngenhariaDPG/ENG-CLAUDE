//! As fotos do relatório: o JPEG entra como está (só lemos o tamanho no cabeçalho) e o PNG é aberto e
//! regravado em RGB (a transparência vira fundo branco). Outro formato (WEBP) fica de fora do PDF.

use lopdf::{dictionary, Object, Stream};

/// Uma foto pronta para o PDF.
#[derive(Debug, Clone)]
pub struct Imagem {
    /// Largura em pixels.
    pub largura: u32,
    /// Altura em pixels.
    pub altura: u32,
    /// O espaço de cor do PDF (DeviceRGB, DeviceGray ou DeviceCMYK).
    cores: &'static str,
    /// Os bytes: o JPEG inteiro, ou os pixels RGB do PNG.
    dados: Vec<u8>,
    /// É JPEG (o leitor de PDF decodifica).
    jpeg: bool,
}

impl Imagem {
    /// Lê um JPEG ou um PNG; `None` = não é nenhum dos dois ou está quebrado.
    pub fn ler(bytes: &[u8]) -> Option<Imagem> {
        if bytes.starts_with(&[0xFF, 0xD8]) {
            let (largura, altura, componentes) = tamanho_do_jpeg(bytes)?;
            let cores = match componentes {
                1 => "DeviceGray",
                3 => "DeviceRGB",
                4 => "DeviceCMYK",
                _ => return None,
            };
            return Some(Imagem {
                largura,
                altura,
                cores,
                dados: bytes.to_vec(),
                jpeg: true,
            });
        }
        if bytes.starts_with(b"\x89PNG") {
            return png_para_rgb(bytes);
        }
        None
    }

    /// O objeto de imagem do PDF.
    pub fn stream(&self) -> Stream {
        let mut d = dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => i64::from(self.largura),
            "Height" => i64::from(self.altura),
            "ColorSpace" => self.cores,
            "BitsPerComponent" => 8,
        };
        if self.jpeg {
            d.set("Filter", "DCTDecode");
            if self.cores == "DeviceCMYK" {
                // o JPEG CMYK do Photoshop vem invertido
                let inverte: Vec<Object> =
                    [1, 0, 1, 0, 1, 0, 1, 0].iter().map(|&v| v.into()).collect();
                d.set("Decode", inverte);
            }
        }
        let mut s = Stream::new(d, self.dados.clone());
        // o JPEG já é comprimido; o RGB do PNG o `compress` do documento comprime
        s.allows_compression = !self.jpeg;
        s
    }
}

/// Largura, altura e componentes de cor de um JPEG, lidos do marcador SOF.
fn tamanho_do_jpeg(b: &[u8]) -> Option<(u32, u32, u8)> {
    let mut i = 2;
    while i + 9 < b.len() {
        if b[i] != 0xFF {
            return None;
        }
        let marcador = b[i + 1];
        // marcadores sem tamanho (enchimento e reinício)
        if marcador == 0xFF || (0xD0..=0xD7).contains(&marcador) || marcador == 0x01 {
            i += 1;
            continue;
        }
        let tamanho = usize::from(u16::from_be_bytes([b[i + 2], b[i + 3]]));
        // SOF0..SOF15, menos DHT (C4), JPG (C8) e DAC (CC)
        if (0xC0..=0xCF).contains(&marcador) && ![0xC4, 0xC8, 0xCC].contains(&marcador) {
            let altura = u32::from(u16::from_be_bytes([b[i + 5], b[i + 6]]));
            let largura = u32::from(u16::from_be_bytes([b[i + 7], b[i + 8]]));
            return (largura > 0 && altura > 0).then_some((largura, altura, b[i + 9]));
        }
        i += 2 + tamanho;
    }
    None
}

/// Abre o PNG e devolve os pixels em RGB de 8 bits (a transparência sobre o branco).
fn png_para_rgb(bytes: &[u8]) -> Option<Imagem> {
    let mut decodificador = png::Decoder::new(bytes);
    decodificador
        .set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut leitor = decodificador.read_info().ok()?;
    let mut buf = vec![0; leitor.output_buffer_size()];
    let info = leitor.next_frame(&mut buf).ok()?;
    let pixels = &buf[..info.buffer_size()];
    let sobre_branco = |c: u8, alfa: u8| {
        ((u16::from(c) * u16::from(alfa) + 255 * (255 - u16::from(alfa))) / 255) as u8
    };
    let rgb: Vec<u8> = match info.color_type {
        png::ColorType::Rgb => pixels.to_vec(),
        png::ColorType::Rgba => pixels
            .chunks_exact(4)
            .flat_map(|p| {
                [
                    sobre_branco(p[0], p[3]),
                    sobre_branco(p[1], p[3]),
                    sobre_branco(p[2], p[3]),
                ]
            })
            .collect(),
        png::ColorType::Grayscale => pixels.iter().flat_map(|&g| [g, g, g]).collect(),
        png::ColorType::GrayscaleAlpha => pixels
            .chunks_exact(2)
            .flat_map(|p| {
                let g = sobre_branco(p[0], p[1]);
                [g, g, g]
            })
            .collect(),
        png::ColorType::Indexed => return None,
    };
    Some(Imagem {
        largura: info.width,
        altura: info.height,
        cores: "DeviceRGB",
        dados: rgb,
        jpeg: false,
    })
}
