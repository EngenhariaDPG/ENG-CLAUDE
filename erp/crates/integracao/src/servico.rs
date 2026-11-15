//! A tela da integração com o Eng CRM: a conexão (endereço, chave, ligada, a última conversa), a
//! caixa de entrada e os avisos mandados. Ligar confere a conexão antes de gravar.

use crate::cliente::ClienteCrm;
use crate::modelo::{self, DadosConexao};
use crate::repositorio::{Conexao, Entrada, Integracao, Saida};
use crate::vizinho::{self, CrmLocal};
use eng_plataforma::erro::{Erro, Resultado};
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
    /// O Eng CRM deste computador, se houver (para ligar sem copiar endereço e chave).
    pub crm_local: Option<CrmLocal>,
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
        crm_local: vizinho::achar().map(|(l, _)| l),
    })
}

/// Liga ao Eng CRM deste computador (endereço e chave lidos da configuração dele). Erro com o
/// caminho certo quando ele não está instalado ou a porta está fechada.
pub async fn ligar_local(db: &Db) -> Resultado<TelaIntegracao> {
    let Some((l, chave)) = vizinho::achar() else {
        return Err(Erro::Regra(
            "Não achei o Eng CRM neste computador: abra o Eng CRM uma vez, ou ligue pelo endereço e pela chave".into(),
        ));
    };
    let Some(chave) = chave else {
        return Err(Erro::Regra(
            "A porta de integração do Eng CRM está fechada: no Eng CRM, Configurações → Integração com o Eng ERP → abrir a porta".into(),
        ));
    };
    salvar(
        db,
        DadosConexao {
            endereco: l.endereco,
            chave,
            ligada: true,
        },
    )
    .await
}

/// Liga sozinho, uma vez, quando o ERP nunca foi ligado (sem chave gravada) e o Eng CRM desta
/// máquina está com a porta aberta. Quem desligou à mão continua desligado (a chave fica gravada).
pub async fn ligar_sozinho(db: &Db) -> Resultado<bool> {
    let c = Integracao::conexao(db).await?;
    if c.ligada || !c.chave.is_empty() {
        return Ok(false);
    }
    match vizinho::achar() {
        Some((_, Some(_))) => Ok(ligar_local(db).await.is_ok()),
        _ => Ok(false),
    }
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
