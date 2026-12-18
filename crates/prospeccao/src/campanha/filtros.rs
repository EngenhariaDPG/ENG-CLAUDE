//! Os filtros do público (setores, UFs, porte, contato…) e a contagem ao vivo no assistente.

use super::repositorio::PublicoDaReceita;
use crate::receita;
use eng_base::cnpj::capitalizar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{self, Db};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Padrão `true` dos filtros (serde).
fn sim() -> bool {
    true
}

/// Um setor resolvido para a consulta: CNAEs OU palavras no nome.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GrupoSetor {
    /// Os CNAEs do setor.
    pub cnaes: Vec<i32>,
    /// Palavras no nome da empresa.
    pub palavras: Vec<String>,
    /// Inclui as empresas com o CNAE como atividade secundária.
    pub secundarios: bool,
}

/// O público da campanha (ou do segmento) na base da Receita.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
pub struct Filtros {
    /// UFs (a base da Receita precisa delas importadas)
    #[serde(default)]
    pub ufs: Vec<String>,
    /// Setores cadastrados (Campanhas → Setores). É o jeito de definir o público.
    #[serde(default)]
    pub setores: Vec<i64>,
    /// Setores lidos do cadastro na hora da consulta (não é gravado).
    #[serde(skip)]
    pub grupos: Vec<GrupoSetor>,
    /// Códigos de município da Receita (vazio = todos das UFs).
    #[serde(default)]
    pub municipios: Vec<i32>,
    /// CNAEs (subclasses de 7 dígitos).
    #[serde(default)]
    pub cnaes: Vec<i32>,
    /// Também procura nos CNAEs secundários.
    #[serde(default)]
    pub incluir_secundarios: bool,
    /// Palavras no nome (razão social ou fantasia), ex.: "construtora".
    #[serde(default)]
    pub palavras: Option<String>,
    /// "01" ME, "03" EPP, "05" demais (vazio = todos).
    #[serde(default)]
    pub portes: Vec<String>,
    /// Idade mínima da empresa (anos desde a abertura)
    #[serde(default)]
    pub idade_min_anos: Option<i32>,
    /// Idade máxima da empresa.
    #[serde(default)]
    pub idade_max_anos: Option<i32>,
    /// Capital social mínimo.
    #[serde(default)]
    #[ts(type = "string | null")]
    pub capital_min: Option<Decimal>,
    /// "telefone", "celular", "email" ou "qualquer" (vazio = não exige).
    #[serde(default)]
    pub contato: Option<String>,
    /// Só a matriz (sem filiais)
    #[serde(default)]
    pub so_matriz: bool,
    /// Tira empresários individuais/MEI.
    #[serde(default)]
    pub excluir_individual: bool,
    /// Tira quem já está cadastrado como empresa no Eng.
    #[serde(default = "sim")]
    pub excluir_clientes: bool,
    /// Tira quem já está em outra campanha.
    #[serde(default = "sim")]
    pub excluir_outras_campanhas: bool,
    /// [F10-R05] Só as empresas que estão em uma destas bases públicas (vazio = não filtra): "sif", "rntrc",
    /// "cadastur", "cnes_equip" (com equipamento de engenharia) e "cno" (com obra ativa). [F27-R06] Também
    /// "pgfn", "semad", "ibama_ctf" e "inep_escolas" ([`BASES_DO_FILTRO`]).
    #[serde(default)]
    pub bases: Vec<String>,
    /// [F27-R06] Tira as empresas que estão em qualquer uma destas bases (ex.: "pgfn", quem tem dívida ativa).
    #[serde(default)]
    pub fora_das_bases: Vec<String>,
    /// [F10-R05] Mantém as empresas punidas (CEIS e CNEP em vigor); por padrão elas saem do público.
    #[serde(default)]
    pub manter_punidas: bool,
    /// [F23-R07] Só os condomínios edilícios (natureza jurídica 308-5 na Receita). Sozinho já define o público:
    /// dispensa o setor (o condomínio tem CNAE variado, e a natureza jurídica é que diz o que ele é).
    #[serde(default)]
    pub so_condominios: bool,
    /// [F25-R02] Capital social máximo.
    #[serde(default)]
    #[ts(type = "string | null")]
    pub capital_max: Option<Decimal>,
    /// [F25-R02] Mínimo de estabelecimentos da empresa na base (a matriz e as filiais das UFs importadas).
    #[serde(default)]
    pub estabelecimentos_min: Option<i32>,
    /// [F25-R02] Máximo de estabelecimentos.
    #[serde(default)]
    pub estabelecimentos_max: Option<i32>,
    /// [F25-R02] Naturezas jurídicas ([`NATUREZAS`]: "limitada", "sa", "individual"…); vazio = todas.
    #[serde(default)]
    pub naturezas: Vec<String>,
    /// [F25-R02] Bairros, separados por vírgula (qualquer um serve; sem acento e sem maiúsculas).
    #[serde(default)]
    pub bairros: Option<String>,
    /// [F25-R02] O começo do CEP (de 1 a 8 algarismos).
    #[serde(default)]
    pub cep_prefixo: Option<String>,
}

/// [F25-R02] Os grupos de natureza jurídica do filtro: o nome e as faixas de código da Receita (sem o traço).
pub const NATUREZAS: [(&str, &str, &[(i32, i32)]); 8] = [
    (
        "limitada",
        "Sociedade limitada",
        &[(2062, 2062), (2240, 2240)],
    ),
    ("sa", "Sociedade anônima", &[(2046, 2054)]),
    (
        "individual",
        "Empresário individual e EIRELI",
        &[(2135, 2135), (2305, 2313)],
    ),
    ("cooperativa", "Cooperativa", &[(2143, 2143), (2151, 2151)]),
    (
        "associacao",
        "Associação e fundação",
        &[(3069, 3069), (3999, 3999), (3220, 3220)],
    ),
    ("condominio", "Condomínio edilício", &[(3085, 3085)]),
    (
        "publica",
        "Órgão e empresa pública",
        &[(1000, 1999), (2011, 2038)],
    ),
    ("simples", "Sociedade simples", &[(2232, 2232)]),
];

/// [F23-R07] A natureza jurídica "condomínio edilício" (308-5) como a Receita grava, sem o traço.
pub const CONDOMINIO_EDILICIO: i32 = 3085;

/// [F10-R05] As bases do filtro "Está na base", na ordem da tela. [F27-R06] Com a PGFN, a Semad, o IBAMA e as
/// escolas; as mesmas servem para "Não está na base".
pub const BASES_DO_FILTRO: [&str; 9] = [
    "sif",
    "rntrc",
    "cadastur",
    "cnes_equip",
    "cno",
    "pgfn",
    "semad",
    "ibama_ctf",
    "inep_escolas",
];

impl Default for Filtros {
    fn default() -> Self {
        Filtros {
            ufs: Vec::new(),
            setores: Vec::new(),
            grupos: Vec::new(),
            municipios: Vec::new(),
            cnaes: Vec::new(),
            incluir_secundarios: false,
            palavras: None,
            portes: Vec::new(),
            idade_min_anos: None,
            idade_max_anos: None,
            capital_min: None,
            contato: None,
            so_matriz: false,
            excluir_individual: false,
            excluir_clientes: true,
            excluir_outras_campanhas: true,
            bases: Vec::new(),
            fora_das_bases: Vec::new(),
            manter_punidas: false,
            so_condominios: false,
            capital_max: None,
            estabelecimentos_min: None,
            estabelecimentos_max: None,
            naturezas: Vec::new(),
            bairros: None,
            cep_prefixo: None,
        }
    }
}

impl Filtros {
    /// UFs válidas, sem repetidos, portes e contato válidos; exige setor (ou CNAE/palavra).
    pub fn normalizar(self) -> Resultado<Filtros> {
        let f = self.conferir_campos()?;
        if f.setores.is_empty() && f.cnaes.is_empty() && f.palavras.is_none() && !f.so_condominios {
            return Err(Erro::validacao(
                "setores",
                "Escolha ao menos um setor cadastrado (Campanhas → Setores)",
            ));
        }
        Ok(f)
    }

    /// Confere os campos (UFs, portes, contato, bases e os filtros da fase 25), sem exigir o setor: a lista da base
    /// da Receita (F25-R03) aceita só as UFs.
    pub fn conferir_campos(mut self) -> Resultado<Filtros> {
        self.ufs = receita::validar_ufs(&self.ufs)?;
        self.cnaes.sort_unstable();
        self.cnaes.dedup();
        self.municipios.sort_unstable();
        self.municipios.dedup();
        self.palavras = db::opcional(&self.palavras);
        for p in &self.portes {
            if !["01", "03", "05"].contains(&p.as_str()) {
                return Err(Erro::validacao("portes", format!("Porte inválido: {p}")));
            }
        }
        if let Some(c) = &self.contato {
            if !["telefone", "celular", "email", "qualquer", ""].contains(&c.as_str()) {
                return Err(Erro::validacao(
                    "contato",
                    "Use telefone, celular, email ou qualquer",
                ));
            }
        }
        self.contato = self.contato.filter(|c| !c.is_empty());
        for (campo, lista) in [("bases", &mut self.bases), ("fora_das_bases", &mut self.fora_das_bases)] {
            if let Some(b) = lista.iter().find(|b| !BASES_DO_FILTRO.contains(&b.as_str())) {
                return Err(Erro::validacao(campo, format!("Base desconhecida: {b}")));
            }
            lista.sort_unstable();
            lista.dedup();
        }
        // [F27-R06] a mesma base nos dois lados não deixa ninguém
        if let Some(b) = self.bases.iter().find(|b| self.fora_das_bases.contains(b)) {
            return Err(Erro::validacao(
                "fora_das_bases",
                format!("A base {b} está em \"está na base\" e em \"não está na base\""),
            ));
        }
        self = self.conferir_fase25()?;
        self.setores.sort_unstable();
        self.setores.dedup();
        Ok(self)
    }

    /// [F25-R02] Confere os filtros novos: capital e estabelecimentos com o máximo maior que o mínimo, naturezas
    /// conhecidas, bairros limpos e o CEP só com algarismos.
    fn conferir_fase25(mut self) -> Resultado<Filtros> {
        if let (Some(min), Some(max)) = (self.capital_min, self.capital_max) {
            if max < min {
                return Err(Erro::validacao(
                    "capital_max",
                    "O capital máximo é menor que o mínimo",
                ));
            }
        }
        if let (Some(min), Some(max)) = (self.estabelecimentos_min, self.estabelecimentos_max) {
            if max < min {
                return Err(Erro::validacao(
                    "estabelecimentos_max",
                    "O máximo de estabelecimentos é menor que o mínimo",
                ));
            }
        }
        if let Some(n) = self
            .naturezas
            .iter()
            .find(|n| !NATUREZAS.iter().any(|(c, _, _)| c == n))
        {
            return Err(Erro::validacao(
                "naturezas",
                format!("Natureza jurídica desconhecida: {n}"),
            ));
        }
        self.naturezas.sort_unstable();
        self.naturezas.dedup();
        self.bairros = db::opcional(&self.bairros);
        let cep: String = self
            .cep_prefixo
            .as_deref()
            .unwrap_or("")
            .chars()
            .filter(char::is_ascii_digit)
            .collect();
        if cep.len() > 8 {
            return Err(Erro::validacao("cep_prefixo", "O CEP tem 8 algarismos"));
        }
        self.cep_prefixo = (!cep.is_empty()).then_some(cep);
        Ok(self)
    }

    /// Valida e lê os setores do cadastro. `exigir_setor`: campanhas e segmentos novos
    /// precisam de setor cadastrado (CNAEs soltos só nos filtros antigos).
    pub async fn preparar(self, db: &Db, exigir_setor: bool) -> Resultado<Filtros> {
        self.normalizar()?.ler_setores(db, exigir_setor).await
    }

    /// [F25-R03] Para a lista da base da Receita: confere os campos e lê os setores, sem exigir setor.
    pub async fn preparar_lista(self, db: &Db) -> Resultado<Filtros> {
        let f = self.conferir_campos()?;
        if f.ufs.is_empty() {
            return Err(Erro::validacao("ufs", "Escolha ao menos uma UF"));
        }
        f.ler_setores(db, false).await
    }

    /// Lê os setores do cadastro (os CNAEs e as palavras de cada um).
    async fn ler_setores(self, db: &Db, exigir_setor: bool) -> Resultado<Filtros> {
        let mut f = self;
        if f.setores.is_empty() {
            if exigir_setor && !f.so_condominios {
                return Err(Erro::validacao(
                    "setores",
                    "Escolha ao menos um setor cadastrado (Campanhas → Setores)",
                ));
            }
            f.grupos = vec![];
            return Ok(f);
        }
        let mut grupos = Vec::new();
        for id in &f.setores {
            let s = eng_base::cadastros::setor(db, *id)
                .await
                .map_err(|_| Erro::validacao("setores", format!("O setor {id} não existe mais")))?;
            if s.s.arquivado_em.is_some() {
                return Err(Erro::validacao(
                    "setores",
                    format!("O setor \"{}\" está arquivado", s.s.nome),
                ));
            }
            grupos.push(GrupoSetor {
                cnaes: s.cnaes.iter().map(|c| c.codigo).collect(),
                palavras: s.lista_palavras(),
                secundarios: s.s.incluir_secundarios,
            });
        }
        // com setor, os CNAEs e as palavras vêm do cadastro
        f.cnaes.clear();
        f.palavras = None;
        f.incluir_secundarios = false;
        f.grupos = grupos;
        Ok(f)
    }
}

/// As UFs dos filtros precisam estar importadas da Receita.
pub async fn verificar_ufs_importadas(db: &Db, ufs: &[String]) -> Resultado<()> {
    let importadas: Vec<String> = receita::importadas(db)
        .await?
        .into_iter()
        .map(|i| i.uf)
        .collect();
    let faltam: Vec<&String> = ufs.iter().filter(|u| !importadas.contains(u)).collect();
    if !faltam.is_empty() {
        return Err(Erro::Regra(format!(
            "A base da Receita ainda não tem {}. Importe em Configurações → Base da Receita (ou no próprio assistente da campanha).",
            faltam.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
        )));
    }
    Ok(())
}

/// Quantas empresas os filtros encontram, com a amostra.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(rename = "ContagemCampanha")]
pub struct Contagem {
    /// Empresas encontradas.
    pub total: i64,
    /// Com telefone.
    pub com_telefone: i64,
    /// Com celular.
    pub com_celular: i64,
    /// Com e-mail.
    pub com_email: i64,
    /// Amostra para a tela.
    pub amostra: Vec<EmpresaDaAmostra>,
    /// UFs dos filtros que ainda não foram importadas.
    pub ufs_faltando: Vec<String>,
}

/// Uma das primeiras empresas que a campanha abordaria (amostra da contagem).
#[derive(Debug, Clone, Serialize, TS)]
pub struct EmpresaDaAmostra {
    /// CNPJ (só dígitos)
    pub cnpj: String,
    /// nome fantasia, ou a razão social
    pub nome: String,
    /// município
    pub cidade: Option<String>,
    /// UF
    pub uf: String,
    /// atividade principal
    pub cnae: Option<String>,
    /// prioridade calculada (maior aborda antes)
    pub prioridade: i64,
}

/// Conta (ao vivo, no assistente) quantas empresas os filtros encontram.
pub async fn contar(db: &Db, f: Filtros) -> Resultado<Contagem> {
    let f = f.preparar(db, false).await?;
    let importadas: Vec<String> = receita::importadas(db)
        .await?
        .into_iter()
        .map(|i| i.uf)
        .collect();
    let faltando: Vec<String> = f
        .ufs
        .iter()
        .filter(|u| !importadas.contains(u))
        .cloned()
        .collect();
    let (total, tel, cel, email) = PublicoDaReceita::contar(db, &f).await?;
    let amostra = PublicoDaReceita::amostra(db, &f).await?;
    let num = |d: Decimal| i64::try_from(d).unwrap_or(0);
    Ok(Contagem {
        total,
        com_telefone: num(tel),
        com_celular: num(cel),
        com_email: num(email),
        amostra: amostra
            .into_iter()
            .map(
                |(cnpj, razao, fantasia, cidade, uf, cnae, prioridade)| EmpresaDaAmostra {
                    nome: capitalizar(
                        fantasia
                            .as_deref()
                            .filter(|f| !f.is_empty())
                            .unwrap_or(&razao),
                    ),
                    cnpj,
                    cidade,
                    uf,
                    cnae,
                    prioridade,
                },
            )
            .collect(),
        ufs_faltando: faltando,
    })
}
