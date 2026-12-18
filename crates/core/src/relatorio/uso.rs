//! [F26-R05] O uso real das fontes: como cada consulta terminou nos Raio-X dos últimos 90 dias (gravadas em
//! `raio_x.dados->consultas`), as páginas que a busca leu e os erros da fila de pesquisa das campanhas. É o retrato do
//! que funcionou no uso de verdade, antes de qualquer teste.

use super::repositorio::{FalhaComum, Relatorios, UsoDaFonte};
use super::{item, milhar, porcento, sem_identificacao, ItemRelatorio};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use std::collections::BTreeMap;

/// A janela olhada, em dias.
pub const DIAS: i32 = 90;

/// O nome da fonte para quem lê (os mesmos da tela do Raio-X).
pub fn nome_da_fonte(fonte: &str) -> String {
    let nome = match fonte {
        "maps" => "Google Maps",
        "cnes" => "CNES (estabelecimentos de saúde)",
        "autocompletar" => "pesquisas no Google (autocompletar)",
        "licitacoes" => "licitações ganhas (PNCP)",
        "bndes" => "BNDES",
        "djen" => "Diário de Justiça (DJEN)",
        "pgfn" => "dívida ativa (PGFN)",
        "sif" => "inspeção federal (SIF)",
        "semad" => "licença ambiental (Semad)",
        "instagram" => "Instagram",
        "facebook" => "Facebook",
        "redes" => "redes sociais",
        "sancoes" => "empresas punidas (CEIS e CNEP)",
        "rntrc" => "transportadoras (RNTRC)",
        "cadastur" => "hotéis (Cadastur)",
        "cnes_equip" => "equipamentos de saúde (CNES)",
        "cno" => "obras (CNO)",
        "obrasgov" => "obras federais (Obrasgov.br)",
        "diarios" => "diários oficiais (Querido Diário)",
        "osm" => "planta do prédio (OpenStreetMap)",
        "diario_jf" => "diário oficial de Juiz de Fora",
        "transparencia" => "contratos federais (Portal da Transparência)",
        "vagas" => "vagas de emprego",
        "ibama_ctf" => "atividades poluidoras (CTF do IBAMA)",
        "inep_escolas" => "escolas (Censo Escolar)",
        outra => return outra.to_string(),
    };
    format!("{nome} [{fonte}]")
}

/// As contagens de uma fonte por situação.
#[derive(Debug, Default)]
struct Placar {
    ok: i64,
    nada: i64,
    falhou: i64,
    bloqueado: i64,
    pulado: i64,
}

impl Placar {
    /// As consultas que chegaram a ser feitas (sem as puladas).
    fn feitas(&self) -> i64 {
        self.ok + self.nada + self.falhou + self.bloqueado
    }
}

/// [F26-R05] Um item por fonte: falha quando falhou ou foi bloqueada em mais da metade das consultas feitas.
pub fn itens_por_fonte(uso: &[UsoDaFonte], falhas: &[FalhaComum]) -> Vec<ItemRelatorio> {
    let mut placares: BTreeMap<&str, Placar> = BTreeMap::new();
    for u in uso {
        let p = placares.entry(u.fonte.as_str()).or_default();
        match u.situacao.as_str() {
            "ok" => p.ok += u.vezes,
            "nada" => p.nada += u.vezes,
            "falhou" => p.falhou += u.vezes,
            "bloqueado" => p.bloqueado += u.vezes,
            _ => p.pulado += u.vezes,
        }
    }
    placares
        .iter()
        .map(|(fonte, p)| {
            let ruins = p.falhou + p.bloqueado;
            let estado = if p.feitas() == 0 {
                "info"
            } else if ruins * 2 > p.feitas() {
                "falha"
            } else if ruins > 0 {
                "atencao"
            } else {
                "ok"
            };
            let falha = falhas.iter().find(|f| f.fonte == *fonte);
            item(
                nome_da_fonte(fonte),
                estado,
                format!(
                    "{} ok, {} sem nada, {} falharam, {} bloqueadas, {} puladas",
                    milhar(p.ok),
                    milhar(p.nada),
                    milhar(p.falhou),
                    milhar(p.bloqueado),
                    milhar(p.pulado)
                ),
                match falha {
                    Some(f) => format!("falha mais comum ({}x): {}", f.vezes, sem_identificacao(&f.detalhe)),
                    None if p.feitas() == 0 => "só puladas (fonte desligada ou empresa fora do perfil)".into(),
                    None => String::new(),
                },
            )
        })
        .collect()
}

/// [F26-R05] Os itens do uso das fontes.
pub async fn itens_do_uso(db: &Db, raio_x_no_periodo: i64) -> Resultado<Vec<ItemRelatorio>> {
    let mut v = vec![item(
        "Raio-X gerados nos últimos 90 dias",
        if raio_x_no_periodo > 0 { "info" } else { "atencao" },
        milhar(raio_x_no_periodo),
        if raio_x_no_periodo > 0 { "" } else { "sem Raio-X no período não há uso para medir: rode o teste ao vivo" },
    )];
    let paginas = Relatorios::paginas_por_tipo(db, DIAS).await?;
    if !paginas.is_empty() {
        v.push(item(
            "Páginas lidas pela busca na internet",
            "info",
            paginas
                .iter()
                .map(|(t, n)| format!("{t}: {}", milhar(*n)))
                .collect::<Vec<_>>()
                .join("; "),
            "site da empresa, resultados do buscador e redes sociais",
        ));
    }
    let (pesquisados, com_erro, erro) = Relatorios::erros_da_fila(db, DIAS).await?;
    v.push(item(
        "Fila de pesquisa das campanhas",
        if pesquisados > 0 && com_erro * 2 > pesquisados {
            "falha"
        } else if com_erro > 0 {
            "atencao"
        } else {
            "info"
        },
        format!("{} leads pesquisados; {} com erro ({})", milhar(pesquisados), milhar(com_erro), porcento(com_erro, pesquisados)),
        erro.map(|e| format!("erro mais comum: {}", sem_identificacao(&e))).unwrap_or_default(),
    ));
    let uso = Relatorios::uso_das_fontes(db, DIAS).await?;
    let falhas = Relatorios::falhas_comuns(db, DIAS).await?;
    v.extend(itens_por_fonte(&uso, &falhas));
    Ok(v)
}
