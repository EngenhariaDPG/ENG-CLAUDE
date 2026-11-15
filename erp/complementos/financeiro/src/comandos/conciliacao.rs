//! Os comandos da conciliação bancária do Financeiro 1.1: importar o OFX, ver os pendentes com as
//! sugestões e resolver cada lançamento.

use super::Financeiro;
use crate::conciliacao::servico::{self, Conciliacao, Importacao, NovoDoExtrato};
use crate::modelo::Motivo;
use eng_plataforma::comando::{Comando, Registro};
use eng_plataforma::erro::Resultado;
use eng_plataforma::tempo::hoje;
use serde::Deserialize;
use ts_rs::TS;

/// Registra os comandos da conciliação.
pub fn registrar(r: &mut Registro<Financeiro>) {
    let n = "fin";
    r.registrar::<FinOfxImportar>(n);
    r.registrar::<FinConciliacao>(n);
    r.registrar::<FinConciliarTitulo>(n);
    r.registrar::<FinConciliarBaixa>(n);
    r.registrar::<FinConciliarNovo>(n);
    r.registrar::<FinExtratoIgnorar>(n);
    r.registrar::<FinExtratoDesfazer>(n);
}

comando!(
    /// Importa um extrato OFX na conta.
    FinOfxImportar, "fin_ofx_importar", Importacao, {
        /// A conta.
        conta_id: i64,
        /// O nome do arquivo.
        arquivo: String,
        /// O arquivo em base64.
        conteudo: String,
    }, |s, db| servico::importar(db, s.conta_id, &s.arquivo, &s.conteudo)
);
comando!(
    /// A conciliação da conta: os pendentes com as sugestões e os últimos resolvidos.
    FinConciliacao, "fin_conciliacao", Conciliacao, {
        /// A conta.
        conta_id: i64,
    }, |s, db| servico::conciliacao(db, s.conta_id)
);
comando!(
    /// Dá baixa no título pelo lançamento do extrato e liga os dois.
    FinConciliarTitulo, "fin_conciliar_titulo", Conciliacao, {
        /// O lançamento.
        item_id: i64,
        /// O título.
        titulo_id: i64,
    }, |s, db| servico::com_titulo(db, s.item_id, s.titulo_id, hoje())
);
comando!(
    /// Liga o lançamento a uma baixa já lançada.
    FinConciliarBaixa, "fin_conciliar_baixa", Conciliacao, {
        /// O lançamento.
        item_id: i64,
        /// A baixa.
        baixa_id: i64,
    }, |s, db| servico::com_baixa(db, s.item_id, s.baixa_id)
);
comando!(
    /// Lança um título novo já pago pelo lançamento (a tarifa do banco, por exemplo).
    FinConciliarNovo, "fin_conciliar_novo", Conciliacao, {
        /// O lançamento.
        item_id: i64,
        /// O título.
        novo: NovoDoExtrato,
    }, |s, db| servico::com_novo(db, s.item_id, s.novo, hoje())
);
comando!(
    /// Põe o lançamento de lado, com o motivo.
    FinExtratoIgnorar, "fin_extrato_ignorar", Conciliacao, {
        /// O lançamento.
        item_id: i64,
        /// Por quê.
        motivo: Motivo,
    }, |s, db| servico::ignorar(db, s.item_id, s.motivo, hoje())
);
comando!(
    /// Volta o lançamento a pendente (a baixa, se havia, continua).
    FinExtratoDesfazer, "fin_extrato_desfazer", Conciliacao, {
        /// O lançamento.
        item_id: i64,
    }, |s, db| servico::desfazer(db, s.item_id)
);
