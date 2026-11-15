//! Vocabulário de temas do Raio-X (ADR 0026): o que a empresa tem ou faz que pede um serviço do
//! escritório. Cada serviço do catálogo diz quais temas atende (`servico_catalogo.temas`); as
//! evidências achadas na pesquisa apontam para temas; tema com evidência vira necessidade.

use serde::Serialize;
use ts_rs::TS;

/// Tema: código, rótulo, norma, palavras que o indicam, serviços de reserva e pergunta-padrão.
pub struct Tema {
    /// Código legível (o que aparece nas telas, no catálogo e na IA).
    pub codigo: &'static str,
    /// Nome do tema para a tela.
    pub rotulo: &'static str,
    /// Norma ou lei ligada ao tema ("" quando não há uma só).
    pub norma: &'static str,
    /// Palavras que indicam o tema nos textos (já normalizadas: sem acento, minúsculas).
    pub palavras: &'static [&'static str],
    /// Serviços ligados pelo nome, só para catálogo que ainda não marcou temas.
    pub servicos: &'static [&'static str],
    /// Pergunta-padrão para a conversa com o cliente.
    pub pergunta: &'static str,
}

/// Tema para a tela (código, rótulo e norma).
#[derive(Debug, Clone, Serialize, TS)]
#[ts(rename = "TemaRaioX")]
pub struct TemaDisponivel {
    /// código do tema
    pub codigo: &'static str,
    /// como aparece na tela
    pub rotulo: &'static str,
    /// norma ou lei ligada ("" quando não há)
    pub norma: &'static str,
    /// serviços ligados pelo nome, para o serviço do catálogo que ainda não marcou temas
    pub servicos_reserva: &'static [&'static str],
}

/// Os temas, para as telas.
pub fn temas() -> Vec<TemaDisponivel> {
    TEMAS
        .iter()
        .map(|t| TemaDisponivel {
            codigo: t.codigo,
            rotulo: t.rotulo,
            norma: t.norma,
            servicos_reserva: t.servicos,
        })
        .collect()
}

/// O tema pelo código.
pub fn tema(codigo: &str) -> Option<&'static Tema> {
    TEMAS.iter().find(|t| t.codigo == codigo)
}

/// Os códigos que existem, na ordem da lista, sem repetir (o resto é descartado).
pub fn so_temas_validos(codigos: &[String]) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for t in TEMAS {
        if codigos.iter().any(|c| c.trim() == t.codigo) {
            v.push(t.codigo.to_string());
        }
    }
    v
}

/// Palavra inteira (evita "obra" em "sobrado" ou "epi" em "episódio").
pub fn contem_palavra(texto_norm: &str, palavra: &str) -> bool {
    let mut inicio = 0;
    while let Some(i) = texto_norm[inicio..].find(palavra) {
        let a = inicio + i;
        let b = a + palavra.len();
        let antes = texto_norm[..a]
            .chars()
            .last()
            .is_none_or(|c| !c.is_alphanumeric());
        let depois = texto_norm[b..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric() || palavra.ends_with('-'));
        if antes && (depois || texto_norm[b..].starts_with('s')) {
            return true;
        }
        inicio = b;
    }
    false
}

/// O primeiro tema cujas palavras aparecem no texto (palavra inteira).
pub fn tema_do_texto(texto: &str) -> Option<&'static Tema> {
    let n = eng_plataforma::texto::normalizar(texto);
    TEMAS
        .iter()
        .find(|t| t.palavras.iter().any(|p| contem_palavra(&n, p)))
}

/// Os temas do Raio-X.
pub const TEMAS: &[Tema] = &[
    Tema {
        codigo: "seguranca_trabalho",
        rotulo: "Segurança do trabalho",
        norma: "NR-1, NR-4",
        palavras: &["seguranca do trabalho", "sesmt", "cipa", "normas regulamentadoras", "acidente zero", "tecnico de seguranca", "epi", "acidente de trabalho"],
        servicos: &[],
        pergunta: "Como está organizada a segurança do trabalho hoje (SESMT, técnico próprio ou consultoria)?",
    },
    Tema {
        codigo: "trabalho_altura",
        rotulo: "Trabalho em altura",
        norma: "NR-35",
        palavras: &["trabalho em altura", "nr-35", "nr 35", "nr35", "linha de vida", "andaime", "telhado", "fachada", "ancoragem", "cobertura metalica", "torre"],
        servicos: &["Laudo NR-35 / Linha de vida"],
        pergunta: "Como vocês controlam hoje o trabalho em altura (NR-35): linha de vida, pontos de ancoragem, laudos?",
    },
    Tema {
        codigo: "icamento",
        rotulo: "Içamento e movimentação de carga",
        norma: "NR-11, NR-12",
        palavras: &["guindaste", "guindastes", "munck", "icamento", "rigging", "ponte rolante", "talha", "portico", "movimentacao de carga", "guindauto", "caminhao guindaste", "empilhadeira"],
        servicos: &["Plano de rigging", "Laudo de guindaste veicular (munck)", "Laudo de patolamento"],
        pergunta: "Quem faz hoje o plano de rigging e os laudos dos equipamentos de içamento?",
    },
    Tema {
        codigo: "vasos_pressao",
        rotulo: "Vasos de pressão e caldeiras",
        norma: "NR-13",
        palavras: &["caldeira", "caldeiras", "vaso de pressao", "vasos de pressao", "nr-13", "nr 13", "nr13", "autoclave", "compressor de ar", "vapor", "laticinio", "laticinios", "lavanderia industrial"],
        servicos: &["Inspeção NR-13"],
        pergunta: "Os vasos de pressão e caldeiras estão com a inspeção NR-13 e o prontuário em dia?",
    },
    Tema {
        codigo: "climatizacao",
        rotulo: "Climatização",
        norma: "Lei 13.589 (PMOC)",
        palavras: &["ar-condicionado", "ar condicionado", "climatizacao", "hvac", "pmoc", "chiller", "refrigeracao", "split", "ambiente climatizado"],
        servicos: &["PMOC"],
        pergunta: "Vocês têm PMOC atualizado e um responsável técnico para a climatização?",
    },
    Tema {
        codigo: "maquinas",
        rotulo: "Máquinas e equipamentos",
        norma: "NR-12",
        palavras: &["nr-12", "nr 12", "nr12", "usinagem", "prensa", "torno", "injetora", "linha de producao", "maquinas e equipamentos", "caldeiraria", "metalurgica", "serralheria", "fabrica"],
        servicos: &[],
        pergunta: "As máquinas já passaram por apreciação de risco da NR-12?",
    },
    Tema {
        codigo: "obras",
        rotulo: "Obras e construção",
        norma: "NR-18",
        palavras: &["obra", "construcao", "edificacao", "empreendimento", "incorporacao", "reforma", "canteiro", "construtora", "estruturas metalicas"],
        servicos: &["Laudo NR-35 / Linha de vida", "Plano de rigging"],
        pergunta: "Quantas obras estão em andamento e quem responde pela segurança e pelos laudos de cada uma?",
    },
    Tema {
        codigo: "frota_equipamentos",
        rotulo: "Frota e locação de equipamentos",
        norma: "",
        palavras: &["frota", "locacao de equipamentos", "locadora", "locacao de maquinas", "maquinas pesadas", "caminhoes", "equipamentos para locacao", "transporte de cargas", "servico de transporte"],
        servicos: &["RT mensal de locadora", "Laudo de guindaste veicular (munck)"],
        pergunta: "Os equipamentos da frota têm laudos, ART e responsável técnico como os clientes exigem?",
    },
    Tema {
        codigo: "saude",
        rotulo: "Estabelecimento de saúde",
        norma: "NR-32, RDC 50",
        palavras: &["hospital", "clinica", "centro cirurgico", "maternidade", "pronto atendimento", "laboratorio de analises", "gases medicinais", "oxigenio medicinal", "odontologia", "consultorio"],
        servicos: &[],
        pergunta: "Como são feitas hoje a manutenção da rede de gases medicinais e a climatização das áreas críticas?",
    },
    Tema {
        codigo: "alimentos",
        rotulo: "Indústria de alimentos",
        norma: "NR-36, NR-13",
        palavras: &["frigorifico", "abatedouro", "armazenamento a frio", "laticinio", "laticinios", "camara fria", "amonia", "industria de alimentos", "pescado", "entreposto", "inspecao federal"],
        servicos: &[],
        pergunta: "Como estão hoje as caldeiras, a refrigeração por amônia e as câmaras frias (NR-13 e NR-36)?",
    },
    Tema {
        codigo: "inflamaveis",
        rotulo: "Inflamáveis e combustíveis",
        norma: "NR-20",
        palavras: &["posto de combustivel", "combustiveis", "tanque de combustivel", "diesel", "glp", "gas liquefeito", "inflamaveis", "ponto de abastecimento", "pontos de abastecimento", "postos revendedores"],
        servicos: &[],
        pergunta: "Os tanques e o armazenamento de inflamáveis têm o prontuário e a análise de riscos da NR-20?",
    },
    Tema {
        codigo: "eletricidade",
        rotulo: "Instalações elétricas",
        norma: "NR-10",
        palavras: &["subestacao", "cabine primaria", "media tensao", "alta tensao", "painel eletrico", "nr-10", "nr 10", "nr10", "usina solar", "energia solar"],
        servicos: &[],
        pergunta: "O prontuário das instalações elétricas (NR-10) está atualizado?",
    },
    Tema {
        codigo: "incendio",
        rotulo: "Incêndio e SPDA",
        norma: "AVCB, NBR 5419",
        palavras: &["avcb", "clcb", "bombeiros", "incendio", "spda", "para-raios", "pararraios", "hidrante", "sprinkler"],
        servicos: &[],
        pergunta: "O AVCB está em dia e o SPDA tem laudo recente?",
    },
    Tema {
        codigo: "crescimento",
        rotulo: "Crescimento",
        norma: "",
        palavras: &["trabalhe conosco", "vagas", "estamos contratando", "nova unidade", "expansao", "inauguracao", "inaugura", "ampliacao"],
        servicos: &[],
        pergunta: "Com a expansão, que exigências novas (laudos, ART, licenças) vão aparecer?",
    },
    Tema {
        codigo: "certificacoes",
        rotulo: "Certificações e auditorias",
        norma: "",
        palavras: &["iso 9001", "iso 14001", "iso 45001", "certificacao", "certificada", "auditoria", "gestao da qualidade"],
        servicos: &[],
        pergunta: "As auditorias de certificação pedem algum laudo ou ART que hoje dá trabalho?",
    },
    Tema {
        codigo: "licitacoes",
        rotulo: "Vende para o governo",
        norma: "Lei 14.133 (habilitação técnica)",
        palavras: &["licitacao", "pregao", "edital", "contrato administrativo", "ata de registro de precos", "prefeitura municipal"],
        servicos: &[],
        pergunta: "Nas licitações, quem emite os atestados, ARTs e laudos que a habilitação técnica pede?",
    },
];

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn codigos_unicos_e_palavras_normalizadas() {
        for (i, t) in TEMAS.iter().enumerate() {
            assert!(
                TEMAS[i + 1..].iter().all(|o| o.codigo != t.codigo),
                "{}",
                t.codigo
            );
            for p in t.palavras {
                assert_eq!(
                    *p,
                    eng_plataforma::texto::normalizar(p),
                    "{}: {p}",
                    t.codigo
                );
            }
        }
        let v = so_temas_validos(&["climatizacao".into(), "inventado".into(), "saude".into()]);
        assert_eq!(v, vec!["climatizacao", "saude"], "na ordem do vocabulário");
    }
}
