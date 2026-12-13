//! O que há em volta da obra (fase 23), pelas fontes comuns com o Raio-X dos leads do CRM (`eng-fontes`):
//! o prédio no ponto (F23-R08), as obras federais em execução na mesma cidade (F23-R01) e os diários oficiais
//! que citam o número do CNO da obra (F23-R02); nas obras de Juiz de Fora, também o Diário Oficial do Município
//! (F24-R07), que o Querido Diário não lê. Cada fonte que falha vira um aviso; as outras seguem.

use super::DadosPublicos;
use crate::modelo::DadosObra;
use chrono::Duration;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::hoje;

/// Junta o resultado de uma fonte: o valor, ou o aviso na lista.
fn ou_aviso<T>(r: Resultado<T>, fonte: &str, avisos: &mut Vec<String>) -> Option<T> {
    r.map_err(|e| avisos.push(format!("{fonte}: {e}"))).ok()
}

/// A cidade é Juiz de Fora (com ou sem acento, maiúsculas ou não).
pub fn eh_juiz_de_fora(cidade: &str) -> bool {
    cidade.trim().to_lowercase().replace(['á', 'ã'], "a") == "juiz de fora"
}

/// Consulta as fontes e põe nos dados públicos do lugar.
pub async fn consultar(
    d: &DadosObra,
    ponto: Option<(f64, f64)>,
    publicos: &mut DadosPublicos,
    avisos: &mut Vec<String>,
) {
    let http = match eng_fontes::cliente("Eng ERP") {
        Ok(h) => h,
        Err(e) => return avisos.push(e.to_string()),
    };
    if let Some((lat, lon)) = ponto {
        publicos.predio = ou_aviso(
            eng_fontes::predio::no_ponto(&http, lat, lon).await,
            "A planta do prédio",
            avisos,
        )
        .flatten();
    }
    if let (Some(cidade), Some(uf)) = (d.cidade.as_deref(), d.uf.as_deref()) {
        publicos.obras_federais = ou_aviso(
            eng_fontes::obrasgov::obras_na_cidade(&http, cidade, uf).await,
            "As obras federais",
            avisos,
        );
    }
    if let Some(cno) = d.cno.as_deref() {
        let numero = eng_cno::formatar(cno);
        let desde = hoje() - Duration::days(730);
        if d.cidade.as_deref().is_some_and(eh_juiz_de_fora) {
            let ate = hoje();
            let r =
                eng_fontes::diario_jf::buscar(&http, &numero, ate - Duration::days(730), ate).await;
            publicos.atos_jf = ou_aviso(r, "O diário de Juiz de Fora", avisos);
        }
        publicos.diarios = ou_aviso(
            eng_fontes::diarios::mencoes(&http, &[numero.as_str()], desde, &[]).await,
            "Os diários oficiais",
            avisos,
        );
    }
}
