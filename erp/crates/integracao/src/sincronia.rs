//! A conversa com o Eng CRM (a cada minuto, com a integração ligada, e no botão "Conversar agora"):
//! pergunta quem é; na primeira vez traz os clientes e o catálogo; lê os avisos novos desde a última
//! vez e confirma até onde leu; põe na fila os avisos do ERP que mudaram e manda a fila. Um aviso
//! que dá erro não para a conversa: fica no registro e o resto segue.

use crate::cliente::ClienteCrm;
use crate::repositorio::{Conexao, Integracao};
use crate::{entrada, saida};
use chrono::NaiveDate;
use eng_erp_complemento::origem::SituacaoOrigem;
use eng_plataforma::erro::{Erro, Resultado};
use eng_protocolo::integracao_v1::VERSAO_CONTRATO;
use eng_sistema::db::Db;
use serde::Serialize;
use ts_rs::TS;

/// O que uma conversa fez.
#[derive(Debug, Clone, Default, Serialize, TS, PartialEq)]
pub struct Conversa {
    /// Conversou (a integração está ligada).
    pub conversou: bool,
    /// Clientes e serviços da carga inicial.
    pub carga: usize,
    /// Avisos do Eng CRM lidos.
    pub lidos: usize,
    /// Avisos novos do ERP postos na fila.
    pub avisos_novos: usize,
    /// Avisos do ERP entregues.
    pub enviados: usize,
    /// Os avisos do Eng CRM que deram erro aqui.
    pub erros: Vec<String>,
}

/// A carga inicial: todos os clientes (em páginas) e o catálogo. Devolve quantos.
async fn carga_inicial(db: &Db, cli: &ClienteCrm, ultimo_seq: i64) -> Resultado<usize> {
    let mut n = 0;
    let mut depois = 0;
    loop {
        let pagina = cli.clientes(depois, 200).await?;
        let Some(maior) = pagina.iter().map(|c| c.id_eng).max() else {
            break;
        };
        for c in &pagina {
            // um cliente com problema não para a carga: fica no registro
            match entrada::cliente(db, c).await {
                Ok(id) => n += id.is_some() as usize,
                Err(e) => tracing::warn!("cliente {} do Eng CRM: {e}", c.id_eng),
            }
        }
        depois = maior;
    }
    for s in cli.servicos().await? {
        entrada::servico(db, &s).await?;
        n += 1;
    }
    Integracao::carga_feita(db, ultimo_seq).await?;
    Ok(n)
}

/// Lê os avisos depois do último lido (até 20 páginas por conversa) e confirma.
async fn ler_avisos(db: &Db, cli: &ClienteCrm, c: &mut Conversa) -> Resultado<()> {
    let mut depois = Integracao::conexao(db).await?.ultimo_seq;
    for _ in 0..20 {
        let p = cli.eventos(depois, 200).await?;
        for e in &p.eventos {
            c.lidos += 1;
            if let Err(x) = entrada::evento(db, e).await {
                tracing::warn!("aviso {} do Eng CRM ({}): {x}", e.seq, e.tipo);
                c.erros.push(format!("{} {}: {x}", e.tipo, e.id_eng));
            }
        }
        Integracao::lido_ate(db, p.ate_seq).await?;
        depois = p.ate_seq;
        if !p.mais {
            break;
        }
    }
    cli.confirmar(depois).await
}

/// A conversa com a conexão `cx`.
async fn com(
    db: &Db,
    cx: &Conexao,
    situacoes: &[SituacaoOrigem],
    hoje: NaiveDate,
) -> Resultado<Conversa> {
    let cli = ClienteCrm::novo(&cx.endereco, &cx.chave)?;
    let info = cli.info().await?;
    if info.contrato != VERSAO_CONTRATO {
        return Err(Erro::Regra(format!(
            "O Eng CRM fala o contrato v{}; este ERP fala o v{VERSAO_CONTRATO}: atualize o mais velho",
            info.contrato
        )));
    }
    Integracao::anotar(db, Ok((&info.escritorio, &info.versao))).await?;
    let mut c = Conversa {
        conversou: true,
        ..Default::default()
    };
    if cx.carga_feita_em.is_none() {
        c.carga = carga_inicial(db, &cli, info.ultimo_seq).await?;
    }
    ler_avisos(db, &cli, &mut c).await?;
    c.avisos_novos = saida::gerar(db, situacoes, hoje).await?;
    c.enviados = saida::enviar(db, &cli).await?;
    if let Some(e) = c.erros.first() {
        Integracao::anotar(
            db,
            Err(&format!(
                "{} aviso(s) com erro; o primeiro: {e}",
                c.erros.len()
            )),
        )
        .await?;
    }
    Ok(c)
}

/// Conversa com o Eng CRM, se a integração estiver ligada. `situacoes`: a situação das parcelas no
/// Financeiro ([`saida::chaves_de_fatura`]). O erro fica anotado na conexão (a tela mostra).
pub async fn conversar(
    db: &Db,
    situacoes: &[SituacaoOrigem],
    hoje: NaiveDate,
) -> Resultado<Conversa> {
    let cx = Integracao::conexao(db).await?;
    if !cx.ligada {
        return Ok(Conversa::default());
    }
    let r = com(db, &cx, situacoes, hoje).await;
    if let Err(e) = &r {
        Integracao::anotar(db, Err(&e.to_string())).await?;
    }
    r
}

/// O antigo Eng Gestão, lido do Eng CRM ligado.
pub async fn ler_legado(db: &Db) -> Resultado<eng_protocolo::integracao_v1::LegadoV1> {
    let cx = Integracao::conexao(db).await?;
    if !cx.ligada {
        return Err(Erro::Regra("Ligue a integração com o Eng CRM antes".into()));
    }
    ClienteCrm::novo(&cx.endereco, &cx.chave)?.legado().await
}
