//! A atualização em segundo plano: baixa o `cno.zip` da Receita (ou usa a cópia, se a Receita não mudou o
//! arquivo), lê só as obras das cidades, situações e datas escolhidas e guarda. Depois põe cada obra nova no mapa:
//! primeiro no centro da cidade (na hora, sem internet), depois pelo endereço no OpenStreetMap, um pedido por
//! segundo (a regra do Nominatim). O que já foi achado fica guardado: parar no meio não perde nada, e a próxima
//! atualização continua de onde parou.

use crate::modelo::Config;
use crate::repositorio::{Banco, PontoAchado};
use eng_cno::{ler_cnaes, ler_obras, ObraCno};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_plataforma::tempo::agora;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Atualiza: baixa, lê, guarda e procura os pontos. `so_pontos` pula o download (só continua o mapa).
pub async fn atualizar(
    banco: Arc<Banco>,
    pasta_cno: PathBuf,
    so_pontos: bool,
    t: Trabalho,
) -> Resultado<String> {
    let mut resumo = String::new();
    if !so_pontos {
        let cfg = banco.config()?;
        if cfg.cidades.is_empty() {
            return Err(Erro::Regra(
                "Escolha as cidades (Configurações) antes de atualizar".into(),
            ));
        }
        let zip = baixar(&cfg, &pasta_cno, &t).await?;
        t.etapa("Lendo as obras das cidades escolhidas", 0, "linhas");
        let (c, t2) = (cfg.clone(), t.clone());
        let (obras, cnaes) = tokio::task::spawn_blocking(move || ler(&zip, &c, &t2))
            .await
            .map_err(|e| Erro::Regra(format!("Leitura do CNO: {e}")))??;
        t.etapa("Guardando as obras", obras.len() as u64, "obras");
        let (total, novas) = banco.gravar_obras(&obras, &cnaes, agora())?;
        banco.guardar_parametro(
            "atualizado_em",
            &agora().format("%Y-%m-%dT%H:%M:%S").to_string(),
        )?;
        resumo = if novas == 0 {
            format!("{total} obras. ")
        } else {
            format!("{total} obras ({novas} novas). ")
        };
    }
    centro_da_cidade(&banco)?;
    let achadas = procurar_enderecos(&banco, &t).await;
    Ok(format!("{resumo}{achadas}"))
}

/// Baixa o `cno.zip` (ou reaproveita a cópia do computador, que o Eng CRM e o Eng ERP também usam).
async fn baixar(cfg: &Config, pasta: &std::path::Path, t: &Trabalho) -> Resultado<PathBuf> {
    t.etapa(
        "Baixando o cno.zip da Receita (cerca de 300 MB)",
        0,
        "bytes",
    );
    let total_visto = Arc::new(AtomicU64::new(0));
    let (t1, t2, tv) = (t.clone(), t.clone(), total_visto.clone());
    let progresso = move |feito: u64, total: u64| {
        // a etapa ganha o tamanho na primeira notícia do download
        if tv.swap(total, Ordering::SeqCst) != total {
            t1.etapa("Baixando o cno.zip da Receita", total, "bytes");
        }
        t1.avancar(feito);
    };
    let parar = move || t2.cancelado();
    let b = eng_cno::baixar(&eng_cno::url(&cfg.token), pasta, &progresso, &parar).await?;
    Ok(b.caminho)
}

/// Lê do zip as obras que interessam e os CNAEs delas (bloqueante: roda fora do tokio).
pub(crate) fn ler(
    zip: &std::path::Path,
    cfg: &Config,
    t: &Trabalho,
) -> Resultado<(Vec<ObraCno>, std::collections::HashMap<String, Vec<String>>)> {
    let cidades: HashSet<(String, String)> = cfg
        .cidades
        .iter()
        .map(|c| (eng_cno::ler::normalizar(&c.cidade), c.uf.to_uppercase()))
        .collect();
    let situacoes: HashSet<_> = cfg.situacoes.iter().copied().collect();
    let mut lidas = 0u64;
    let mut obras = Vec::new();
    ler_obras(
        zip,
        |l| {
            lidas += 1;
            if lidas % 100_000 == 0 {
                t.avancar(lidas);
            }
            let (Some(uf), Some(m)) = (l.uf(), l.municipio_normalizado()) else {
                return false;
            };
            cidades.contains(&(m, uf))
                && situacoes.contains(&l.situacao())
                && cfg
                    .inicio_desde
                    .is_none_or(|d| l.data_inicio().is_some_and(|i| i >= d))
        },
        |o| {
            obras.push(o);
            Ok(())
        },
        &|| t.cancelado(),
    )?;
    let cnos: HashSet<String> = obras.iter().map(|o| o.cno.clone()).collect();
    t.texto(format!("Lendo os CNAEs de {} obras", cnos.len()));
    let cnaes = ler_cnaes(zip, &cnos)?;
    Ok((obras, cnaes))
}

/// Põe no centro da cidade toda obra que ainda não tem ponto (o mapa já mostra, sem esperar a internet).
pub(crate) fn centro_da_cidade(banco: &Banco) -> Resultado<()> {
    for (cno, _, municipio, uf, _) in banco.sem_ponto()? {
        let ponto = match (municipio.as_deref(), uf.as_deref()) {
            (Some(m), Some(u)) => eng_geo::centro_da_cidade(m, u).map(|p| (p.lat, p.lon)),
            _ => None,
        };
        if ponto.is_some() {
            banco.gravar_ponto(&PontoAchado {
                cno,
                ponto,
                aproximado: true,
                procurado: false,
            })?;
        }
    }
    Ok(())
}

/// O logradouro com o número, para o buscador ("RUA HALFELD, 100, SALA 2, CENTRO" → "RUA HALFELD 100").
pub fn logradouro(endereco: &str) -> String {
    let partes: Vec<&str> = endereco.split(',').map(str::trim).collect();
    match partes.as_slice() {
        [rua, numero, ..] if numero.chars().next().is_some_and(|c| c.is_ascii_digit()) => {
            format!("{rua} {numero}")
        }
        [rua, ..] => rua.to_string(),
        [] => String::new(),
    }
}

/// Procura pelo endereço as obras ainda não procuradas, uma por segundo. Para sem erro quando a internet ou o
/// OpenStreetMap não deixam (o resto fica para a próxima). Devolve o resumo.
async fn procurar_enderecos(banco: &Banco, t: &Trabalho) -> String {
    let Ok(faltam) = banco.sem_ponto() else {
        return String::new();
    };
    if faltam.is_empty() {
        return "Todas as obras já estão no mapa.".into();
    }
    let Ok(http) = eng_geo::cliente_http("JF Obras") else {
        return String::new();
    };
    t.etapa(
        "Achando as obras no mapa pelo endereço",
        faltam.len() as u64,
        "obras",
    );
    let (mut achadas, mut feitas) = (0, 0u64);
    for (cno, endereco, municipio, uf, cep) in &faltam {
        if t.cancelado() {
            break;
        }
        let rua = endereco.as_deref().map(logradouro);
        let e = eng_geo::Endereco {
            logradouro: rua.as_deref(),
            bairro: None,
            cidade: municipio.as_deref(),
            uf: uf.as_deref(),
            cep: cep.as_deref(),
        };
        match eng_geo::localizar(&http, &e).await {
            Ok(achou) => {
                let ponto = achou.map(|p| (p.lat, p.lon));
                achadas += usize::from(ponto.is_some());
                let _ = banco.gravar_ponto(&PontoAchado {
                    cno: cno.clone(),
                    aproximado: ponto.is_none(),
                    ponto,
                    procurado: true,
                });
            }
            Err(erro) => {
                return format!(
                    "{achadas} obras achadas pelo endereço; {} ficaram no centro da cidade por enquanto ({erro}).",
                    faltam.len() as u64 - feitas
                )
            }
        }
        feitas += 1;
        t.avancar(feitas);
        tokio::time::sleep(eng_geo::PAUSA).await;
    }
    format!(
        "{achadas} de {feitas} obras achadas pelo endereço (as outras ficam no centro da cidade)."
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn logradouro_com_numero() {
        assert_eq!(
            logradouro("RUA HALFELD, 100, SALA 2, CENTRO"),
            "RUA HALFELD 100"
        );
        assert_eq!(
            logradouro("AVENIDA RIO BRANCO, S/N, CENTRO"),
            "AVENIDA RIO BRANCO"
        );
        assert_eq!(logradouro("ESTRADA X"), "ESTRADA X");
    }
}
