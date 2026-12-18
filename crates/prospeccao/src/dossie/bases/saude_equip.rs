//! Equipamentos dos estabelecimentos de saúde (F10-R04): a base mensal do CNES (DATASUS,
//! `BASE_DE_DADOS_CNES_AAAAMM.ZIP`, cerca de 740 MB). Do zip o Eng lê só três CSVs (separador `;`, latin-1):
//! `tbEquipamento` (o nome de cada equipamento), `tbEstabelecimento` (o CNES, o CNPJ, a mantenedora e a UF) e
//! `rlEstabEquipamento` (quantos de cada equipamento cada estabelecimento tem). Guarda só as UFs da base da Receita e
//! só os equipamentos de engenharia, achados pelo nome (o código muda entre as versões do CNES):
//! - ar-condicionado central e controle ambiental → PMOC (tema "climatizacao");
//! - gerador → manutenção elétrica (tema "eletricidade");
//! - usina de oxigênio, caldeira, autoclave, compressor e vácuo → NR-13 e gases medicinais (tema "vasos_pressao").

use super::baixar;
use super::comum::{self, campo, Colunas};
use super::registros_repositorio::{EquipamentoSaude, EquipamentosSaude};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::db::{self, Db};
use std::collections::{HashMap, HashSet};
use std::io::Read;

/// Onde o DATASUS publica a base (a variável `ENG_BASE_CNES` troca nos testes); o nome do arquivo vai no fim.
const PORTAL: &str = "https://cnes.datasus.gov.br/EstatisticasServlet?path=";

/// As UFs pelo código do IBGE (o CNES grava o estado gestor pelo código).
const UFS_IBGE: [(&str, &str); 27] = [
    ("11", "RO"),
    ("12", "AC"),
    ("13", "AM"),
    ("14", "RR"),
    ("15", "PA"),
    ("16", "AP"),
    ("17", "TO"),
    ("21", "MA"),
    ("22", "PI"),
    ("23", "CE"),
    ("24", "RN"),
    ("25", "PB"),
    ("26", "PE"),
    ("27", "AL"),
    ("28", "SE"),
    ("29", "BA"),
    ("31", "MG"),
    ("32", "ES"),
    ("33", "RJ"),
    ("35", "SP"),
    ("41", "PR"),
    ("42", "SC"),
    ("43", "RS"),
    ("50", "MS"),
    ("51", "MT"),
    ("52", "GO"),
    ("53", "DF"),
];

/// O grupo do equipamento pelo nome (`None` = não é de engenharia).
pub fn grupo(nome: &str) -> Option<&'static str> {
    let n = comum::chave(nome);
    let tem = |ps: &[&str]| ps.iter().any(|p| n.contains(p));
    if tem(&["ar condicionado", "controle ambiental", "climatizacao"]) {
        Some("climatizacao")
    } else if tem(&["gerador"]) {
        Some("eletricidade")
    } else if tem(&[
        "oxigenio",
        "caldeira",
        "autoclave",
        "compressor",
        "vacuo",
        "ar comprimido",
    ]) {
        Some("vasos_pressao")
    } else {
        None
    }
}

/// Um estabelecimento lido do `tbEstabelecimento`.
struct Estab {
    cnes: String,
    cnpj: Option<String>,
    mantenedora: Option<String>,
    nome: Option<String>,
    uf: String,
}

/// Abre o CSV do zip cujo nome começa por `prefixo` (sem a competência: `tbEstabelecimento202610.csv`).
fn abrir<'a, R: Read + std::io::Seek>(
    z: &'a mut zip::ZipArchive<R>,
    prefixo: &str,
) -> Resultado<zip::read::ZipFile<'a>> {
    let nome = (0..z.len())
        .filter_map(|i| z.name_for_index(i).map(str::to_string))
        .find(|n| {
            let base = n.rsplit('/').next().unwrap_or(n).to_lowercase();
            base.starts_with(&prefixo.to_lowercase()) && base.ends_with(".csv")
        })
        .ok_or_else(|| Erro::Regra(format!("CNES: o zip não tem o arquivo {prefixo}")))?;
    z.by_name(&nome)
        .map_err(|e| Erro::Regra(format!("CNES: {e}")))
}

/// Os nomes dos equipamentos de engenharia: (tipo, código) → (nome, grupo).
fn ler_equipamentos<R: Read>(r: R) -> Resultado<HashMap<(String, String), (String, &'static str)>> {
    let mut m = HashMap::new();
    comum::ler_csv(r, "CNES", |c, l| {
        let (co, tp, ds) = (
            c.achar(&["co equipamento"]),
            c.achar(&["tp equipamento"]),
            c.achar(&["ds equipamento"]),
        );
        let nome = campo(l, ds);
        if let Some(g) = grupo(nome) {
            m.insert(
                (campo(l, tp).to_string(), campo(l, co).to_string()),
                (nome.to_string(), g),
            );
        }
        Ok(())
    })?;
    Ok(m)
}

/// Os estabelecimentos das UFs pedidas (vazio = todas), pelo código da unidade.
fn ler_estabelecimentos<R: Read>(r: R, ufs: &HashSet<String>) -> Resultado<HashMap<String, Estab>> {
    let mut m = HashMap::new();
    let mut idx: Option<[Option<usize>; 7]> = None;
    comum::ler_csv(r, "CNES", |c: &Colunas, l| {
        let i = idx.get_or_insert_with(|| {
            [
                c.achar(&["co unidade"]),
                c.achar(&["co cnes"]),
                c.achar(&["nu cnpj"]),
                c.achar(&["nu cnpj mantenedora"]),
                c.achar(&["no fantasia"]),
                c.achar(&["no razao social"]),
                c.achar(&["co estado gestor"]),
            ]
        });
        let uf = UFS_IBGE
            .iter()
            .find(|(c, _)| *c == campo(l, i[6]))
            .map(|(_, u)| u.to_string());
        let Some(uf) = uf.filter(|u| ufs.is_empty() || ufs.contains(u)) else {
            return Ok(());
        };
        let unidade = campo(l, i[0]).to_string();
        m.insert(
            unidade,
            Estab {
                cnes: campo(l, i[1]).to_string(),
                cnpj: comum::cnpj(campo(l, i[2])),
                mantenedora: comum::cnpj(campo(l, i[3])),
                nome: comum::texto(campo(l, i[4]), 250)
                    .or_else(|| comum::texto(campo(l, i[5]), 250)),
                uf,
            },
        );
        Ok(())
    })?;
    Ok(m)
}

/// Lê o zip do CNES: os equipamentos de engenharia dos estabelecimentos das UFs pedidas.
pub fn ler<R: Read + std::io::Seek>(zip: R, ufs: &[String]) -> Resultado<Vec<EquipamentoSaude>> {
    let mut z = zip::ZipArchive::new(zip).map_err(|e| Erro::Regra(format!("CNES: {e}")))?;
    let ufs: HashSet<String> = ufs.iter().cloned().collect();
    let nomes = ler_equipamentos(abrir(&mut z, "tbEquipamento")?)?;
    let estabs = ler_estabelecimentos(abrir(&mut z, "tbEstabelecimento")?, &ufs)?;
    let mut lista = Vec::new();
    let num = |s: &str| s.trim().parse::<i32>().ok();
    comum::ler_csv(abrir(&mut z, "rlEstabEquipamento")?, "CNES", |c, l| {
        let col = |n: &str| c.achar(&[n]);
        let chave = (
            campo(l, col("tp equipamento")).to_string(),
            campo(l, col("co equipamento")).to_string(),
        );
        let (Some(e), Some((nome, g))) =
            (estabs.get(campo(l, col("co unidade"))), nomes.get(&chave))
        else {
            return Ok(());
        };
        lista.push(EquipamentoSaude {
            cnes: e.cnes.clone(),
            cnpj: e.cnpj.clone(),
            cnpj_mantenedora: e.mantenedora.clone(),
            nome: e.nome.clone(),
            uf: Some(e.uf.clone()),
            equipamento: nome.chars().take(200).collect(),
            grupo: g.to_string(),
            existentes: num(campo(l, col("qt existente"))),
            em_uso: num(campo(l, col("qt uso"))),
        });
        Ok(())
    })?;
    Ok(lista)
}

/// Baixa a base do mês mais novo publicado (tenta os 4 últimos) e troca a cópia local.
pub async fn importar(db: &Db, ufs: &[String], t: &Trabalho) -> Resultado<u64> {
    let portal = comum::endereco("cnes", PORTAL);
    let mut ultimo = None;
    for atras in 1..5u32 {
        let mes = db::hoje() - chrono::Months::new(atras);
        let nome = format!("BASE_DE_DADOS_CNES_{}.ZIP", mes.format("%Y%m"));
        let url = format!("{portal}{nome}");
        // a base do mês sai no meio do mês seguinte: o mês que ainda não saiu é pulado na hora
        if !comum::existe(&url).await {
            continue;
        }
        let caminho = match baixar(&url, "cnes.zip", t).await {
            Ok(c) => c,
            Err(e) => {
                ultimo = Some(e);
                continue;
            }
        };
        t.texto("CNES: lendo os estabelecimentos e os equipamentos");
        let (c, u) = (caminho.clone(), ufs.to_vec());
        let lista = tokio::task::spawn_blocking(move || ler(std::fs::File::open(&c)?, &u))
            .await
            .map_err(|e| Erro::Regra(format!("CNES: {e}")))??;
        let _ = std::fs::remove_file(&caminho);
        return EquipamentosSaude::substituir(
            db,
            &lista,
            &format!("DATASUS, {}", mes.format("%m/%Y")),
        )
        .await;
    }
    Err(Erro::Regra(format!(
        "CNES: o DATASUS não tem a base dos últimos meses{}",
        ultimo.map(|e| format!(" ({e})")).unwrap_or_default()
    )))
}

/// As evidências do Raio-X: um fato por estabelecimento, com os equipamentos e a quantidade.
pub fn evidencias(l: &[EquipamentoSaude]) -> Vec<crate::dossie::Evidencia> {
    let mut por_cnes: Vec<(&str, Vec<&EquipamentoSaude>)> = Vec::new();
    for e in l {
        match por_cnes.iter_mut().find(|(c, _)| *c == e.cnes) {
            Some((_, v)) => v.push(e),
            None => por_cnes.push((&e.cnes, vec![e])),
        }
    }
    por_cnes
        .into_iter()
        .take(3)
        .flat_map(|(cnes, eqs)| {
            let nome = eqs[0].nome.clone().unwrap_or_else(|| format!("CNES {cnes}"));
            // um fato por grupo, para o tema certo (PMOC, elétrica, NR-13)
            let mut grupos: Vec<&str> = Vec::new();
            for e in &eqs {
                if !grupos.contains(&e.grupo.as_str()) {
                    grupos.push(&e.grupo);
                }
            }
            grupos
                .into_iter()
                .map(|g| {
                    let itens: Vec<String> = eqs
                        .iter()
                        .filter(|e| e.grupo == g)
                        .map(|e| format!("{} ({})", e.equipamento.to_lowercase(), e.existentes.unwrap_or(1)))
                        .collect();
                    let mut ev = crate::dossie::evidencia(
                        "cnes_equip",
                        format!("{nome} (CNES {cnes}) tem {}", itens.join(", ")),
                        "forte",
                        Some(format!("https://cnes.datasus.gov.br/pages/estabelecimentos/consulta.jsp?search={cnes}")),
                    );
                    ev.tema = Some(g.to_string());
                    ev
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Procura o CNPJ (o estabelecimento ou a mantenedora) na cópia local.
pub async fn coletar(db: &Db, alvo: &crate::dossie::Alvo, x: &mut crate::dossie::Extras) {
    let Some(cnpj) = &alvo.cnpj else {
        return x.consulta("cnes_equip", "pulado", "Empresa sem CNPJ");
    };
    match super::repositorio::Bases::importada(db, "cnes_equip").await {
        Ok(false) => {
            return x.consulta(
                "cnes_equip",
                "pulado",
                "Base não importada (Configurações → Bases públicas)",
            )
        }
        Err(e) => return x.consulta("cnes_equip", "falhou", e.to_string()),
        Ok(true) => {}
    }
    match EquipamentosSaude::por_cnpj(db, cnpj).await {
        Ok(l) if l.is_empty() => x.consulta(
            "cnes_equip",
            "nada",
            "Sem equipamento de engenharia no CNES",
        ),
        Ok(l) => {
            x.consulta(
                "cnes_equip",
                "ok",
                format!("{} equipamento(s) no CNES", l.len()),
            );
            x.evidencias.extend(evidencias(&l));
        }
        Err(e) => x.consulta("cnes_equip", "falhou", e.to_string()),
    }
}

/// Um zip do CNES de exemplo (dados fictícios), para os testes e o ponta a ponta.
pub fn exemplo() -> Vec<u8> {
    use std::io::Write;
    let arquivos = [
        ("tbEquipamento202610.csv", "\"CO_EQUIPAMENTO\";\"DS_EQUIPAMENTO\";\"TP_EQUIPAMENTO\"\n\"51\";\"CONTROLE AMBIENTAL/AR-CONDICIONADO CENTRAL\";\"5\"\n\"52\";\"GRUPO GERADOR\";\"5\"\n\"53\";\"USINA DE OXIGENIO\";\"5\"\n\"01\";\"GAMA CAMARA\";\"1\"\n"),
        ("tbEstabelecimento202610.csv", "\"CO_UNIDADE\";\"CO_CNES\";\"NU_CNPJ_MANTENEDORA\";\"NO_RAZAO_SOCIAL\";\"NO_FANTASIA\";\"NU_CNPJ\";\"CO_ESTADO_GESTOR\"\n\"3136702000001\";\"2000001\";\"\";\"HOSPITAL EXEMPLO LTDA\";\"HOSPITAL EXEMPLO\";\"44555666000150\";\"31\"\n\"3300002000002\";\"2000002\";\"\";\"CLINICA RJ\";\"CLINICA RJ\";\"55666777000199\";\"33\"\n"),
        ("rlEstabEquipamento202610.csv", "\"CO_UNIDADE\";\"CO_EQUIPAMENTO\";\"TP_EQUIPAMENTO\";\"QT_EXISTENTE\";\"QT_USO\"\n\"3136702000001\";\"51\";\"5\";\"2\";\"2\"\n\"3136702000001\";\"53\";\"5\";\"1\";\"1\"\n\"3136702000001\";\"01\";\"1\";\"1\";\"1\"\n\"3300002000002\";\"52\";\"5\";\"1\";\"1\"\n"),
    ];
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (nome, texto) in arquivos {
        z.start_file(nome, zip::write::SimpleFileOptions::default())
            .expect("zip de exemplo");
        z.write_all(texto.as_bytes()).expect("zip de exemplo");
    }
    z.finish().expect("zip de exemplo").into_inner()
}


/// [F26-R06] O relatório de funcionamento: procura a base mensal mais nova do CNES no DATASUS, sem baixar.
pub(super) async fn sondar() -> Resultado<String> {
    let portal = comum::endereco("cnes", PORTAL);
    for atras in 1..5u32 {
        let mes = db::hoje() - chrono::Months::new(atras);
        let url = format!("{portal}BASE_DE_DADOS_CNES_{}.ZIP", mes.format("%Y%m"));
        if comum::existe(&url).await {
            return Ok(format!("base mais nova: {}", mes.format("%m/%Y")));
        }
    }
    Err(Erro::Regra("CNES: o DATASUS não tem a base dos últimos 4 meses (endereço mudou?)".into()))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F10-R04] o zip do CNES: só MG (a UF pedida), só os equipamentos de engenharia, um fato por grupo.
    #[test]
    fn f10_r04_le_os_equipamentos_do_cnes() {
        let l = ler(std::io::Cursor::new(exemplo()), &["MG".into()]).unwrap();
        assert_eq!(
            l.len(),
            2,
            "a gama câmara e o estabelecimento do RJ ficam de fora"
        );
        assert!(l
            .iter()
            .all(|e| e.cnpj.as_deref() == Some("44555666000150")));
        let ev = evidencias(&l);
        let fatos: Vec<(&str, Option<&str>)> = ev
            .iter()
            .map(|e| (e.fato.as_str(), e.tema.as_deref()))
            .collect();
        assert_eq!(
            fatos,
            [
                ("HOSPITAL EXEMPLO (CNES 2000001) tem controle ambiental/ar-condicionado central (2)", Some("climatizacao")),
                ("HOSPITAL EXEMPLO (CNES 2000001) tem usina de oxigenio (1)", Some("vasos_pressao")),
            ]
        );
        assert_eq!(grupo("GRUPO GERADOR"), Some("eletricidade"));
    }
}
