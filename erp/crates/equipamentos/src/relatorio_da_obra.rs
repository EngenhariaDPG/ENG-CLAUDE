//! O relatório da obra (fase 18, F18-R04): o PDF da inspeção que vai para a obra. Quando o cadastro da obra pede
//! "só a parte da obra", ele traz só as perguntas e as pendências que a obra resolve; senão, é o relatório completo.
//! O relatório completo de sempre (o do dono do equipamento) continua nos documentos do cliente; este é gerado na hora
//! e não é guardado.

use crate::inspecoes;
use crate::laudos::montar_gravada;
use crate::relatorio_inspecao::Montado;
use base64::Engine;
use eng_erp_inspecao_base::pdf::layout::Layout;
use eng_erp_inspecao_base::pdf::relatorio;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::Db;

/// O relatório da obra da inspeção, como endereço `data:application/pdf;base64,…`, e o nome do arquivo.
/// `so_da_obra` vem do cadastro da obra onde a inspeção foi feita.
pub async fn gerar(db: &Db, inspecao_id: i64) -> Resultado<(String, String)> {
    let i = inspecoes::ver(db, inspecao_id).await?;
    let so_da_obra = crate::obras::ver(db, i.resumo.obra_id)
        .await?
        .resumo
        .dados
        .relatorio_so_da_obra;
    // a transação só lê; cai fora sem commit
    let mut tx = db.begin().await?;
    let (Montado { dados, .. }, modelo) = montar_gravada(&mut tx, db, &i).await?;
    let dados = if so_da_obra {
        dados.so_da_obra()
    } else {
        dados
    };
    let layout = modelo.map(|m| m.relatorio).unwrap_or_else(Layout::padrao);
    let pdf = tokio::task::spawn_blocking(move || relatorio::gerar_com(&dados, &layout))
        .await
        .map_err(|e| Erro::Regra(e.to_string()))??;
    let nome = format!("relatorio-obra-{}.pdf", i.resumo.codigo);
    Ok((
        format!(
            "data:application/pdf;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(pdf)
        ),
        nome,
    ))
}
