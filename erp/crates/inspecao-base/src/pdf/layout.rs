//! O relatório montado com blocos (fase 11, F11-R03 e F11-R04): o que o Denys escolhe no modelo de checklist e o
//! desenhador ([`super::blocos`]) segue. Fica no JSON do modelo; sem modelo vale [`Layout::padrao`], igual ao
//! relatório da fase 8.
//!
//! O tema (F11-R07) dá a cor principal e a letra de cada parte: os títulos, os subtítulos e o texto comum, cada um com
//! a fonte, o tamanho, a cor e o negrito.
//!
//! Os textos do título, do texto livre e do rodapé aceitam os dados da inspeção entre chaves: `{equipamento}`,
//! `{data}`, `{obra}`… (as chaves de [`CHAVES`]).

use super::Familia;
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Os dados que o bloco de dados e as variáveis dos textos conhecem: (chave, rótulo).
pub const CHAVES: [(&str, &str); 21] = [
    ("cliente", "Cliente"),
    ("obra", "Obra"),
    ("construtora", "Construtora"),
    ("endereco", "Endereço da obra"),
    ("equipamento", "Equipamento"),
    ("tipo", "Tipo"),
    ("codigo", "Código"),
    ("fabricante", "Fabricante"),
    ("modelo", "Modelo"),
    ("numero_serie", "Número de série"),
    ("capacidade", "Capacidade"),
    ("data", "Data da inspeção"),
    ("inspecao", "Inspeção"),
    ("inspetor", "Responsável técnico"),
    ("crea", "CREA"),
    ("empresa", "Empresa"),
    ("proxima", "Próxima inspeção"),
    ("observacoes", "Observações"),
    // fase 12: o laudo (vazios no relatório da inspeção)
    ("laudo", "Laudo"),
    ("conclusao", "Conclusão"),
    ("norma", "Norma"),
];

/// O alinhamento de um título ou de uma fileira de imagens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Alinhamento {
    /// À esquerda.
    #[default]
    Esquerda,
    /// No centro.
    Centro,
    /// À direita.
    Direita,
    /// Imagens: a primeira à esquerda, a última à direita, as do meio entre elas.
    Espalhado,
}

/// Uma imagem do bloco de imagens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct ImagemDoBloco {
    /// De onde vem: "logo_empresa" (o logo dos ajustes), "logo_cliente" (o da ficha do cliente) ou
    /// "biblioteca:ID" (uma imagem da biblioteca do relatório).
    pub origem: String,
    /// A altura em pontos (a largura segue a proporção).
    pub altura: f32,
}

/// Uma parte do relatório.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "bloco", rename_all = "snake_case")]
pub enum Bloco {
    /// O cabeçalho de sempre: uma imagem à esquerda, o título e a empresa ao lado, um filete embaixo.
    Cabecalho {
        /// A imagem (a origem, como no bloco de imagens); vazio = sem imagem.
        #[ts(optional = nullable)]
        imagem: Option<String>,
        /// O título (aceita as variáveis).
        titulo: String,
        /// A linha de baixo (aceita as variáveis).
        #[ts(optional = nullable)]
        subtitulo: Option<String>,
    },
    /// Até três imagens lado a lado.
    Imagens {
        /// As imagens, da esquerda para a direita.
        imagens: Vec<ImagemDoBloco>,
        /// Onde ficam na linha.
        alinhamento: Alinhamento,
    },
    /// Um título.
    Titulo {
        /// O texto (aceita as variáveis).
        texto: String,
        /// O tamanho da letra.
        tamanho: f32,
        /// Onde fica na linha.
        alinhamento: Alinhamento,
    },
    /// Os dados da inspeção, em uma, duas ou três colunas.
    Dados {
        /// O título do bloco.
        #[ts(optional = nullable)]
        titulo: Option<String>,
        /// As chaves, na ordem (vazio = todos os dados que a inspeção tem); "campo:ID" = um campo do tipo.
        chaves: Vec<String>,
        /// Quantas colunas (1 a 3).
        colunas: u8,
    },
    /// As perguntas com as respostas.
    Checklist {
        /// O título do bloco.
        #[ts(optional = nullable)]
        titulo: Option<String>,
        /// Agrupa pelas seções do modelo.
        por_secao: bool,
        /// Mostra a referência da norma de cada pergunta.
        referencia: bool,
        /// Mostra a observação de cada pergunta.
        observacao: bool,
        /// Mostra as fotos de cada pergunta logo abaixo dela.
        fotos: bool,
        /// Mostra a contagem no alto ("N conformes · N não conformes").
        resumo: bool,
    },
    /// As pendências novas, as que continuam e as corrigidas.
    Pendencias {
        /// O título do bloco.
        #[ts(optional = nullable)]
        titulo: Option<String>,
    },
    /// O resumo no fim (fase 14, F14-R01): a lista numerada das pendências em aberto (as novas e as que continuam),
    /// só com o texto.
    ResumoPendencias {
        /// O título do bloco.
        #[ts(optional = nullable)]
        titulo: Option<String>,
    },
    /// Todas as fotos das perguntas juntas, com o número da pergunta.
    Fotos {
        /// O título do bloco.
        #[ts(optional = nullable)]
        titulo: Option<String>,
        /// Quantas por linha (2 a 4).
        por_linha: u8,
    },
    /// Um texto livre (aceita as variáveis; sai só se sobrar texto depois delas).
    Texto {
        /// O título do bloco.
        #[ts(optional = nullable)]
        titulo: Option<String>,
        /// O texto.
        texto: String,
    },
    /// As assinaturas da inspeção.
    Assinaturas {
        /// O título do bloco.
        #[ts(optional = nullable)]
        titulo: Option<String>,
        /// Quantas por linha (1 a 3).
        colunas: u8,
    },
    /// A conclusão do laudo (fase 12, F12-R02): a situação, o parecer e as recomendações. Só no laudo.
    Conclusao {
        /// O título do bloco.
        #[ts(optional = nullable)]
        titulo: Option<String>,
    },
    /// Um filete de margem a margem.
    Linha,
    /// Página nova.
    Pagina,
}

/// A letra de uma parte do relatório (F11-R07): a fonte, o tamanho, a cor e o negrito.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct EstiloTexto {
    /// A família da letra.
    pub fonte: Familia,
    /// O tamanho em pontos.
    pub tamanho: f32,
    /// A cor, `#rrggbb`.
    pub cor: String,
    /// Em negrito.
    #[serde(default)]
    pub negrito: bool,
}

impl EstiloTexto {
    /// Uma letra Helvetica na cor do texto de sempre.
    fn helvetica(tamanho: f32, negrito: bool) -> Self {
        EstiloTexto {
            fonte: Familia::Helvetica,
            tamanho,
            cor: "#111827".into(),
            negrito,
        }
    }

    /// A cor em número.
    pub fn cor_hex(&self) -> u32 {
        hex(&self.cor).unwrap_or(0x111827)
    }

    /// Confere a cor e põe o tamanho na faixa da parte.
    fn conferir(&mut self, campo: &str, minimo: f32, maximo: f32) -> Resultado<()> {
        self.cor = cor_conferida(&self.cor, campo)?;
        self.tamanho = if self.tamanho.is_finite() {
            self.tamanho.clamp(minimo, maximo)
        } else {
            minimo
        };
        Ok(())
    }
}

/// Um tema do Denys (F11-R07): a cor principal e a letra de cada parte, guardado com um nome para usar em vários
/// modelos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct TemaRelatorio {
    /// A cor principal, `#rrggbb`.
    pub cor: String,
    /// Os títulos.
    pub titulos: EstiloTexto,
    /// Os subtítulos.
    pub subtitulos: EstiloTexto,
    /// O texto comum.
    pub texto: EstiloTexto,
}

impl TemaRelatorio {
    /// Confere as cores e põe os tamanhos nas faixas de cada parte (as mesmas do relatório).
    pub fn conferir(mut self) -> Resultado<Self> {
        self.cor = cor_conferida(&self.cor, "cor")?;
        self.titulos.conferir("titulos", 12.0, 28.0)?;
        self.subtitulos.conferir("subtitulos", 9.0, 18.0)?;
        self.texto.conferir("texto", 8.0, 12.0)?;
        Ok(self)
    }
}

/// O número de uma cor `#rrggbb` (ou `rrggbb`).
fn hex(cor: &str) -> Option<u32> {
    let h = cor.trim().trim_start_matches('#');
    (h.len() == 6)
        .then(|| u32::from_str_radix(h, 16).ok())
        .flatten()
}

/// A cor em `#rrggbb` minúsculo; recusa o que não é cor.
fn cor_conferida(cor: &str, campo: &str) -> Resultado<String> {
    hex(cor)
        .map(|n| format!("#{n:06x}"))
        .ok_or_else(|| Erro::validacao(campo, "A cor é #rrggbb (ex.: #1f4e79)"))
}

/// O relatório inteiro: o tema (a cor principal e a letra de cada parte), o rodapé e os blocos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(rename = "LayoutRelatorio")]
pub struct Layout {
    /// O nome do tema pronto de onde as cores e as letras vieram (só para a tela; vazio = personalizado).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub tema: Option<String>,
    /// A cor principal, `#rrggbb` (os filetes e as barras dos títulos dos blocos).
    pub cor: String,
    /// Os títulos: o do cabeçalho e o bloco de título (F11-R07).
    pub titulos: EstiloTexto,
    /// Os subtítulos: o título de cada bloco, as seções do checklist e os grupos das pendências.
    pub subtitulos: EstiloTexto,
    /// O texto comum: os dados, as perguntas, as observações, o texto livre e o rodapé.
    pub texto: EstiloTexto,
    /// O rodapé de todas as páginas (aceita as variáveis; vazio = o dos ajustes).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub rodape: Option<String>,
    /// Os blocos, de cima para baixo.
    pub blocos: Vec<Bloco>,
}

impl Default for Layout {
    fn default() -> Self {
        Self::padrao()
    }
}

impl Layout {
    /// O relatório de sempre (fase 8): o cabeçalho com o logo, os dados, o checklist com as fotos, as pendências e
    /// as observações; mais as assinaturas, que só saem quando a inspeção tem.
    pub fn padrao() -> Self {
        Layout {
            // o mesmo nome do primeiro tema pronto da tela (`TEMAS` em `modelos/comum.ts`)
            tema: Some("Padrão azul".into()),
            cor: "#3b82f6".into(),
            titulos: EstiloTexto::helvetica(16.0, true),
            subtitulos: EstiloTexto::helvetica(12.0, true),
            texto: EstiloTexto::helvetica(10.0, false),
            rodape: None,
            blocos: vec![
                Bloco::Cabecalho {
                    imagem: Some("logo_empresa".into()),
                    titulo: "{titulo}".into(),
                    subtitulo: Some("{empresa}".into()),
                },
                Bloco::Dados {
                    titulo: None,
                    chaves: vec![],
                    colunas: 1,
                },
                Bloco::Checklist {
                    titulo: Some("Checklist".into()),
                    por_secao: true,
                    referencia: true,
                    observacao: true,
                    fotos: true,
                    resumo: true,
                },
                Bloco::Pendencias {
                    titulo: Some("Pendências".into()),
                },
                Bloco::Texto {
                    titulo: Some("Observações".into()),
                    texto: "{observacoes}".into(),
                },
                // F14-R01: o relatório fecha com o que ficou pendente, antes das assinaturas
                Bloco::ResumoPendencias {
                    titulo: Some("Resumo das pendências".into()),
                },
                Bloco::Assinaturas {
                    titulo: Some("Assinaturas".into()),
                    colunas: 2,
                },
            ],
        }
    }

    /// O laudo de sempre (fase 12, F12-R02): o cabeçalho, os dados, o objetivo, as normas, a metodologia, o
    /// checklist sem as fotos, as pendências, a conclusão, o registro fotográfico e as assinaturas.
    pub fn laudo_padrao() -> Self {
        let texto = |titulo: &str, texto: &str| Bloco::Texto {
            titulo: Some(titulo.into()),
            texto: texto.into(),
        };
        Layout {
            blocos: vec![
                Bloco::Cabecalho {
                    imagem: Some("logo_empresa".into()),
                    titulo: "Laudo técnico {laudo}".into(),
                    subtitulo: Some("{empresa}".into()),
                },
                Bloco::Dados { titulo: None, chaves: vec![], colunas: 1 },
                texto(
                    "Objetivo",
                    "Avaliar as condições de segurança e de operação do equipamento {equipamento}, instalado na obra \
                     {obra}, a partir da inspeção {inspecao} de {data}.",
                ),
                texto("Normas de referência", "{norma}"),
                texto(
                    "Metodologia",
                    "Inspeção visual e funcional do equipamento, com as medições e o registro fotográfico, pelo \
                     checklist do modelo.",
                ),
                Bloco::Checklist {
                    titulo: Some("Resultado da inspeção".into()),
                    por_secao: true,
                    referencia: true,
                    observacao: true,
                    fotos: false,
                    resumo: true,
                },
                Bloco::Pendencias { titulo: Some("Não conformidades".into()) },
                Bloco::Conclusao { titulo: Some("Conclusão".into()) },
                Bloco::Fotos { titulo: Some("Registro fotográfico".into()), por_linha: 3 },
                Bloco::Assinaturas { titulo: Some("Assinaturas".into()), colunas: 2 },
            ],
            ..Layout::padrao()
        }
    }

    /// O relatório tem o bloco de conclusão (só o laudo pode ter: o Eng Campo 1.3 não conhece o bloco).
    pub fn tem_conclusao(&self) -> bool {
        self.blocos
            .iter()
            .any(|b| matches!(b, Bloco::Conclusao { .. }))
    }

    /// Confere e acerta os números (cor válida, tamanhos e colunas nas faixas). Recusa o relatório sem blocos.
    pub fn conferir(mut self) -> Resultado<Layout> {
        // a cor e as faixas de cada parte: as mesmas do tema guardado
        let tema = TemaRelatorio {
            cor: self.cor,
            titulos: self.titulos,
            subtitulos: self.subtitulos,
            texto: self.texto,
        };
        let t = tema.conferir()?;
        (self.cor, self.titulos, self.subtitulos, self.texto) =
            (t.cor, t.titulos, t.subtitulos, t.texto);
        self.tema = self
            .tema
            .map(|t| t.trim().chars().take(60).collect::<String>())
            .filter(|t| !t.is_empty());
        self.rodape = self
            .rodape
            .map(|r| r.trim().chars().take(400).collect::<String>())
            .filter(|r| !r.is_empty());
        if self.blocos.is_empty() {
            return Err(Erro::validacao(
                "blocos",
                "O relatório precisa de ao menos um bloco",
            ));
        }
        if self.blocos.len() > 60 {
            return Err(Erro::validacao("blocos", "No máximo 60 blocos"));
        }
        for b in &mut self.blocos {
            acertar(b)?;
        }
        Ok(self)
    }

    /// A cor principal em número (`#3b82f6` → 0x3b82f6).
    pub fn cor_hex(&self) -> u32 {
        hex(&self.cor).unwrap_or(0x3b82f6)
    }
}

/// Os números de um bloco dentro das faixas; as imagens com a origem conhecida.
fn acertar(b: &mut Bloco) -> Resultado<()> {
    match b {
        Bloco::Imagens { imagens, .. } => {
            if imagens.is_empty() || imagens.len() > 3 {
                return Err(Erro::validacao(
                    "blocos",
                    "O bloco de imagens tem de 1 a 3 imagens",
                ));
            }
            for i in imagens.iter_mut() {
                conferir_origem(&i.origem)?;
                i.altura = i.altura.clamp(16.0, 160.0);
            }
        }
        Bloco::Cabecalho {
            imagem: Some(o), ..
        } => conferir_origem(o)?,
        Bloco::Titulo { tamanho, .. } => *tamanho = tamanho.clamp(9.0, 28.0),
        Bloco::Dados {
            colunas, chaves, ..
        } => {
            *colunas = (*colunas).clamp(1, 3);
            if let Some(c) = chaves
                .iter()
                .find(|c| !c.starts_with("campo:") && !CHAVES.iter().any(|(k, _)| k == c))
            {
                return Err(Erro::validacao("blocos", format!("Dado desconhecido: {c}")));
            }
        }
        Bloco::Fotos { por_linha, .. } => *por_linha = (*por_linha).clamp(2, 4),
        Bloco::Assinaturas { colunas, .. } => *colunas = (*colunas).clamp(1, 3),
        _ => {}
    }
    Ok(())
}

/// A origem de uma imagem: o logo da empresa, o do cliente ou uma da biblioteca.
fn conferir_origem(o: &str) -> Resultado<()> {
    let ok = o == "logo_empresa"
        || o == "logo_cliente"
        || o.strip_prefix("biblioteca:")
            .is_some_and(|id| id.parse::<i64>().is_ok());
    ok.then_some(())
        .ok_or_else(|| Erro::validacao("blocos", format!("Imagem desconhecida: {o}")))
}

/// Troca as variáveis `{chave}` pelos valores (a chave sem valor some).
pub fn preencher(texto: &str, valor: impl Fn(&str) -> Option<String>) -> String {
    let mut saida = String::new();
    let mut resto = texto;
    while let Some(i) = resto.find('{') {
        saida.push_str(&resto[..i]);
        let depois = &resto[i + 1..];
        match depois.find('}') {
            Some(j)
                if depois[..j]
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == ':') =>
            {
                saida.push_str(&valor(&depois[..j]).unwrap_or_default());
                resto = &depois[j + 1..];
            }
            _ => {
                saida.push('{');
                resto = depois;
            }
        }
    }
    saida.push_str(resto);
    saida
}
