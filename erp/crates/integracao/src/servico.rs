//! A tela da integração com o Eng CRM: a conexão (endereço, chave, ligada, a última conversa), a
//! caixa de entrada e os avisos mandados. Ligar confere a conexão antes de gravar.

use crate::cliente::ClienteCrm;
use crate::modelo::{self, DadosConexao};
use crate::repositorio::{Conexao, Entrada, Integracao, Saida};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::{auditar, Db};
use serde::Serialize;
use ts_rs::TS;

/// Tudo da tela.
#[derive(Debug, Clone, Serialize, TS)]
pub struct TelaIntegracao {
    /// A conexão.
    pub conexao: Conexao,
    /// Já tem chave gravada (a chave não volta para a tela).
    pub tem_chave: bool,
    /// A caixa de entrada (pendentes primeiro).
    pub entradas: Vec<Entrada>,
    /// Pedidos pendentes.
    pub pendentes: usize,
    /// Os últimos avisos mandados.
    pub saidas: Vec<Saida>,
}

/// A tela.
pub async fn tela(db: &Db) -> Resultado<TelaIntegracao> {
    let conexao = Integracao::conexao(db).await?;
    let entradas = Integracao::entradas(db).await?;
    Ok(TelaIntegracao {
        tem_chave: !conexao.chave.is_empty(),
        pendentes: entradas.iter().filter(|e| e.resolvido_em.is_none()).count(),
        conexao,
        entradas,
        saidas: Integracao::saidas(db).await?,
    })
}

/// Grava a conexão. Chave vazia mantém a gravada. Ligada, pergunta ao Eng CRM antes (erro de
/// rede ou de chave não grava).
pub async fn salvar(db: &Db, d: DadosConexao) -> Resultado<TelaIntegracao> {
    let atual = Integracao::conexao(db).await?;
    let mut d = d;
    if d.chave.trim().is_empty() {
        d.chave = atual.chave.clone();
    }
    let d = modelo::conferir_conexao(d)?;
    if d.ligada {
        let info = ClienteCrm::novo(&d.endereco, &d.chave)?.info().await?;
        Integracao::anotar(db, Ok((&info.escritorio, &info.versao))).await?;
    }
    let mut tx = db.begin().await?;
    Integracao::gravar_conexao(&mut tx, &d.endereco, &d.chave, d.ligada).await?;
    let sem_chave = serde_json::json!({ "endereco": d.endereco, "ligada": d.ligada });
    auditar::<(), _>(&mut tx, "conexao_crm", 1, "salvar", None, Some(&sem_chave)).await?;
    tx.commit().await?;
    tela(db).await
}

/// Quantos pedidos do Eng CRM esperam (para o Início).
pub async fn pendentes(db: &Db) -> Resultado<usize> {
    Ok(Integracao::entradas(db)
        .await?
        .iter()
        .filter(|e| e.resolvido_em.is_none())
        .count())
}

/// Volta o aviso para a fila.
pub async fn reenviar(db: &Db, id: &str) -> Resultado<TelaIntegracao> {
    Integracao::reenviar(db, id).await?;
    tela(db).await
}
