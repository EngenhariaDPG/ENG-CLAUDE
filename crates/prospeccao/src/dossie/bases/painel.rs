//! O painel dos setores da cidade (F24-R06): para a cidade escolhida, os setores (classes do CNAE) com mais
//! empregados (RAIS), o saldo de empregos de 12 meses (Novo Caged) e os acidentes de trabalho (CAT). Mostra onde há
//! muita gente trabalhando e muito acidente: os setores que mais precisam de segurança do trabalho.
//!
//! A cidade padrão é a do escritório (quando ela tem dados); senão, a primeira da lista.

use super::fase24_repositorio::{CidadeDoPainel, SetorDaCidade, Setores};
use super::repositorio::Bases;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use serde::Serialize;
use ts_rs::TS;

/// O painel de uma cidade.
#[derive(Debug, Clone, Serialize, TS)]
pub struct PainelSetores {
    /// As cidades que têm dados (para escolher).
    pub cidades: Vec<CidadeDoPainel>,
    /// A cidade mostrada (código do IBGE de 6 algarismos; vazio quando nenhuma base foi importada).
    pub municipio: Option<i32>,
    /// Os setores da cidade, os com mais vínculos primeiro.
    pub setores: Vec<SetorDaCidade>,
    /// A versão importada dos empregos ("RAIS 2025, Caged 10/2025 a 09/2026"); vazio = não importada.
    pub referencia_emprego: Option<String>,
    /// A versão importada das CAT; vazio = não importada.
    pub referencia_cat: Option<String>,
}

/// O painel da cidade pedida (ou da cidade padrão).
pub async fn painel(db: &Db, municipio: Option<i32>) -> Resultado<PainelSetores> {
    let cidades = Setores::cidades(db).await?;
    let do_escritorio = eng_base::escritorio::ver(db)
        .await
        .ok()
        .and_then(|e| eng_geo::codigo_ibge(e.cidade.as_deref()?, e.uf.as_deref()?))
        .map(|c| (c / 10) as i32);
    let tem = |c: i32| cidades.iter().any(|x| x.codigo == c);
    let escolhida = municipio
        .filter(|c| tem(*c))
        .or(do_escritorio.filter(|c| tem(*c)))
        .or(cidades.first().map(|c| c.codigo));
    let setores = match escolhida {
        Some(m) => Setores::da_cidade(db, m).await?,
        None => vec![],
    };
    let importadas = Bases::listar(db).await?;
    let referencia = |f: &str| {
        importadas
            .iter()
            .find(|b| b.fonte == f)
            .map(|b| b.referencia.clone().unwrap_or_default())
    };
    Ok(PainelSetores {
        referencia_emprego: referencia("emprego"),
        referencia_cat: referencia("cat"),
        cidades,
        municipio: escolhida,
        setores,
    })
}
