//! [F10-R08] As obras do CNO no Raio-X: as obras (das cidades escolhidas em "Obras do CNO", que o Eng CRM já guarda
//! desde a 2.47) em que a empresa é a responsável. Fica com as bases do Raio-X para o módulo das obras não depender do
//! dossiê.

use crate::obras_cno::repositorio::ObrasCno;
use crate::obras_cno::ObraNaLista;
use eng_plataforma::tempo::data_br;
use eng_sistema::db::Db;

/// [F10-R08] O fato do Raio-X: as obras do CNO (das cidades escolhidas) em que a empresa é a responsável.
pub fn evidencias(obras: &[ObraNaLista]) -> Vec<crate::dossie::Evidencia> {
    let ativas: Vec<&ObraNaLista> = obras.iter().filter(|o| o.situacao == "ativa").collect();
    if ativas.is_empty() {
        return vec![];
    }
    let lista: Vec<String> = ativas
        .iter()
        .take(3)
        .map(|o| {
            let mut partes = vec![];
            if let Some(i) = o.inicio {
                partes.push(format!("início em {}", data_br(i)));
            }
            if let Some(a) = o.area {
                partes.push(format!(
                    "{} m²",
                    eng_plataforma::dinheiro::milhar(a.round() as u64)
                ));
            }
            let nome = o
                .nome
                .clone()
                .unwrap_or_else(|| format!("CNO {}", eng_cno::formatar(&o.cno)));
            if partes.is_empty() {
                nome
            } else {
                format!("{nome} ({})", partes.join(", "))
            }
        })
        .collect();
    let mut e = crate::dossie::evidencia(
        "cno",
        format!(
            "Responsável por {} obra(s) ativa(s) no CNO: {}{}",
            ativas.len(),
            lista.join("; "),
            if ativas.len() > 3 { "…" } else { "" }
        ),
        "forte",
        Some("https://servicos.receita.fazenda.gov.br/servicos/cno/".into()),
    );
    e.tema = Some("obras".into());
    e.data = ativas[0].inicio;
    vec![e]
}

/// [F10-R08] Procura a empresa nas obras do CNO que o Eng CRM guarda (as cidades escolhidas em "Obras do CNO").
pub async fn coletar(db: &Db, alvo: &crate::dossie::Alvo, x: &mut crate::dossie::Extras) {
    let Some(cnpj) = &alvo.cnpj else {
        return x.consulta("cno", "pulado", "Empresa sem CNPJ");
    };
    match ObrasCno::do_responsavel(db, cnpj).await {
        Ok(l) => {
            let ev = evidencias(&l);
            if ev.is_empty() {
                x.consulta(
                    "cno",
                    "nada",
                    "Sem obra ativa no CNO (nas cidades de Obras do CNO)",
                );
            } else {
                x.consulta("cno", "ok", format!("{} obra(s) no CNO", l.len()));
            }
            x.evidencias.extend(ev);
        }
        Err(e) => x.consulta("cno", "falhou", e.to_string()),
    }
}
