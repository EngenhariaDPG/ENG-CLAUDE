//! O público dos setores na base da Receita: quantas empresas caem num setor e a migração (uma vez)
//! das campanhas e segmentos antigos, que guardavam CNAEs soltos, para setores.
//!
//! Fica fora de `cadastros` porque usa os filtros de público das campanhas: os setores (cadastro)
//! não dependem das campanhas; as campanhas e este módulo é que dependem dos setores.

pub mod repositorio;

use crate::campanha;
use eng_base::cadastros::{
    nome_existente, setor, setor_igual, setor_salvar, validar_cnaes, Cnae, DadosSetor,
};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use repositorio::LeiturasDoPublico;
use serde::Serialize;
use serde_json::json;
use sqlx::FromRow;
use ts_rs::TS;

/// Marca de que a migração dos filtros antigos para setores já foi feita.
const MIGRADOS: &str = "setores_migrados";

/// Quantas empresas da base da Receita (importada) caem num setor.
#[derive(Debug, Clone, Default, Serialize, TS)]
pub struct TamanhoSetor {
    /// empresas por UF importada
    pub ufs: Vec<EmpresasNaUf>,
    /// soma de todas as UFs
    pub total: i64,
    /// CNAEs do setor sem nenhuma empresa na base local (talvez estejam errados)
    pub cnaes_sem_empresas: Vec<Cnae>,
    /// aviso para a tela (base da Receita ainda não importada)
    pub aviso: Option<String>,
}

/// Empresas de um setor numa UF.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct EmpresasNaUf {
    /// sigla da UF
    pub uf: String,
    /// quantas empresas
    pub empresas: i64,
}

/// Empresas ativas na base local da Receita por UF que se encaixam no setor.
pub async fn setor_tamanho(db: &Db, id: i64) -> Resultado<TamanhoSetor> {
    let s = setor(db, id).await?;
    let ufs: Vec<String> = crate::receita::importadas(db)
        .await?
        .into_iter()
        .map(|i| i.uf)
        .collect();
    if ufs.is_empty() {
        return Ok(TamanhoSetor {
            aviso: Some(
                "Importe ao menos um estado da base da Receita para contar as empresas".into(),
            ),
            ..Default::default()
        });
    }
    let f = campanha::Filtros {
        ufs: ufs.clone(),
        setores: vec![id],
        excluir_clientes: false,
        excluir_outras_campanhas: false,
        ..Default::default()
    };
    let f = f.preparar(db, true).await?;
    let ufs = LeiturasDoPublico::empresas_por_uf(db, &f).await?;
    // CNAE do setor que não tem nenhuma empresa na base local
    let mut vazios = Vec::new();
    for c in &s.cnaes {
        if !LeiturasDoPublico::tem_empresa(db, c).await? {
            vazios.push(c.clone());
        }
    }
    Ok(TamanhoSetor {
        total: ufs.iter().map(|x| x.empresas).sum(),
        ufs,
        cnaes_sem_empresas: vazios,
        aviso: None,
    })
}

/// Uma vez, na atualização: campanhas e segmentos antigos (CNAEs soltos) passam a apontar
/// para setores — um por combinação de CNAEs e palavras, aproveitando o que já existir.
pub async fn migrar_filtros_para_setores(db: &Db) -> Resultado<u32> {
    if eng_sistema::parametros::ler(db, MIGRADOS).await?.is_some() {
        return Ok(0);
    }
    let mut criados = 0;
    for tabela in ["segmento", "campanha"] {
        let linhas = LeiturasDoPublico::filtros(db, tabela).await?;
        for (id, nome, f) in linhas {
            let mut f = f.0;
            if !f.setores.is_empty() || (f.cnaes.is_empty() && f.palavras.is_none()) {
                continue;
            }
            // só CNAEs que existem na tabela oficial
            let mut validos = Vec::new();
            for c in &f.cnaes {
                if validar_cnaes(db, &[*c]).await.is_ok() {
                    validos.push(*c);
                }
            }
            let setor_id =
                match setor_igual(db, &validos, f.palavras.as_deref(), f.incluir_secundarios)
                    .await?
                {
                    Some(s) => s,
                    None if validos.is_empty() => continue,
                    None => {
                        let base = nome.split(" — ").next().unwrap_or(&nome).to_string();
                        let mut nome_setor = base.clone();
                        let mut n = 2;
                        while nome_existente(db, "setor", "nome", &nome_setor, None, false)
                            .await?
                            .is_some()
                        {
                            nome_setor = format!("{base} ({n})");
                            n += 1;
                        }
                        let s = setor_salvar(
                            db,
                            None,
                            DadosSetor {
                                nome: nome_setor,
                                observacao: Some(format!(
                                    "Criado na atualização a partir de \"{nome}\""
                                )),
                                cnaes: validos.iter().map(|c| json!(c)).collect(),
                                palavras: f.palavras.clone(),
                                incluir_secundarios: f.incluir_secundarios,
                                origem: None,
                            },
                        )
                        .await?;
                        criados += 1;
                        s.s.id
                    }
                };
            f.setores = vec![setor_id];
            LeiturasDoPublico::gravar_filtros(db, tabela, id, &f).await?;
        }
    }
    eng_sistema::parametros::gravar(db, MIGRADOS, "1").await?;
    Ok(criados)
}
