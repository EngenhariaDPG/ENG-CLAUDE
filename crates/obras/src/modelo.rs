//! O que o JF Obras guarda e mostra: a configuração (cidades, situações, ponto de saída), a obra com as
//! marcações do Denys (visita, interesse, descarte) e as rotas. Os tipos vão para a tela pelo ts-rs
//! (`app/src/obras/gerado/api.ts`).

use chrono::{NaiveDate, NaiveDateTime};
use eng_cno::Situacao;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Progresso;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Uma cidade escolhida para trazer as obras.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct Cidade {
    /// O nome, como o Denys escreveu ("Juiz de Fora").
    pub cidade: String,
    /// A UF ("MG").
    pub uf: String,
}

/// O ponto de onde as rotas saem (o escritório, a casa).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct Partida {
    /// O nome ("Escritório").
    pub nome: String,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
}

/// A configuração: quais obras trazer da base e de onde as rotas saem.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct Config {
    /// As cidades (até 30).
    pub cidades: Vec<Cidade>,
    /// As situações que entram (ativa, paralisada…).
    pub situacoes: Vec<Situacao>,
    /// Só as obras que começaram desde esta data (vazio = todas).
    #[ts(optional = nullable)]
    pub inicio_desde: Option<NaiveDate>,
    /// De onde as rotas saem (vazio = da primeira obra).
    #[ts(optional = nullable)]
    pub partida: Option<Partida>,
    /// O código de compartilhamento da pasta pública da Receita (o mesmo da base do CNPJ).
    pub token: String,
    /// As faixas de tamanho pela área (m²), da menor para a maior; a última não tem limite.
    #[serde(default = "faixas_padrao")]
    pub faixas: Vec<Faixa>,
}

/// Uma faixa de tamanho da obra pela área ("Pequena", até 500 m²).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct Faixa {
    /// O nome ("Pequena", "Média", "Grande").
    pub nome: String,
    /// Até quantos m² (vazio = sem limite: a última faixa).
    #[ts(optional = nullable)]
    pub ate: Option<f64>,
}

/// As faixas de quem ainda não mudou: pequena até 500 m², média até 2.000 m², grande acima.
pub fn faixas_padrao() -> Vec<Faixa> {
    vec![
        Faixa {
            nome: "Pequena".into(),
            ate: Some(500.0),
        },
        Faixa {
            nome: "Média".into(),
            ate: Some(2000.0),
        },
        Faixa {
            nome: "Grande".into(),
            ate: None,
        },
    ]
}

/// Confere as faixas: de 1 a 8, nome de 1 a 30 letras, limites positivos e crescentes, só a última sem limite.
fn conferir_faixas(faixas: Vec<Faixa>) -> Resultado<Vec<Faixa>> {
    let mut l: Vec<Faixa> = faixas
        .into_iter()
        .map(|f| Faixa {
            nome: f.nome.trim().to_string(),
            ate: f.ate,
        })
        .collect();
    if l.is_empty() || l.len() > 8 {
        return Err(Erro::validacao("faixas", "De 1 a 8 faixas de tamanho"));
    }
    if let Some(ultima) = l.last_mut() {
        ultima.ate = None;
    }
    let mut anterior = 0.0;
    for (i, f) in l.iter().enumerate() {
        let n = f.nome.chars().count();
        if !(1..=30).contains(&n) {
            return Err(Erro::validacao(
                "faixas",
                "Cada faixa precisa de um nome (até 30 letras)",
            ));
        }
        match f.ate {
            Some(a) if a > anterior && a.is_finite() => anterior = a,
            None if i == l.len() - 1 => {}
            _ => {
                return Err(Erro::validacao(
                    "faixas",
                    "Os limites das faixas sobem de uma para a outra (em m²)",
                ))
            }
        }
    }
    Ok(l)
}

impl Default for Config {
    fn default() -> Self {
        Config {
            cidades: vec![],
            situacoes: vec![Situacao::Ativa],
            inicio_desde: None,
            partida: None,
            token: "gn672Ad4CF8N6TK".into(),
            faixas: faixas_padrao(),
        }
    }
}

impl Config {
    /// Confere e arruma: UF com 2 letras, cidade com 2 letras ou mais, sem repetir, até 30; ao menos uma
    /// situação; o ponto de saída dentro do Brasil.
    pub fn conferir(mut self) -> Resultado<Config> {
        let mut cidades: Vec<Cidade> = Vec::new();
        for c in self.cidades {
            let (cidade, uf) = (c.cidade.trim().to_string(), c.uf.trim().to_uppercase());
            if cidade.chars().count() < 2
                || uf.len() != 2
                || !uf.chars().all(|x| x.is_ascii_alphabetic())
            {
                return Err(Erro::validacao(
                    "cidades",
                    "Cidade com o nome e a UF (ex.: Juiz de Fora, MG)",
                ));
            }
            let chave = (eng_cno::ler::normalizar(&cidade), uf.clone());
            if !cidades
                .iter()
                .any(|x| (eng_cno::ler::normalizar(&x.cidade), x.uf.clone()) == chave)
            {
                cidades.push(Cidade { cidade, uf });
            }
        }
        if cidades.len() > 30 {
            return Err(Erro::validacao("cidades", "Até 30 cidades"));
        }
        if self.situacoes.is_empty() {
            return Err(Erro::validacao(
                "situacoes",
                "Escolha ao menos uma situação",
            ));
        }
        if let Some(p) = &self.partida {
            let no_brasil = (-34.0..=6.0).contains(&p.lat) && (-74.0..=-28.0).contains(&p.lon);
            if !no_brasil || p.nome.trim().is_empty() {
                return Err(Erro::validacao(
                    "partida",
                    "O ponto de saída precisa de nome e ficar no Brasil",
                ));
            }
        }
        if self.token.trim().is_empty() {
            self.token = Config::default().token;
        }
        self.cidades = cidades;
        self.faixas = conferir_faixas(self.faixas)?;
        Ok(self)
    }
}

/// O que o Denys decidiu sobre a obra.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Interesse {
    /// Tem interesse (vale voltar, mandar proposta).
    Interesse,
    /// Não interessa (o motivo fica guardado).
    Descartada,
}

impl Interesse {
    /// Como o banco guarda.
    pub fn codigo(self) -> &'static str {
        match self {
            Interesse::Interesse => "interesse",
            Interesse::Descartada => "descartada",
        }
    }

    /// Do banco.
    pub fn do_codigo(c: &str) -> Option<Interesse> {
        match c {
            "interesse" => Some(Interesse::Interesse),
            "descartada" => Some(Interesse::Descartada),
            _ => None,
        }
    }
}

/// As marcações de uma obra (a visita e o interesse).
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, PartialEq)]
pub struct Marcacao {
    /// Já foi visitada.
    pub visitada: bool,
    /// Quando foi a visita.
    #[ts(optional = nullable)]
    pub data_visita: Option<NaiveDate>,
    /// O que o Denys viu ou combinou.
    #[ts(optional = nullable)]
    pub anotacao: Option<String>,
    /// Interesse ou descarte (vazio = ainda não decidiu).
    #[ts(optional = nullable)]
    pub interesse: Option<Interesse>,
    /// Por que descartou.
    #[ts(optional = nullable)]
    pub motivo: Option<String>,
}

impl Marcacao {
    /// Confere: anotação e motivo com até 2.000 letras; a data da visita não pode ser no futuro; marcar a data
    /// marca a visita.
    pub fn conferir(mut self, hoje: NaiveDate) -> Resultado<Marcacao> {
        let limpar = |t: Option<String>| t.map(|x| x.trim().to_string()).filter(|x| !x.is_empty());
        self.anotacao = limpar(self.anotacao);
        self.motivo = limpar(self.motivo);
        for (campo, t) in [("anotacao", &self.anotacao), ("motivo", &self.motivo)] {
            if t.as_ref().is_some_and(|x| x.chars().count() > 2000) {
                return Err(Erro::validacao(campo, "Até 2.000 letras"));
            }
        }
        if self.data_visita.is_some_and(|d| d > hoje) {
            return Err(Erro::validacao(
                "data_visita",
                "A visita não pode ser no futuro",
            ));
        }
        if self.data_visita.is_some() {
            self.visitada = true;
        }
        if self.visitada && self.data_visita.is_none() {
            self.data_visita = Some(hoje);
        }
        if self.interesse != Some(Interesse::Descartada) {
            self.motivo = None;
        }
        Ok(self)
    }
}

/// Uma obra como a tela mostra: os dados do CNO, o ponto no mapa e as marcações.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct Obra {
    /// O número do CNO (12 algarismos).
    pub cno: String,
    /// O nome da obra.
    #[ts(optional = nullable)]
    pub nome: Option<String>,
    /// A situação no CNO.
    pub situacao: Situacao,
    /// O início da obra.
    #[ts(optional = nullable)]
    pub data_inicio: Option<NaiveDate>,
    /// O CNPJ do responsável (vazio quando é pessoa física).
    #[ts(optional = nullable)]
    pub cnpj: Option<String>,
    /// O nome do responsável (a construtora, a incorporadora).
    #[ts(optional = nullable)]
    pub empresa: Option<String>,
    /// O papel do responsável ("Construtora", "Dono da obra").
    pub qualificacao: String,
    /// O município.
    #[ts(optional = nullable)]
    pub municipio: Option<String>,
    /// A UF.
    #[ts(optional = nullable)]
    pub uf: Option<String>,
    /// O CEP.
    #[ts(optional = nullable)]
    pub cep: Option<String>,
    /// O endereço numa linha.
    #[ts(optional = nullable)]
    pub endereco: Option<String>,
    /// A área total.
    #[ts(optional = nullable)]
    pub area: Option<f64>,
    /// A unidade da área.
    #[ts(optional = nullable)]
    pub unidade: Option<String>,
    /// Os CNAEs da obra (7 algarismos).
    pub cnaes: Vec<String>,
    /// Latitude (vazio = ainda sem ponto).
    #[ts(optional = nullable)]
    pub lat: Option<f64>,
    /// Longitude.
    #[ts(optional = nullable)]
    pub lon: Option<f64>,
    /// O ponto é o centro da cidade (o endereço não foi achado ou ainda não foi procurado).
    pub aproximado: bool,
    /// Apareceu na última atualização.
    pub nova: bool,
    /// Não veio na última atualização (mudou de situação ou de cidade); as marcações ficam.
    pub sumiu: bool,
    /// As marcações do Denys.
    pub marcacao: Marcacao,
}

/// O filtro da lista.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Filtro {
    /// Todas as obras (menos as que sumiram).
    #[default]
    Todas,
    /// Só as que apareceram na última atualização.
    Novas,
    /// As que ainda não foram visitadas.
    NaoVisitadas,
    /// As visitadas.
    Visitadas,
    /// As com interesse.
    Interesse,
    /// As descartadas.
    Descartadas,
    /// As que sumiram da base.
    Sumidas,
}

/// A ordem da lista.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Ordem {
    /// As que apareceram por último primeiro (o padrão).
    #[default]
    Novas,
    /// A maior área primeiro (as sem área no fim).
    MaiorArea,
    /// A menor área primeiro (as sem área no fim).
    MenorArea,
    /// O início mais recente primeiro.
    Inicio,
    /// Pelo nome da construtora.
    Construtora,
    /// As de pessoa jurídica primeiro (depois as mais novas).
    JuridicaPrimeiro,
    /// As de pessoa física primeiro (depois as mais novas).
    FisicaPrimeiro,
}

/// Quem é o responsável pela obra: pessoa jurídica (o CNO traz o CNPJ) ou física (o CNO não traz o CPF).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Pessoa {
    /// Construtora, incorporadora, empresa (tem CNPJ).
    Juridica,
    /// Dono da obra pessoa física (casa, reforma).
    Fisica,
}

impl Pessoa {
    /// A condição SQL (sobre a coluna `o.cnpj`).
    pub fn condicao(p: Option<Pessoa>) -> &'static str {
        match p {
            Some(Pessoa::Juridica) => " AND o.cnpj IS NOT NULL",
            Some(Pessoa::Fisica) => " AND o.cnpj IS NULL",
            None => "",
        }
    }
}

/// O recorte por área: acima de `acima_de` m² e até `ate` m² (vazio = sem limite). Com algum limite, as obras sem a
/// área no CNO ficam de fora.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, TS, PartialEq)]
pub struct RecorteArea {
    /// Mais que tantos m².
    #[serde(default)]
    #[ts(optional = nullable)]
    pub acima_de: Option<f64>,
    /// Até tantos m².
    #[serde(default)]
    #[ts(optional = nullable)]
    pub ate: Option<f64>,
}

impl RecorteArea {
    /// A condição SQL (sobre a coluna `o.area`); os números entram como texto já conferido (são `f64`).
    pub fn condicao(&self) -> String {
        let mut c = String::new();
        if let Some(a) = self.acima_de.filter(|x| x.is_finite()) {
            c.push_str(&format!(" AND o.area > {a}"));
        }
        if let Some(a) = self.ate.filter(|x| x.is_finite()) {
            c.push_str(&format!(" AND o.area <= {a}"));
        }
        c
    }
}

/// Uma rota salva: o nome e as obras na ordem da visita.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct Rota {
    /// O id (0 = nova).
    pub id: i64,
    /// O nome ("Terça, zona norte").
    pub nome: String,
    /// Os números do CNO, na ordem.
    pub obras: Vec<String>,
    /// Quando foi criada.
    #[ts(optional = nullable)]
    pub criada_em: Option<NaiveDateTime>,
}

impl Rota {
    /// Confere: nome com 2 a 80 letras; de 1 a 60 obras, sem repetir.
    pub fn conferir(mut self) -> Resultado<Rota> {
        self.nome = self.nome.trim().to_string();
        let n = self.nome.chars().count();
        if !(2..=80).contains(&n) {
            return Err(Erro::validacao(
                "nome",
                "O nome da rota tem de 2 a 80 letras",
            ));
        }
        let mut vistas = std::collections::HashSet::new();
        self.obras.retain(|c| vistas.insert(c.clone()));
        if self.obras.is_empty() || self.obras.len() > 60 {
            return Err(Erro::validacao("obras", "A rota tem de 1 a 60 obras"));
        }
        Ok(self)
    }
}

/// Um trecho da rota para abrir no Google Maps (o Maps aceita até 10 paradas por vez).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct Trecho {
    /// "Obras 1 a 9".
    pub rotulo: String,
    /// O endereço do Google Maps.
    pub url: String,
}

/// A rota pronta para a tela: as obras na ordem, a distância em linha reta e os trechos do Maps.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct RotaPronta {
    /// A rota salva.
    pub rota: Rota,
    /// As obras, na ordem (a que sumiu da base fica de fora).
    pub paradas: Vec<Obra>,
    /// A soma das distâncias em linha reta, em km (a estrada é mais longa).
    pub km_linha_reta: f64,
    /// Os trechos para o Google Maps.
    pub trechos: Vec<Trecho>,
}

/// Como está a base: a última atualização, quantas obras e o trabalho em andamento.
#[derive(Debug, Clone, Serialize, TS)]
pub struct EstadoBase {
    /// Quando foi a última atualização boa.
    #[ts(optional = nullable)]
    pub atualizado_em: Option<NaiveDateTime>,
    /// Quantas obras estão guardadas (sem as que sumiram).
    pub obras: i64,
    /// Quantas estão no centro da cidade (sem o ponto do endereço).
    pub aproximadas: i64,
    /// Quantas ainda não tiveram o endereço procurado no mapa (a internet caiu, a atualização parou no meio).
    pub por_procurar: i64,
    /// A atualização em andamento (ou a última).
    pub tarefa: Progresso,
    /// Onde ficam os dados (a pasta ao lado do programa).
    pub pasta: String,
}
