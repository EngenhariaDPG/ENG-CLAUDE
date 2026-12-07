//! Os modelos de checklist prontos (fase 11, F11-R06): o ponto de partida para o Denys copiar e ajustar. Cada
//! pergunta cita a norma de referência só pelo nome da norma (sem o número do item): o RT confere o texto da versão
//! em vigor e o manual do fabricante antes do primeiro uso. A tela avisa isso na cópia.

use crate::checklist::{DefinicaoItem, Formato, ItemChecklist};
use crate::modelo_checklist::{AssinaturaPedida, DadosModelo};
use crate::pdf::layout::Layout;
use serde::Serialize;
use ts_rs::TS;

/// Um modelo pronto: a chave (fica no modelo copiado) e a ficha.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ModeloPronto {
    /// A chave ("betoneira").
    pub chave: String,
    /// A ficha.
    pub dados: DadosModelo,
}

/// Monta as perguntas de um modelo pronto, numa seção de cada vez, com a referência de cada uma.
struct Montador {
    itens: Vec<ItemChecklist>,
    secao: String,
    referencia: String,
}

impl Montador {
    fn novo() -> Self {
        Montador {
            itens: vec![],
            secao: String::new(),
            referencia: String::new(),
        }
    }

    /// Começa uma seção; as perguntas seguintes citam `referencia`.
    fn secao(&mut self, nome: &str, referencia: &str) -> &mut Self {
        self.secao = nome.into();
        self.referencia = referencia.into();
        self
    }

    /// Uma pergunta com o formato `d` (a seção e a referência entram aqui).
    fn com(&mut self, texto: &str, d: DefinicaoItem) -> &mut Self {
        let id = format!("p{}", self.itens.len() + 1);
        let definicao = DefinicaoItem {
            secao: Some(self.secao.clone()),
            referencia: Some(self.referencia.clone()),
            ..d
        };
        self.itens.push(ItemChecklist {
            id,
            texto: texto.into(),
            definicao,
        });
        self
    }

    /// Conforme, não conforme ou não se aplica.
    fn c(&mut self, texto: &str) -> &mut Self {
        self.com(texto, DefinicaoItem::default())
    }

    /// Conforme com foto obrigatória.
    fn cf(&mut self, texto: &str) -> &mut Self {
        self.com(
            texto,
            DefinicaoItem {
                foto_obrigatoria: true,
                ..Default::default()
            },
        )
    }

    /// Medição com a unidade e a faixa aceitável.
    fn m(
        &mut self,
        texto: &str,
        unidade: &str,
        minimo: Option<f64>,
        maximo: Option<f64>,
    ) -> &mut Self {
        let d = DefinicaoItem {
            formato: Formato::Medicao,
            unidade: Some(unidade.into()),
            minimo,
            maximo,
            ..Default::default()
        };
        self.com(texto, d)
    }

    /// Sim ou não, com a resposta certa.
    fn sn(&mut self, texto: &str, esperado: bool) -> &mut Self {
        self.com(
            texto,
            DefinicaoItem {
                formato: Formato::SimNao,
                esperado: Some(esperado),
                ..Default::default()
            },
        )
    }

    /// Uma das opções.
    fn l(&mut self, texto: &str, opcoes: &[&str]) -> &mut Self {
        let d = DefinicaoItem {
            formato: Formato::Lista,
            opcoes: opcoes.iter().map(|o| o.to_string()).collect(),
            ..Default::default()
        };
        self.com(texto, d)
    }

    /// Um texto.
    fn t(&mut self, texto: &str) -> &mut Self {
        self.com(
            texto,
            DefinicaoItem {
                formato: Formato::Texto,
                ..Default::default()
            },
        )
    }

    /// O modelo com o relatório padrão e as duas assinaturas de sempre.
    fn modelo(&mut self, nome: &str, norma: &str, descricao: &str) -> DadosModelo {
        DadosModelo {
            nome: nome.into(),
            norma: Some(norma.into()),
            descricao: Some(descricao.into()),
            itens: std::mem::take(&mut self.itens),
            assinaturas: vec![
                AssinaturaPedida {
                    papel: "Responsável técnico".into(),
                    obrigatoria: true,
                },
                AssinaturaPedida {
                    papel: "Responsável na obra".into(),
                    obrigatoria: false,
                },
            ],
            relatorio: Layout::padrao(),
            laudo: Layout::laudo_padrao(),
        }
    }
}

/// Os itens elétricos comuns às máquinas de obra.
fn eletrica(b: &mut Montador, referencia: &str) {
    b.secao("Elétrica", referencia)
        .c("Cabo de alimentação sem emendas, cortes ou isolação danificada")
        .c("Plugue e tomada industriais, com aterramento")
        .sn(
            "O circuito tem dispositivo DR (diferencial residual)?",
            true,
        )
        .m("Resistência do aterramento", "ohm", None, Some(10.0))
        .c("Botão de parada de emergência acessível e funcionando")
        .c("Painel de comando fechado, sem partes vivas expostas");
}

/// Betoneira.
fn betoneira() -> DadosModelo {
    let mut b = Montador::novo();
    b.secao("Identificação", "NR-12")
        .l(
            "Acionamento",
            &[
                "Elétrico monofásico",
                "Elétrico trifásico",
                "Motor a combustão",
            ],
        )
        .m("Capacidade do tambor", "L", None, None)
        .c("Placa do fabricante legível (modelo, número de série, capacidade)");
    b.secao("Proteções", "NR-12")
        .cf("Proteção fixa das polias e da correia")
        .cf("Proteção da coroa e do pinhão do tambor")
        .c("Volante ou alavanca de basculamento com trava")
        .c("Tambor sem trincas, amassados ou soldas soltas");
    eletrica(&mut b, "NR-10, NR-12");
    b.secao("Instalação", "NR-18")
        .c("Base nivelada e firme, com a máquina calçada")
        .c("Área de operação sinalizada e livre")
        .sn("O operador recebeu o treinamento da máquina?", true)
        .t("Observação sobre a instalação");
    b.modelo(
        "Betoneira (pronto)",
        "NR-12, NR-18, NR-10",
        "Inspeção periódica de betoneira de obra: proteções, elétrica e instalação.",
    )
}

/// Mini grua.
fn mini_grua() -> DadosModelo {
    let mut b = Montador::novo();
    b.secao("Identificação", "NR-18")
        .m("Capacidade nominal", "kg", None, None)
        .c("Placa com a capacidade visível ao operador");
    b.secao("Estrutura e fixação", "NR-18, NR-12")
        .cf("Fixação da mini grua na laje ou na estrutura conforme o projeto")
        .c("Lança, coluna e base sem trincas, deformações ou corrosão")
        .c("Parafusos e pinos completos e travados")
        .c("Contrapeso ou ancoragem conforme o manual do fabricante");
    b.secao("Cabo e gancho", "NR-18, ABNT NBR ISO 4309")
        .cf("Cabo de aço sem fios rompidos, amassamentos ou gaiola de passarinho")
        .m("Diâmetro do cabo medido", "mm", None, None)
        .c("Gancho com trava de segurança")
        .c("Tambor com no mínimo as voltas de cabo do manual do fabricante");
    b.secao("Comandos e segurança", "NR-12")
        .c("Fim de curso de subida funcionando")
        .c("Freio do motor segurando a carga nominal")
        .c("Botoeira com parada de emergência");
    eletrica(&mut b, "NR-10, NR-12");
    b.secao("Operação", "NR-18")
        .c("Área de içamento isolada e sinalizada")
        .sn("O operador recebeu o treinamento da máquina?", true);
    b.modelo(
        "Mini grua (pronto)",
        "NR-18, NR-12, NR-10",
        "Inspeção periódica de mini grua: fixação, cabo, gancho, freio, fim de curso e elétrica.",
    )
}

/// Guincho de coluna.
fn guincho_de_coluna() -> DadosModelo {
    let mut b = Montador::novo();
    b.secao("Identificação", "NR-18")
        .m("Capacidade nominal", "kg", None, None)
        .c("Placa com a capacidade visível ao operador");
    b.secao("Fixação", "NR-18")
        .cf("Coluna fixada no piso e na laje conforme o manual do fabricante")
        .c("Braço giratório com o pino e a trava em ordem")
        .c("Estrutura sem trincas, deformações ou corrosão");
    b.secao("Cabo e gancho", "NR-18, ABNT NBR ISO 4309")
        .cf("Cabo de aço sem fios rompidos, amassamentos ou gaiola de passarinho")
        .c("Gancho com trava de segurança")
        .c("Polia com o cabo bem assentado");
    b.secao("Comandos e segurança", "NR-12")
        .c("Fim de curso de subida funcionando")
        .c("Freio segurando a carga nominal")
        .c("Botoeira com parada de emergência");
    eletrica(&mut b, "NR-10, NR-12");
    b.secao("Operação", "NR-18")
        .c("Guarda-corpo e cancela no ponto de recebimento da carga")
        .sn("O operador recebeu o treinamento da máquina?", true);
    b.modelo(
        "Guincho de coluna (pronto)",
        "NR-18, NR-12, NR-10",
        "Inspeção periódica de guincho de coluna: fixação, cabo, gancho, freio, fim de curso e elétrica.",
    )
}

/// Elevador de cremalheira.
fn elevador_cremalheira() -> DadosModelo {
    let mut b = Montador::novo();
    b.secao("Identificação", "NR-18, ABNT NBR 16200")
        .l("Uso", &["Passageiros e carga", "Só carga"])
        .m("Capacidade nominal", "kg", None, None)
        .m("Altura da torre", "m", None, None)
        .sn("Há ART do projeto de instalação e da manutenção?", true);
    b.secao("Torre e ancoragens", "ABNT NBR 16200")
        .cf("Ancoragens da torre na estrutura conforme o projeto")
        .c("Módulos da torre sem trincas, deformações ou corrosão")
        .c("Parafusos dos módulos completos e apertados")
        .c("Cremalheira sem dentes quebrados ou desgaste excessivo");
    b.secao("Cabine e acessos", "NR-18, ABNT NBR 16200")
        .c("Portas da cabine com intertravamento")
        .c("Portas dos pavimentos com intertravamento e fechadas")
        .c("Rampas de acesso com guarda-corpo")
        .c("Cercado da base com porta intertravada");
    b.secao("Segurança", "ABNT NBR 16200")
        .cf("Freio de segurança (paraquedas) dentro da validade do teste")
        .c("Fins de curso de subida, de descida e final funcionando")
        .c("Limitador de carga funcionando")
        .c("Amortecedores da base em ordem")
        .c("Botão de emergência na cabine");
    eletrica(&mut b, "NR-10, ABNT NBR 16200");
    b.secao("Operação", "NR-18")
        .sn("O ascensorista recebeu o treinamento?", true)
        .c("Livro de inspeção diária preenchido");
    b.modelo(
        "Elevador de cremalheira (pronto)",
        "NR-18, ABNT NBR 16200, NR-10",
        "Inspeção periódica de elevador de cremalheira de obra.",
    )
}

/// Balancim e andaime suspenso.
fn balancim() -> DadosModelo {
    let mut b = Montador::novo();
    b.secao("Identificação", "NR-18")
        .l("Acionamento", &["Manual", "Motorizado"])
        .m("Comprimento da plataforma", "m", None, None)
        .sn("Há projeto e ART da instalação?", true);
    b.secao("Sustentação", "NR-18")
        .cf("Vigas de sustentação (afastadores) fixadas conforme o projeto")
        .c("Contrapesos fixos à viga, sem materiais soltos")
        .c("Cabos de sustentação sem fios rompidos ou amassamentos");
    b.secao("Plataforma", "NR-18")
        .c("Guarda-corpo e rodapé em todo o perímetro")
        .c("Piso sem aberturas ou peças soltas")
        .c("Placa com a carga máxima");
    b.secao("Guinchos e freios", "NR-18, NR-12")
        .c("Guinchos com trava e dispositivo de segurança")
        .c("Freio do guincho motorizado funcionando");
    b.secao("Proteção contra queda", "NR-35")
        .cf("Cabo-guia (linha de vida vertical) independente para cada trabalhador")
        .c("Trava-quedas compatível com o cabo-guia")
        .sn(
            "Os trabalhadores têm o treinamento de trabalho em altura?",
            true,
        );
    b.modelo(
        "Balancim e andaime suspenso (pronto)",
        "NR-18, NR-35, NR-12",
        "Inspeção de balancim (andaime suspenso) manual ou motorizado.",
    )
}

/// Linha de vida.
fn linha_de_vida() -> DadosModelo {
    let mut b = Montador::novo();
    b.secao("Identificação", "NR-35")
        .l(
            "Tipo",
            &[
                "Horizontal flexível",
                "Horizontal rígida",
                "Vertical",
                "Ponto de ancoragem",
            ],
        )
        .m("Vão entre ancoragens", "m", None, None)
        .m("Número de usuários simultâneos", "pessoas", Some(1.0), None)
        .sn("Há projeto e ART do sistema de ancoragem?", true);
    b.secao("Ancoragens", "NR-35, ABNT NBR 16325")
        .cf("Pontos de ancoragem fixados conforme o projeto")
        .c("Chumbadores e parafusos sem corrosão ou folga")
        .c("Estrutura de apoio sem trincas ou deformações");
    b.secao("Cabo e componentes", "NR-35, ABNT NBR 16325")
        .cf("Cabo de aço sem fios rompidos, amassamentos ou corrosão")
        .c("Esticador e terminais travados")
        .c("Absorvedor de energia sem sinal de acionamento")
        .c("Placa de identificação com a capacidade e a data da inspeção");
    b.secao("Uso", "NR-35")
        .t("Última inspeção registrada (data e responsável)")
        .sn("Os usuários têm o treinamento de trabalho em altura?", true);
    b.modelo(
        "Linha de vida (pronto)",
        "NR-35, ABNT NBR 16325",
        "Inspeção periódica de sistema de ancoragem e linha de vida.",
    )
}

/// Vaso de pressão.
fn vaso_de_pressao() -> DadosModelo {
    let mut b = Montador::novo();
    b.secao("Identificação", "NR-13")
        .l("Categoria do vaso", &["I", "II", "III", "IV", "V"])
        .m(
            "Pressão máxima de trabalho admissível (PMTA)",
            "kgf/cm²",
            None,
            None,
        )
        .c("Placa de identificação legível e fixada no vaso")
        .c("Categoria do vaso pintada em local visível")
        .sn("O prontuário do vaso está no estabelecimento?", true)
        .sn("O registro de segurança está atualizado?", true);
    b.secao("Dispositivos de segurança", "NR-13")
        .cf("Válvula de segurança com pressão de abertura até a PMTA")
        .t("Data da última calibração da válvula de segurança")
        .c("Manômetro em ordem e com a escala adequada à PMTA")
        .m(
            "Pressão de operação lida no manômetro",
            "kgf/cm²",
            None,
            None,
        );
    b.secao("Exame externo", "NR-13")
        .cf("Costado e tampos sem corrosão, deformações ou vazamentos")
        .c("Suportes e fixações em ordem")
        .c("Dreno funcionando");
    b.secao("Instalação", "NR-13")
        .c("Acesso fácil e seguro para operação e inspeção")
        .sn("O operador tem o treinamento exigido?", true)
        .t("Data da próxima inspeção de segurança periódica");
    b.modelo(
        "Vaso de pressão — NR-13 (pronto)",
        "NR-13",
        "Inspeção de segurança de vaso de pressão (exame externo e documentação).",
    )
}

/// PMOC.
fn pmoc() -> DadosModelo {
    let mut b = Montador::novo();
    b.secao("Identificação", "Lei 13.589/2018, Portaria MS 3.523/1998")
        .l(
            "Tipo do equipamento",
            &[
                "Split",
                "Multi split",
                "VRF",
                "Self contained",
                "Fan coil",
                "Chiller",
            ],
        )
        .m("Capacidade", "BTU/h", None, None)
        .t("Ambiente atendido");
    b.secao("Limpeza", "Portaria MS 3.523/1998, ABNT NBR 16401")
        .cf("Filtros de ar limpos ou trocados")
        .c("Serpentina da evaporadora limpa")
        .c("Bandeja de condensado limpa, sem água parada")
        .c("Dreno desobstruído")
        .c("Gabinete e grelhas limpos");
    b.secao("Medições", "ABNT NBR 16401")
        .m(
            "Temperatura do ar de insuflamento",
            "°C",
            Some(10.0),
            Some(18.0),
        )
        .m("Temperatura do ambiente", "°C", Some(23.0), Some(26.0))
        .m("Corrente do compressor", "A", None, None)
        .m("Tensão de alimentação", "V", Some(198.0), Some(242.0));
    b.secao("Condensadora", "ABNT NBR 16401")
        .c("Serpentina da condensadora limpa")
        .c("Isolamento da linha frigorífica em ordem")
        .c("Fixação e suportes em ordem");
    b.secao("Qualidade do ar", "Resolução ANVISA RE 9/2003")
        .sn("Há renovação de ar no ambiente?", true)
        .t("Observação sobre a qualidade do ar");
    b.modelo(
        "PMOC — manutenção de ar-condicionado (pronto)",
        "Lei 13.589/2018, Portaria MS 3.523/1998, ABNT NBR 16401, ANVISA RE 9/2003",
        "Rotina de manutenção do PMOC por equipamento: limpeza, medições e condensadora.",
    )
}

/// Os modelos prontos, na ordem da tela.
pub fn todos() -> Vec<ModeloPronto> {
    [
        ("betoneira", betoneira()),
        ("mini_grua", mini_grua()),
        ("guincho_de_coluna", guincho_de_coluna()),
        ("elevador_cremalheira", elevador_cremalheira()),
        ("balancim", balancim()),
        ("linha_de_vida", linha_de_vida()),
        ("vaso_de_pressao", vaso_de_pressao()),
        ("pmoc", pmoc()),
    ]
    .into_iter()
    .map(|(chave, dados)| ModeloPronto {
        chave: chave.into(),
        dados,
    })
    .collect()
}

/// O modelo pronto pela chave.
pub fn pela_chave(chave: &str) -> Option<ModeloPronto> {
    todos().into_iter().find(|m| m.chave == chave)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo_checklist::conferir_modelo;

    /// [F11-R06] cada modelo pronto passa na conferência do modelo, e toda pergunta tem a seção e a referência.
    #[test]
    fn f11_r06_modelos_prontos_passam_na_conferencia() {
        let prontos = todos();
        assert_eq!(prontos.len(), 8);
        for p in prontos {
            let antes = p.dados.itens.len();
            let m =
                conferir_modelo(p.dados.clone()).unwrap_or_else(|e| panic!("{}: {e:?}", p.chave));
            assert_eq!(m.itens.len(), antes, "{}: nenhuma pergunta some", p.chave);
            for i in &m.itens {
                assert!(
                    i.definicao.referencia.is_some() && i.definicao.secao.is_some(),
                    "{}: {}",
                    p.chave,
                    i.texto
                );
            }
        }
        assert!(pela_chave("betoneira").is_some() && pela_chave("nada").is_none());
    }

    /// [F13-R02] o Eng Campo leva os modelos prontos dentro do aplicativo, para inspecionar antes de parear. O arquivo
    /// `app/src/erp/gerado/modelos_prontos.json` tem de bater com `todos()`. Para regravar:
    /// `ENG_GERAR_TIPOS=1 cargo test -p eng-erp-inspecao-base f13_r02`.
    #[test]
    fn f13_r02_modelos_prontos_do_celular_em_dia() {
        let caminho = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../app/src/erp/gerado/modelos_prontos.json"
        );
        let novo = serde_json::to_string_pretty(&todos()).unwrap() + "\n";
        if std::env::var("ENG_GERAR_TIPOS").is_ok() {
            std::fs::write(caminho, &novo).unwrap();
            return;
        }
        let atual = std::fs::read_to_string(caminho).unwrap_or_default();
        assert!(
            atual == novo,
            "modelos_prontos.json desatualizado: rode ENG_GERAR_TIPOS=1 cargo test -p eng-erp-inspecao-base f13_r02"
        );
    }
}
