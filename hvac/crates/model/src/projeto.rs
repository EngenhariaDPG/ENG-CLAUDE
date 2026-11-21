//! O projeto inteiro: dados da obra, clima, materiais, planta de fundo e ambientes.

use crate::{Ambiente, CategoriaUso, Coifa, ConfigFolhas, Escada, ParametrosRts, Rede};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Versão do formato do projeto. Suba quando mudar um campo de um jeito que um arquivo antigo
/// não leia mais sozinho, e escreva a migração em `hvac-store`.
pub const VERSAO_FORMATO: u32 = 1;

/// Um projeto de climatização (um arquivo `.enghvac`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Projeto {
    /// Versão do formato em que foi gravado ([`VERSAO_FORMATO`]).
    pub versao_formato: u32,
    /// Dados da obra e do responsável técnico.
    pub obra: DadosObra,
    /// Condições de projeto (externas, internas e de insuflamento).
    pub clima: Clima,
    /// Método de cálculo da carga térmica.
    pub metodo: MetodoCarga,
    /// Parâmetros do método RTS.
    pub rts: ParametrosRts,
    /// Transmitâncias (U) padrão das construções.
    pub materiais: Materiais,
    /// Fatores de correção da insolação nos vidros.
    pub vidro: FatoresVidro,
    /// Ângulo do norte na planta, em graus, medido a partir do eixo +Y da planta no sentido
    /// horário (0 = norte para cima da folha).
    pub norte_graus: f64,
    /// Perfil normativo do projeto (id de `hvac-norms`, ex.: `comercial`, `saude`).
    pub perfil_normativo: String,
    /// Nível de qualidade do ar externo da NBR 16401-3 (1, 2 ou 3).
    pub nivel_ar_externo: u8,
    /// Regras por tipo de uso, copiadas da biblioteca ao criar o projeto (editáveis).
    pub categorias: Vec<CategoriaUso>,
    /// Planta de fundo (DXF importado), se houver.
    pub planta: Option<Planta>,
    /// Ambientes, na ordem em que o usuário criou.
    pub ambientes: Vec<Ambiente>,
    /// Redes de dutos.
    pub redes: Vec<Rede>,
    /// Escadas de segurança pressurizadas.
    pub escadas: Vec<Escada>,
    /// Coifas de cozinha profissional.
    pub coifas: Vec<Coifa>,
    /// Regras de dreno e de frigorígena (editáveis).
    pub instalacao: RegrasInstalacao,
    /// Folhas de desenho: formato, escala, carimbo e camadas.
    pub folhas: ConfigFolhas,
    /// Simulação no EnergyPlus.
    pub simulacao: ConfigSimulacao,
    /// Próximo id livre (ambientes, aberturas, redes, trechos, terminais). Nunca volta para trás.
    pub proximo_id: u64,
}

impl Default for Projeto {
    fn default() -> Self {
        Projeto {
            versao_formato: VERSAO_FORMATO,
            obra: DadosObra::default(),
            clima: Clima::default(),
            metodo: MetodoCarga::Carrier,
            rts: ParametrosRts::default(),
            materiais: Materiais::default(),
            vidro: FatoresVidro::default(),
            norte_graus: 0.0,
            perfil_normativo: "comercial".into(),
            nivel_ar_externo: 1,
            categorias: Vec::new(),
            planta: None,
            ambientes: Vec::new(),
            redes: Vec::new(),
            escadas: Vec::new(),
            coifas: Vec::new(),
            instalacao: RegrasInstalacao::default(),
            folhas: ConfigFolhas::default(),
            simulacao: ConfigSimulacao::default(),
            proximo_id: 1,
        }
    }
}

impl Projeto {
    /// Reserva um id novo.
    pub fn novo_id(&mut self) -> u64 {
        let id = self.proximo_id.max(1);
        self.proximo_id = id + 1;
        id
    }

    /// O ambiente com este id.
    pub fn ambiente(&self, id: u64) -> Option<&Ambiente> {
        self.ambientes.iter().find(|a| a.id == id)
    }

    /// A categoria de uso com este id.
    pub fn categoria(&self, id: &str) -> Option<&CategoriaUso> {
        self.categorias.iter().find(|c| c.id == id)
    }

    /// A rede com este id, para alterar.
    pub fn rede_mut(&mut self, id: u64) -> Option<&mut Rede> {
        self.redes.iter_mut().find(|r| r.id == id)
    }

    /// O ambiente com este id, para alterar.
    pub fn ambiente_mut(&mut self, id: u64) -> Option<&mut Ambiente> {
        self.ambientes.iter_mut().find(|a| a.id == id)
    }
}

/// Dados da obra e do responsável técnico (vão para o carimbo e para o memorial).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct DadosObra {
    /// Nome da obra.
    pub obra: String,
    /// Cliente.
    pub cliente: String,
    /// Endereço.
    pub endereco: String,
    /// Cidade.
    pub cidade: String,
    /// UF.
    pub uf: String,
    /// Responsável técnico.
    pub responsavel: String,
    /// Registro no CREA.
    pub crea: String,
    /// Número da ART.
    pub art: String,
    /// Revisão atual ("R00", "R01"…).
    pub revisao: String,
}

/// Condições de projeto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Clima {
    /// Latitude das tabelas Carrier usadas (hoje só há "20S").
    pub latitude: String,
    /// Temperatura de bulbo seco externa (°C).
    pub tbs_ext: f64,
    /// Umidade relativa externa (%).
    pub ur_ext: f64,
    /// Temperatura de bulbo seco interna (°C).
    pub tbs_int: f64,
    /// Umidade relativa interna (%).
    pub ur_int: f64,
    /// Temperatura do ar insuflado (°C).
    pub tbs_insuflamento: f64,
    /// Umidade relativa do ar insuflado (%).
    pub ur_insuflamento: f64,
}

impl Default for Clima {
    /// Os valores da planilha de referência (Laboratório Veterinário).
    fn default() -> Self {
        Clima {
            latitude: "20S".into(),
            tbs_ext: 35.0,
            ur_ext: 35.0,
            tbs_int: 22.0,
            ur_int: 50.0,
            tbs_insuflamento: 11.0,
            ur_insuflamento: 55.0,
        }
    }
}

/// Método de cálculo da carga térmica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum MetodoCarga {
    /// Método Carrier (insolação e diferença de temperatura equivalente), como na planilha.
    Carrier,
    /// Radiant Time Series (ASHRAE): sol calculado, sol-ar, séries CTS e RTS.
    Rts,
}

/// Transmitâncias térmicas padrão, em kcal/h·m²·°C. Cada parede pode trocar a sua.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Materiais {
    /// Parede externa (concreto, na planilha).
    pub u_parede_externa: f64,
    /// Parede interna (tijolo, na planilha).
    pub u_parede_interna: f64,
    /// Vidro.
    pub u_vidro: f64,
    /// Piso (tijolo, na planilha).
    pub u_piso: f64,
    /// Teto (laje).
    pub u_teto: f64,
    /// Telhado.
    pub u_telhado: f64,
    /// Porta.
    pub u_porta: f64,
}

impl Default for Materiais {
    fn default() -> Self {
        Materiais {
            u_parede_externa: 1.51,
            u_parede_interna: 1.81,
            u_vidro: 4.5,
            u_piso: 1.81,
            u_teto: 1.37,
            u_telhado: 2.5,
            u_porta: 2.9,
        }
    }
}

/// Fatores que multiplicam a insolação através do vidro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct FatoresVidro {
    /// Proteção (persiana, película…).
    pub persiana: f64,
    /// Marco (caixilho metálico).
    pub marco: f64,
    /// Altitude.
    pub altitude: f64,
}

impl Default for FatoresVidro {
    fn default() -> Self {
        FatoresVidro {
            persiana: 0.28,
            marco: 1.17,
            altitude: 1.021,
        }
    }
}

/// A planta de fundo: as linhas do DXF, já em metros, para desenhar e atrair o cursor.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Planta {
    /// Nome do arquivo de origem (só para mostrar).
    pub arquivo: String,
    /// Segmentos `[x1, y1, x2, y2]` em metros.
    pub linhas: Vec<[f64; 4]>,
    /// Nome da camada (layer) de cada segmento, na mesma ordem de `linhas`.
    pub camadas: Vec<String>,
    /// Camadas escondidas pelo usuário.
    pub camadas_ocultas: Vec<String>,
}

/// Uma faixa da regra de dreno: até esta capacidade, este diâmetro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct FaixaDreno {
    /// Capacidade máxima da faixa (TR).
    pub ate_tr: f64,
    /// Diâmetro nominal do dreno ("3/4\"", "1\"").
    pub diametro: String,
}

/// Regras de dreno e de linha frigorígena que o projeto usa (editáveis e a conferir).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct RegrasInstalacao {
    /// Faixas de diâmetro do dreno por capacidade, da menor para a maior.
    pub dreno: Vec<FaixaDreno>,
    /// Inclinação mínima do dreno (%).
    pub inclinacao_dreno_pct: f64,
    /// As regras foram conferidas pelo responsável técnico?
    pub conferido: bool,
}

impl Default for RegrasInstalacao {
    /// Prática usual de instalação (a conferir com o manual do fabricante do equipamento).
    fn default() -> Self {
        let f = |ate_tr: f64, d: &str| FaixaDreno {
            ate_tr,
            diametro: d.into(),
        };
        RegrasInstalacao {
            dreno: vec![
                f(5.0, "3/4\""),
                f(20.0, "1\""),
                f(50.0, "1 1/4\""),
                f(1e9, "1 1/2\""),
            ],
            inclinacao_dreno_pct: 1.0,
            conferido: false,
        }
    }
}

/// O que a simulação no EnergyPlus precisa além do resto do projeto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct ConfigSimulacao {
    /// Arquivo climático (.epw) para a simulação anual. Vazio = só o dia de projeto.
    pub epw: String,
    /// Longitude (graus; oeste negativo).
    pub longitude_graus: f64,
    /// Fuso horário (horas em relação ao UTC).
    pub fuso_h: f64,
    /// Altitude do local (m).
    pub altitude_m: f64,
    /// A última simulação feita (vai para o memorial); vazia = nunca simulado.
    pub ultima: Vec<PicoSimulado>,
    /// Quando foi a última simulação (dd/mm/aaaa hh:mm).
    pub data_ultima: String,
}

/// O pico de uma zona na última simulação no EnergyPlus.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct PicoSimulado {
    /// Id do ambiente.
    pub ambiente: u64,
    /// Pico de resfriamento no dia de projeto (kcal/h).
    pub pico_kcal_h: f64,
    /// Hora do pico.
    pub hora: u32,
    /// Pico do programa na mesma ocasião (kcal/h), para a comparação.
    pub programa_kcal_h: f64,
    /// Energia de resfriamento no ano (kWh), quando houve arquivo climático.
    pub anual_kwh: Option<f64>,
}

impl Default for ConfigSimulacao {
    /// Juiz de Fora (MG): a base do escritório.
    fn default() -> Self {
        ConfigSimulacao {
            epw: String::new(),
            longitude_graus: -43.35,
            fuso_h: -3.0,
            altitude_m: 678.0,
            ultima: Vec::new(),
            data_ultima: String::new(),
        }
    }
}
