//! As obras para as telas (F8-R01): listar, ver a ficha com os equipamentos que estão nela e os que já
//! passaram, gravar e arquivar. Toda gravação é auditada na mesma transação.

use crate::modelo::{self, DadosObra};
use crate::repositorio::{Equipamentos, Estadias, Filtro, LinhaAjustes, LinhaObra, Obras};
use crate::servico::{estadia, resumo, Estadia, ResumoEquipamento};
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{hoje, Db};
use serde::Serialize;
use ts_rs::TS;

/// Uma obra na lista.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ResumoObra {
    /// Id.
    pub id: i64,
    /// A ficha.
    pub dados: DadosObra,
    /// Quantos equipamentos estão nela agora.
    pub equipamentos: i64,
    /// Arquivada.
    pub arquivada: bool,
    /// O que a última conferência no CNO achou (F9-R02); vazio sem número ou antes da primeira conferência.
    #[ts(optional = nullable)]
    pub no_cno: Option<crate::cno::NoCno>,
}

/// A obra com os equipamentos.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ObraCompleta {
    /// O resumo.
    pub resumo: ResumoObra,
    /// Os equipamentos que estão nela agora, com o prazo da próxima inspeção.
    pub equipamentos: Vec<ResumoEquipamento>,
    /// Os que já passaram por ela, do que saiu por último para o mais antigo.
    pub anteriores: Vec<Estadia>,
}

fn para_tela(l: &LinhaObra) -> ResumoObra {
    ResumoObra {
        id: l.id,
        dados: l.dados(),
        equipamentos: l.equipamentos,
        arquivada: l.arquivado_em.is_some(),
        no_cno: l.no_cno.conferido_em.is_some().then(|| l.no_cno.clone()),
    }
}

/// As obras (as em andamento ou as arquivadas).
pub async fn listar(db: &Db, busca: Option<&str>, arquivadas: bool) -> Resultado<Vec<ResumoObra>> {
    Ok(Obras::listar(db, busca, arquivadas)
        .await?
        .iter()
        .map(para_tela)
        .collect())
}

/// A ficha da obra.
pub async fn ver(db: &Db, id: i64) -> Resultado<ObraCompleta> {
    let o = Obras::buscar(db, id).await?;
    let aviso = LinhaAjustes::ler(db).await?.aviso_dias;
    let h = hoje();
    let f = Filtro {
        obra_id: Some(id),
        ..Default::default()
    };
    let equipamentos = Equipamentos::listar(db, &f).await?;
    let anteriores = Estadias::anteriores_da_obra(db, id).await?;
    Ok(ObraCompleta {
        resumo: para_tela(&o),
        equipamentos: equipamentos
            .iter()
            .map(|l| resumo(l, h, aviso))
            .collect::<Resultado<_>>()?,
        anteriores: anteriores.iter().map(estadia).collect::<Resultado<_>>()?,
    })
}

/// Grava a ficha (sem `id`, cria).
pub async fn salvar(db: &Db, id: Option<i64>, dados: DadosObra) -> Resultado<ObraCompleta> {
    let mut tx = db.begin().await?;
    let id = salvar_na_transacao(&mut tx, id, dados).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// O mesmo que [`salvar`], dentro da transação de quem chama (a importação do celular, F8-R13).
/// Devolve o id; não faz o commit.
pub async fn salvar_na_transacao(
    tx: &mut eng_plataforma::Tx<'_>,
    id: Option<i64>,
    dados: DadosObra,
) -> Resultado<i64> {
    let d = modelo::conferir_obra(dados)?;
    if let Some(cno) = &d.cno {
        if let Some(outra) = Obras::cno_em_uso(tx, cno, id).await? {
            return Err(Erro::validacao(
                "cno",
                format!("Este número do CNO já está na obra {outra}"),
            ));
        }
    }
    match id {
        None => {
            let id = Obras::gravar(tx, None, &d).await?;
            auditar::<(), _>(tx, "obra", id, "criar", None, Some(&d)).await?;
            Ok(id)
        }
        Some(id) => {
            let antigo = Obras::travar(tx, id).await?.dados();
            Obras::gravar(tx, Some(id), &d).await?;
            auditar(tx, "obra", id, "editar", Some(&antigo), Some(&d)).await?;
            Ok(id)
        }
    }
}

/// Arquiva (ou desarquiva). Uma obra com equipamentos fica até todos saírem.
pub async fn arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<ObraCompleta> {
    let mut tx = db.begin().await?;
    let o = Obras::travar(&mut tx, id).await?;
    if arquivar && o.equipamentos > 0 {
        return Err(Erro::Regra(format!(
            "{} equipamento(s) ainda estão nesta obra: marque a saída deles antes",
            o.equipamentos
        )));
    }
    Obras::arquivar(&mut tx, id, arquivar).await?;
    let acao = if arquivar { "arquivar" } else { "desarquivar" };
    auditar::<(), ()>(&mut tx, "obra", id, acao, None, None).await?;
    tx.commit().await?;
    ver(db, id).await
}
