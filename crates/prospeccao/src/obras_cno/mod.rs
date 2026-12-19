//! Obras do Cadastro Nacional de Obras (CNO) para prospectar (fase 9, F9-R03 e F9-R04).
//!
//! A atualização roda em segundo plano: baixa o `cno.zip` aberto da Receita (o crate `eng-cno`; a cópia do
//! computador serve se a Receita não mudou o arquivo), lê só as obras das cidades escolhidas, nas situações
//! escolhidas e com o início recente, e guarda com o responsável (a construtora), o endereço, a área e os CNAEs.
//! A obra que aparece pela primeira vez é "nova". O que o Denys decidiu nunca é desfeito: "Tenho interesse" vira
//! oportunidade (origem "Obra nova (CNO)", a empresa achada pelo CNPJ ou cadastrada agora) e "Descartar" guarda
//! o motivo. A lista mostra o telefone e o e-mail do responsável quando a base da Receita (CNPJ) tem a empresa.
//! No molde dos editais abertos (`crate::editais`).

pub mod faixas;
pub mod repositorio;
#[cfg(test)]
mod testes;

use chrono::{NaiveDate, NaiveDateTime};
use eng_cno::{ObraCno, Situacao};
use eng_crm::crm::{self, DadosOportunidade, OrigemComercial};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::{Progresso, Trabalho};
use eng_plataforma::tempo::data_br;
use eng_sistema::db::{self, auditar, Db};
use eng_sistema::parametros;
use repositorio::ObrasCno;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use ts_rs::TS;

/// Onde a configuração fica guardada (parâmetros do banco).
const CHAVE_CONFIG: &str = "obras_cno_config";
/// Quando foi a última atualização boa e a versão do arquivo.
const CHAVE_ATUALIZADO: &str = "obras_cno_atualizado_em";
const CHAVE_VERSAO: &str = "obras_cno_versao";
/// Quando o Denys abriu a lista pela última vez (o Hoje conta as novas depois disso).
const CHAVE_VISTA: &str = "obras_cno_vista_em";

/// Uma cidade escolhida.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct CidadeCno {
    /// A UF.
    pub uf: String,
    /// O nome do município, como o Denys escreve ("Juiz de Fora"); a comparação é sem acento e sem maiúsculas.
    pub nome: String,
}

/// O que guardar do CNO.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[serde(default)]
pub struct ConfigObrasCno {
    /// As cidades (até 30).
    pub cidades: Vec<CidadeCno>,
    /// As situações (padrão: só as ativas).
    pub situacoes: Vec<Situacao>,
    /// Só as obras que começaram nos últimos tantos meses (0 = todas, o padrão desde a fase 30).
    pub meses: i64,
    /// [F25-R01] As faixas de tamanho pela área (m²), da menor para a maior; a última não tem limite.
    pub faixas: Vec<faixas::FaixaArea>,
}

impl Default for ConfigObrasCno {
    fn default() -> Self {
        ConfigObrasCno {
            cidades: vec![],
            situacoes: vec![Situacao::Ativa],
            // [F30-R01] qualquer início, como no JF Obras (antes: 24 meses; a migração 0033 trocou o gravado)
            meses: 0,
            faixas: faixas::faixas_padrao(),
        }
    }
}

impl ConfigObrasCno {
    /// Confere: UFs válidas, nomes com 2 letras ou mais, sem repetir, até 30 cidades; ao menos uma situação.
    pub fn conferir(mut self) -> Resultado<Self> {
        let mut vistas = HashSet::new();
        let mut cidades = Vec::new();
        for c in self.cidades {
            let uf = c.uf.trim().to_uppercase();
            if crate::receita::validar_ufs(std::slice::from_ref(&uf))?.is_empty()
                || c.nome.trim().chars().count() < 2
            {
                return Err(Erro::validacao(
                    "cidades",
                    "Escolha a UF e escreva o nome da cidade",
                ));
            }
            if vistas.insert((uf.clone(), eng_cno::ler::normalizar(&c.nome))) {
                cidades.push(CidadeCno {
                    uf,
                    nome: c.nome.trim().to_string(),
                });
            }
        }
        if cidades.len() > 30 {
            return Err(Erro::validacao("cidades", "Até 30 cidades"));
        }
        self.cidades = cidades;
        self.situacoes.sort_by_key(|s| situacao_texto(*s));
        self.situacoes.dedup();
        if self.situacoes.is_empty() {
            return Err(Erro::validacao(
                "situacoes",
                "Escolha ao menos uma situação",
            ));
        }
        self.meses = self.meses.clamp(0, 240);
        self.faixas = faixas::conferir_faixas(self.faixas)?;
        Ok(self)
    }
}

/// A situação como o banco guarda ("ativa", "paralisada"…).
pub fn situacao_texto(s: Situacao) -> &'static str {
    match s {
        Situacao::Ativa => "ativa",
        Situacao::Suspensa => "suspensa",
        Situacao::Paralisada => "paralisada",
        Situacao::Encerrada => "encerrada",
        Situacao::Nula => "nula",
        Situacao::Outra => "outra",
    }
}

/// A configuração gravada (ou a padrão).
pub async fn config(db: &Db) -> Resultado<ConfigObrasCno> {
    Ok(parametros::ler(db, CHAVE_CONFIG)
        .await?
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default())
}

/// Grava a configuração.
pub async fn salvar_config(db: &Db, c: ConfigObrasCno) -> Resultado<ConfigObrasCno> {
    let c = c.conferir()?;
    parametros::gravar(
        db,
        CHAVE_CONFIG,
        &serde_json::to_string(&c).map_err(|e| Erro::Io(e.to_string()))?,
    )
    .await?;
    Ok(c)
}

/// Uma obra na lista, com o contato do responsável (da base da Receita) e a empresa já cadastrada.
#[derive(Debug, Clone, Serialize, TS, PartialEq, sqlx::FromRow)]
pub struct ObraNaLista {
    /// O número do CNO (12 algarismos).
    pub cno: String,
    /// O nome da obra.
    #[ts(optional = nullable)]
    pub nome: Option<String>,
    /// ativa, suspensa, paralisada, encerrada, nula ou outra.
    pub situacao: String,
    /// Desde quando está nesta situação.
    #[ts(optional = nullable)]
    pub situacao_data: Option<NaiveDate>,
    /// O início da obra.
    #[ts(optional = nullable)]
    pub inicio: Option<NaiveDate>,
    /// O CNPJ do responsável (vazio quando é pessoa física).
    #[ts(optional = nullable)]
    pub cnpj_responsavel: Option<String>,
    /// A qualificação do responsável (código da Receita).
    #[ts(optional = nullable)]
    pub qualificacao: Option<String>,
    /// O nome empresarial do responsável.
    #[ts(optional = nullable)]
    pub nome_empresarial: Option<String>,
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
    /// Os CNAEs da obra.
    #[ts(type = "string[]")]
    pub cnaes: Json<Vec<String>>,
    /// nova, interesse ou descartada.
    pub marcacao: String,
    /// A oportunidade criada pelo interesse.
    #[ts(optional = nullable)]
    pub oportunidade_id: Option<i64>,
    /// O motivo do descarte.
    #[ts(optional = nullable)]
    pub motivo: Option<String>,
    /// Quando o Eng CRM viu a obra pela primeira vez.
    pub encontrada_em: NaiveDateTime,
    /// Sumiu do arquivo da Receita na última atualização.
    pub fora_do_arquivo: bool,
    /// O telefone do responsável na base da Receita (CNPJ).
    #[ts(optional = nullable)]
    pub telefone1: Option<String>,
    /// O segundo telefone.
    #[ts(optional = nullable)]
    pub telefone2: Option<String>,
    /// O e-mail do responsável na base da Receita.
    #[ts(optional = nullable)]
    pub email: Option<String>,
    /// A empresa do responsável, se já está cadastrada no Eng CRM.
    #[ts(optional = nullable)]
    pub empresa_id: Option<i64>,
}

/// O filtro da lista.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[serde(default)]
#[ts(optional_fields = nullable)]
pub struct FiltroObrasCno {
    /// nova, interesse ou descartada (vazio = todas).
    pub marcacao: Option<String>,
    /// Um texto no nome, no responsável, no endereço, na cidade ou no número.
    pub texto: Option<String>,
    /// [F25-R01] Mais que tantos m² (vazio = sem limite; com limite, a obra sem área sai).
    pub acima_de: Option<f64>,
    /// [F25-R01] Até tantos m².
    pub ate: Option<f64>,
    /// [F25-R01] "juridica" (com CNPJ no CNO) ou "fisica" (sem); vazio = as duas.
    pub pessoa: Option<String>,
    /// [F25-R01] "novas", "maior_area", "menor_area", "inicio" (padrão), "responsavel", "juridica_primeiro" ou
    /// "fisica_primeiro".
    pub ordem: Option<String>,
    /// [F30-R02] A página da lista (a primeira é 1; vazio = 1).
    pub pagina: Option<i64>,
}

/// [F30-R02] Obras por página na lista.
pub const POR_PAGINA: i64 = 200;

/// A tela: a configuração, a atualização e a lista.
#[derive(Debug, Clone, Serialize, TS)]
pub struct PainelObrasCno {
    /// O que guardar.
    pub config: ConfigObrasCno,
    /// O andamento da atualização (enquanto roda) ou o resultado da última.
    pub progresso: Progresso,
    /// A última atualização que deu certo.
    #[ts(optional = nullable)]
    pub atualizado_em: Option<String>,
    /// Quantas em cada aba.
    pub novas: i64,
    /// Com interesse.
    pub interesse: i64,
    /// Descartadas.
    pub descartadas: i64,
    /// [F30-R01] Todas as obras guardadas (a aba "Todas").
    pub todas: i64,
    /// [F30-R02] Quantas obras o filtro acha (todas as páginas).
    pub total: i64,
    /// [F30-R02] A página mostrada (a primeira é 1).
    pub pagina: i64,
    /// [F30-R02] Obras por página.
    pub por_pagina: i64,
    /// As obras da página.
    pub obras: Vec<ObraNaLista>,
}

/// O trabalho da atualização (uma por vez).
static TRABALHO: LazyLock<Trabalho> = LazyLock::new(Trabalho::default);

/// O painel (e anota que o Denys viu a lista: o Hoje só conta as novas depois disto).
pub async fn painel(db: &Db, f: &FiltroObrasCno) -> Resultado<PainelObrasCno> {
    let contagem: HashMap<String, i64> = ObrasCno::contagem(db).await?.into_iter().collect();
    parametros::gravar(db, CHAVE_VISTA, &momento(eng_plataforma::tempo::agora())).await?;
    // [F30-R02] a página pedida (a primeira é 1), POR_PAGINA obras por vez, e o total do filtro
    let pagina = f.pagina.unwrap_or(1).max(1);
    let obras = ObrasCno::listar(db, f, POR_PAGINA, (pagina - 1) * POR_PAGINA).await?;
    Ok(PainelObrasCno {
        config: config(db).await?,
        progresso: TRABALHO.ver(),
        atualizado_em: parametros::ler(db, CHAVE_ATUALIZADO).await?,
        novas: contagem.get("nova").copied().unwrap_or(0),
        interesse: contagem.get("interesse").copied().unwrap_or(0),
        descartadas: contagem.get("descartada").copied().unwrap_or(0),
        todas: contagem.values().sum(),
        total: ObrasCno::contar(db, f).await?,
        pagina,
        por_pagina: POR_PAGINA,
        obras,
    })
}

/// O momento gravado nos parâmetros (ISO, com o "T": a tela e o `parse` leem igual).
fn momento(t: NaiveDateTime) -> String {
    t.format("%Y-%m-%dT%H:%M:%S%.3f").to_string()
}

/// Quantas obras novas chegaram desde a última vez que o Denys abriu a lista (F9-R04 passo 6, o Hoje).
pub async fn novas_para_ver(db: &Db) -> Resultado<i64> {
    let vista = parametros::ler(db, CHAVE_VISTA)
        .await?
        .and_then(|t| t.parse::<NaiveDateTime>().ok());
    ObrasCno::novas_desde(db, vista).await
}

/// O resultado de uma atualização.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ResultadoAtualizacao {
    /// Quantas linhas o arquivo da Receita tem.
    pub lidas: u64,
    /// Quantas obras das cidades escolhidas foram guardadas.
    pub guardadas: u64,
    /// Quantas são novas.
    pub novas: u64,
    /// Quantas sumiram do arquivo.
    pub sumidas: u64,
}

/// Atualiza agora (F9-R03): baixa (ou reaproveita) o arquivo, lê as cidades escolhidas e guarda.
/// `token`: o código de compartilhamento da pasta da Receita (`ConfigReceita.token`).
pub async fn atualizar(db: &Db, token: &str, t: &Trabalho) -> Resultado<ResultadoAtualizacao> {
    let cfg = config(db).await?;
    if cfg.cidades.is_empty() {
        return Err(Erro::Regra("Escolha as cidades antes de atualizar".into()));
    }
    let comeco = eng_plataforma::tempo::agora();
    t.etapa(
        "Baixando o Cadastro Nacional de Obras da Receita",
        0,
        "bytes",
    );
    let t2 = t.clone();
    let progresso = move |feito: u64, total: u64| {
        if t2.ver().total != total {
            t2.etapa(
                "Baixando o Cadastro Nacional de Obras da Receita",
                total,
                "bytes",
            );
        }
        t2.avancar(feito);
    };
    let t3 = t.clone();
    let b = eng_cno::baixar(
        &eng_cno::url(token),
        &eng_cno::pasta_compartilhada(),
        &progresso,
        &move || t3.cancelado(),
    )
    .await?;
    t.etapa("Lendo o cadastro (milhões de obras)", 0, "linhas");
    let (lidas, obras) = ler(b.caminho.clone(), &cfg, t).await?;
    t.etapa(
        "Guardando as obras das cidades escolhidas",
        obras.len() as u64,
        "obras",
    );
    let mut novas = 0;
    for lote in obras.chunks(500) {
        novas += ObrasCno::gravar(db, lote).await?;
        t.somar(lote.len() as u64);
    }
    let cidades: Vec<(String, String)> = cfg
        .cidades
        .iter()
        .map(|c| (c.uf.clone(), eng_cno::ler::normalizar(&c.nome)))
        .collect();
    let sumidas = ObrasCno::marcar_sumidas(db, &cidades, comeco).await?;
    parametros::gravar(db, CHAVE_ATUALIZADO, &momento(comeco)).await?;
    parametros::gravar(db, CHAVE_VERSAO, b.versao.as_deref().unwrap_or("")).await?;
    let r = ResultadoAtualizacao {
        lidas,
        guardadas: obras.len() as u64,
        novas,
        sumidas,
    };
    let mut tx = db.begin().await?;
    auditar(&mut tx, "obra_cno", 0, "atualizar", None::<&()>, Some(&r)).await?;
    tx.commit().await?;
    Ok(r)
}

/// Lê no zip as obras que interessam, com os CNAEs (fora do laço do tokio: são milhões de linhas).
async fn ler(
    zip: std::path::PathBuf,
    cfg: &ConfigObrasCno,
    t: &Trabalho,
) -> Resultado<(u64, Vec<(ObraCno, Vec<String>)>)> {
    let cidades: HashSet<(String, String)> = cfg
        .cidades
        .iter()
        .map(|c| (c.uf.clone(), eng_cno::ler::normalizar(&c.nome)))
        .collect();
    let situacoes: HashSet<Situacao> = cfg.situacoes.iter().copied().collect();
    let desde = (cfg.meses > 0).then(|| db::hoje() - chrono::Months::new(cfg.meses as u32));
    let t = t.clone();
    tokio::task::spawn_blocking(move || {
        let mut obras = Vec::new();
        let lidas = eng_cno::ler_obras(
            &zip,
            |l| {
                l.uf()
                    .zip(l.municipio_normalizado())
                    .is_some_and(|c| cidades.contains(&c))
                    && situacoes.contains(&l.situacao())
                    && desde.is_none_or(|d| l.data_inicio().is_some_and(|i| i >= d))
            },
            |o| {
                obras.push(o);
                Ok(())
            },
            &|| t.cancelado(),
        )?;
        let numeros: HashSet<String> = obras.iter().map(|o| o.cno.clone()).collect();
        let mut cnaes = eng_cno::ler_cnaes(&zip, &numeros)?;
        let com_cnaes = obras.into_iter().map(|o| {
            let c = cnaes.remove(&o.cno).unwrap_or_default();
            (o, c)
        });
        Ok((lidas, com_cnaes.collect()))
    })
    .await
    .map_err(|e| Erro::Regra(e.to_string()))?
}

/// Começa a atualização em segundo plano. Erro se já há uma rodando.
pub fn comecar(db: Db, token: String) -> Resultado<Progresso> {
    TRABALHO.rodar(
        "Atualizando as obras do CNO",
        "A atualização das obras do CNO já está rodando",
        move |t| async move {
            match atualizar(&db, &token, &t).await {
                Ok(r) => Ok(format!(
                    "{} obra(s) das cidades escolhidas; {} nova(s)",
                    r.guardadas, r.novas
                )),
                Err(e) => Err(e.to_string()),
            }
        },
    )?;
    Ok(TRABALHO.ver())
}

/// O andamento da atualização (a tela pergunta enquanto roda).
pub fn estado() -> Progresso {
    TRABALHO.ver()
}

/// Para a atualização que está rodando.
pub fn parar() -> Progresso {
    TRABALHO.pedir_cancelamento();
    TRABALHO.ver()
}

/// O que a tela manda no "Tenho interesse".
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosInteresseObra {
    /// O serviço do catálogo.
    pub servico_id: Option<i64>,
    /// O valor estimado da proposta.
    #[ts(type = "string | null")]
    pub valor_estimado: Option<Decimal>,
}

/// "Tenho interesse" (F9-R04 passo 4): a empresa do responsável é achada pelo CNPJ ou cadastrada agora (com o
/// contato da base da Receita), e a obra vira oportunidade (origem "Obra nova (CNO)").
pub async fn interesse(db: &Db, cno: &str, d: DadosInteresseObra) -> Resultado<crm::Oportunidade> {
    let o = ObrasCno::buscar(db, cno)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Obra do CNO".into()))?;
    if o.oportunidade_id.is_some() {
        return Err(Erro::Regra("Esta obra já virou oportunidade".into()));
    }
    let Some(cnpj) = o.cnpj_responsavel.clone() else {
        return Err(Erro::Regra(
            "O responsável por esta obra é pessoa física: o CNO não traz o CPF. Cadastre a empresa à mão, se souber quem é".into(),
        ));
    };
    let servico = crm::servico_do_catalogo(db, d.servico_id).await?;
    let empresa_id = empresa_do_responsavel(db, &o, &cnpj).await?;
    let detalhe = format!(
        "CNO {}{}{}",
        eng_cno::formatar(&o.cno),
        o.inicio
            .map(|i| format!(" · início em {}", data_br(i)))
            .unwrap_or_default(),
        o.municipio
            .as_ref()
            .map(|m| format!(" · {m}/{}", o.uf.clone().unwrap_or_default()))
            .unwrap_or_default()
    );
    let dados = DadosOportunidade {
        empresa_id,
        titulo: format!(
            "Obra: {}",
            o.nome.clone().unwrap_or_else(|| eng_cno::formatar(&o.cno))
        )
        .chars()
        .take(200)
        .collect(),
        servico_id: Some(servico),
        valor_estimado: d.valor_estimado,
        origem_comercial: Some(OrigemComercial::ObraCno),
        origem_detalhe: Some(detalhe.chars().take(200).collect()),
        proxima_atividade_em: Some(db::hoje()),
        ..Default::default()
    };
    let mut tx = db.begin().await?;
    let op = crm::op_criar_tx(&mut tx, &dados, servico).await?;
    if !ObrasCno::marcar(&mut tx, cno, ("nova", "interesse"), Some(op.id), None).await? {
        return Err(Erro::Regra(
            "Só a obra nova vira oportunidade: reabra a descartada antes".into(),
        ));
    }
    auditar(
        &mut tx,
        "obra_cno",
        op.id,
        "interesse",
        None::<&()>,
        Some(&cno),
    )
    .await?;
    tx.commit().await?;
    Ok(op)
}

/// A obra e o CNPJ do responsável; erro quando a obra não existe ou é de pessoa física.
async fn obra_com_cnpj(db: &Db, cno: &str) -> Resultado<(ObraNaLista, String)> {
    let o = ObrasCno::buscar(db, cno)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Obra do CNO".into()))?;
    let Some(cnpj) = o.cnpj_responsavel.clone() else {
        return Err(Erro::Regra(
            "O responsável por esta obra é pessoa física: o CNO não traz o CPF".into(),
        ));
    };
    Ok((o, cnpj))
}

/// [F30-R03] O Raio-X da empresa responsável pela obra, pela base da Receita e pelas bases importadas (sem
/// internet, sem gravar). `None`: o CNPJ não está na base da Receita importada.
pub async fn raio_x(db: &Db, cno: &str) -> Resultado<Option<crate::raio_x::RaioXGravado>> {
    let (_, cnpj) = obra_com_cnpj(db, cno).await?;
    crate::raio_x::do_cnpj(db, &cnpj).await
}

/// [F30-R03] A empresa responsável nas empresas do CRM, cadastrada agora se ainda não está (o Raio-X completo, com a
/// internet e a IA, é feito na ficha dela).
pub async fn empresa(db: &Db, cno: &str) -> Resultado<i64> {
    let (o, cnpj) = obra_com_cnpj(db, cno).await?;
    empresa_do_responsavel(db, &o, &cnpj).await
}

/// A empresa do responsável: pelo CNPJ, ou cadastrada agora (cliente em prospecção, com o telefone e o e-mail
/// da base da Receita, quando há).
async fn empresa_do_responsavel(db: &Db, o: &ObraNaLista, cnpj: &str) -> Resultado<i64> {
    if let Some(x) = eng_base::empresa::empresa_por_cnpj(db, cnpj).await? {
        return Ok(x.id);
    }
    let nome = o
        .nome_empresarial
        .clone()
        .unwrap_or_else(|| format!("CNPJ {cnpj}"));
    let dados = eng_base::empresa::DadosEmpresa {
        razao_social: eng_base::cnpj::capitalizar(&nome),
        cnpj: Some(cnpj.to_string()),
        telefone: o.telefone1.clone(),
        email: o.email.clone(),
        origem: Some("outro".into()),
        observacoes: Some(format!(
            "{} da obra CNO {} (cadastrada pela lista Obras do CNO)",
            eng_cno::qualificacao(o.qualificacao.as_deref().unwrap_or("")),
            eng_cno::formatar(&o.cno)
        )),
        ..Default::default()
    };
    Ok(eng_base::empresa::empresa_criar(db, dados).await?.id)
}

/// Descarta obras novas, com o motivo (F9-R04 passo 5); as com interesse ficam como estão.
pub async fn descartar(db: &Db, cnos: &[String], motivo: Option<String>) -> Resultado<u32> {
    let motivo = db::opcional(&motivo).map(|m| m.chars().take(200).collect::<String>());
    let mut n = 0;
    for cno in cnos {
        let mut tx = db.begin().await?;
        if ObrasCno::marcar(
            &mut tx,
            cno,
            ("nova", "descartada"),
            None,
            motivo.as_deref(),
        )
        .await?
        {
            auditar(&mut tx, "obra_cno", 0, "descartar", None::<&()>, Some(cno)).await?;
            n += 1;
        }
        tx.commit().await?;
    }
    Ok(n)
}

/// Volta uma obra descartada para "nova" (a com interesse fica como está).
pub async fn reabrir(db: &Db, cno: &str) -> Resultado<()> {
    let mut tx = db.begin().await?;
    if ObrasCno::marcar(&mut tx, cno, ("descartada", "nova"), None, None).await? {
        auditar(&mut tx, "obra_cno", 0, "reabrir", None::<&()>, Some(&cno)).await?;
    }
    tx.commit().await?;
    Ok(())
}
