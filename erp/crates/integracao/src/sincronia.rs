//! A conversa com o Eng CRM (a cada minuto, com a integração ligada, e no botão "Conversar agora"):
//! pergunta quem é; na primeira vez traz os clientes e o catálogo; lê os avisos novos desde a última
//! vez e confirma até onde leu; põe na fila os avisos do ERP que mudaram e manda a fila. Um aviso
//! que dá erro não para a conversa: fica no registro e o resto segue.
//!
//! Na primeira vez os avisos são lidos **desde o começo** (o que o engenheiro vendeu ou pediu para
//! orçar antes de ligar o ERP não se perde), mas venda, perda e pedido de orçamento de mais de
//! [`JANELA_INICIAL_DIAS`] antes da carga ficam de fora: o que é antigo já foi feito ou está no Gestão.

use crate::cliente::ClienteCrm;
use crate::repositorio::{Conexao, Integracao};
use crate::{entrada, saida};
use chrono::{Duration, NaiveDate, NaiveDateTime};
use eng_erp_complemento::origem::SituacaoOrigem;
use eng_plataforma::erro::{Erro, Resultado};
use eng_protocolo::integracao_v1::{EventoV1, VERSAO_CONTRATO};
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
    /// O que a v2 fez (catálogo, contratos e dados da empresa; ERP 1.6).
    pub v2: crate::v2::FeitoV2,
}

/// Quantos dias antes da primeira conversa ainda entram venda, perda e pedido de orçamento.
pub const JANELA_INICIAL_DIAS: i64 = 30;

/// O aviso é um pedido (venda, perda, orçar) anterior à janela da primeira conversa? Cadastro
/// (cliente, serviço) sempre entra: é o estado atual e gravar de novo não muda nada.
pub fn antigo_demais(e: &EventoV1, carga_feita_em: Option<NaiveDateTime>) -> bool {
    let pedido = matches!(e.tipo.as_str(), "venda" | "oportunidade_perdida" | "orcar");
    let corte = carga_feita_em.map(|c| c - Duration::days(JANELA_INICIAL_DIAS));
    pedido && corte.is_some_and(|c| e.ocorrido_em < c)
}

/// A carga inicial: todos os clientes (em páginas) e o catálogo. Devolve quantos. A leitura dos
/// avisos continua de onde estava (do começo, na primeira vez).
async fn carga_inicial(db: &Db, cli: &ClienteCrm) -> Resultado<usize> {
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
    Integracao::carga_feita(db, 0).await?;
    Ok(n)
}

/// Lê os avisos depois do último lido (até 20 páginas por conversa) e confirma.
async fn ler_avisos(db: &Db, cli: &ClienteCrm, c: &mut Conversa) -> Resultado<()> {
    let cx = Integracao::conexao(db).await?;
    let mut depois = cx.ultimo_seq;
    for _ in 0..20 {
        let p = cli.eventos(depois, 200).await?;
        for e in &p.eventos {
            if antigo_demais(e, cx.carga_feita_em) {
                continue;
            }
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
        c.carga = carga_inicial(db, &cli).await?;
    }
    ler_avisos(db, &cli, &mut c).await?;
    c.avisos_novos = saida::gerar(db, situacoes, hoje).await?;
    c.enviados = saida::enviar(db, &cli).await?;
    // 1.6 (fase 5): o catálogo e os contratos vão para o CRM; os dados da empresa vêm de lá
    c.v2 = crate::v2::enviar(db, &cli).await?;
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

/// Os dados da empresa no Eng CRM, para "Trazer do Eng CRM" em Dados da empresa (1.2.1). Do CRM
/// 2.40 em diante vem tudo; do 2.39 (sem a rota), só o nome e o CNPJ do `info` — `completo` diz qual.
pub async fn ler_escritorio(
    db: &Db,
) -> Resultado<(eng_protocolo::integracao_v1::EscritorioV1, bool)> {
    let cx = Integracao::conexao(db).await?;
    if !cx.ligada {
        return Err(Erro::Regra(
            "Ligue o Eng ERP ao Eng CRM antes (Orçamentos e contratos → Do Eng CRM)".into(),
        ));
    }
    let c = ClienteCrm::novo(&cx.endereco, &cx.chave)?;
    match c.escritorio().await {
        Ok(e) => Ok((e, true)),
        Err(e) if e.to_string().contains("404") => {
            let i = c.info().await?;
            let parcial = eng_protocolo::integracao_v1::EscritorioV1 {
                razao_social: i.escritorio,
                cnpj: i.cnpj,
                ..Default::default()
            };
            Ok((parcial, false))
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ev(tipo: &str, dia: u32) -> EventoV1 {
        EventoV1 {
            seq: 1,
            tipo: tipo.into(),
            ocorrido_em: NaiveDate::from_ymd_opt(2026, 10, dia)
                .unwrap()
                .and_hms_opt(9, 0, 0)
                .unwrap(),
            id_eng: 1,
            dados: None,
        }
    }

    #[test]
    fn na_primeira_vez_so_os_pedidos_recentes() {
        let carga = NaiveDate::from_ymd_opt(2026, 11, 15)
            .unwrap()
            .and_hms_opt(10, 0, 0);
        assert!(antigo_demais(&ev("venda", 10), carga), "mais de 30 dias");
        assert!(!antigo_demais(&ev("venda", 20), carga), "dentro da janela");
        assert!(
            !antigo_demais(&ev("cliente", 1), carga),
            "cadastro sempre entra"
        );
        assert!(antigo_demais(&ev("orcar", 1), carga));
        assert!(
            !antigo_demais(&ev("venda", 1), None),
            "sem carga, nada fica de fora"
        );
    }
}
