//! [F26-R03] As bases guardadas no computador (registros, data e idade) e [F26-R04] os cruzamentos entre elas: se a
//! base da Receita, as bases públicas, as obras do CNO, os municípios, os CNAEs e o CRM se ligam de verdade pelo
//! CNPJ, pelo CNAE e pelo município. Um cruzamento que dá zero com as duas bases cheias é falha: a ligação quebrou
//! (formato do CNPJ, código de município trocado) e a tela que depende dela mostra vazio.

use super::repositorio::{Contagens, Cruzamento, Relatorios};
use super::{dias_desde, item, milhar, porcento, quando, ItemRelatorio};
use eng_plataforma::erro::Resultado;
use eng_prospeccao::dossie::bases::{self, repositorio::Importada};
use eng_sistema::db::Db;

/// Dias até a cópia de cada base ficar velha, pelo ritmo de atualização da origem.
fn validade_em_dias(fonte: &str) -> i64 {
    match fonte {
        "sancoes" => 15,
        "pgfn" | "cadastur" => 120,
        "inep_escolas" | "emprego" => 400,
        _ => 60,
    }
}

/// Dias até a base da Receita ficar velha (sai um arquivo por mês).
const RECEITA_VELHA: i64 = 60;
/// Dias até as obras do CNO ficarem velhas.
const OBRAS_VELHAS: i64 = 45;
/// Dias até a busca de licitações ficar velha.
const EDITAIS_VELHOS: i64 = 7;

/// [F26-R03] Os itens das bases locais.
pub async fn itens_das_bases(db: &Db) -> Resultado<(Vec<ItemRelatorio>, Contagens)> {
    let mut v = itens_da_receita(db).await?;
    let c = Relatorios::contagens(db).await?;
    v.push(item(
        "Obras do CNO",
        match (c.obras, c.obra_mais_nova) {
            (0, _) => "atencao",
            (_, Some(d)) if dias_desde(d) > OBRAS_VELHAS => "atencao",
            _ => "ok",
        },
        format!("{} obras; {} com CNPJ do responsável", milhar(c.obras), milhar(c.obras_com_cnpj)),
        if c.obras == 0 {
            "nunca baixadas (Obras do CNO › Atualizar)".to_string()
        } else {
            format!("obra mais nova achada: {}", quando(c.obra_mais_nova))
        },
    ));
    let importadas = bases::repositorio::Bases::listar(db).await?;
    let falhas = bases::repositorio::Bases::falhas(db).await?;
    for (fonte, nome) in bases::conhecidas() {
        let i = importadas.iter().find(|b| b.fonte == fonte);
        // [F27-R05] a importação que falhou depois da última que deu certo (ou sem nenhuma que deu certo)
        let falha = falhas
            .iter()
            .find(|f| f.0 == fonte && i.is_none_or(|b| f.2 > b.importado_em))
            .map(|f| (f.1.as_str(), f.2));
        v.push(match falha {
            Some((erro, quando)) => item_da_falha(nome, i, erro, quando),
            None => item_da_base(fonte, nome, i),
        });
    }
    v.extend(itens_de_apoio(&c));
    Ok((v, c))
}

/// A base da Receita, por UF.
async fn itens_da_receita(db: &Db) -> Resultado<Vec<ItemRelatorio>> {
    let ufs = Relatorios::receita_por_uf(db).await?;
    if ufs.is_empty() {
        return Ok(vec![item(
            "Base da Receita (CNPJ)",
            "falha",
            "nenhuma UF importada",
            "sem ela não há campanha, Base da Receita, cruzamento nem Raio-X pelo CNPJ",
        )]);
    }
    Ok(ufs
        .iter()
        .map(|u| {
            let idade = dias_desde(u.importado_em);
            item(
                format!("Base da Receita — {}", u.uf),
                if u.estabelecimentos == 0 {
                    "falha"
                } else if idade > RECEITA_VELHA {
                    "atencao"
                } else {
                    "ok"
                },
                format!("{} estabelecimentos, arquivo de {}", milhar(u.estabelecimentos as i64), u.mes),
                format!("importada em {}", quando(Some(u.importado_em))),
            )
        })
        .collect())
}

/// Uma base pública: nunca importada (atenção), vazia (falha), velha (atenção) ou em dia.
fn item_da_base(fonte: &str, nome: &str, b: Option<&Importada>) -> ItemRelatorio {
    let Some(b) = b else {
        return item(nome, "atencao", "nunca importada", "Configurações › Bases públicas › Importar");
    };
    let idade = dias_desde(b.importado_em);
    item(
        nome,
        if b.registros == 0 {
            "falha"
        } else if idade > validade_em_dias(fonte) {
            "atencao"
        } else {
            "ok"
        },
        format!("{} registros", milhar(b.registros)),
        format!(
            "{}; importada em {}{}",
            b.referencia.clone().unwrap_or_else(|| "sem referência".into()),
            quando(Some(b.importado_em)),
            if b.registros == 0 { "; a importação gravou zero registros (o formato mudou?)" } else { "" }
        ),
    )
}

/// [F27-R05] A base cuja última importação falhou: o erro gravado e quando.
fn item_da_falha(nome: &str, b: Option<&Importada>, erro: &str, quando: chrono::NaiveDateTime) -> ItemRelatorio {
    item(
        nome,
        "falha",
        match b {
            Some(b) => format!("a última importação falhou; ficou a anterior, com {} registros", milhar(b.registros)),
            None => "a importação falhou; nunca importada".to_string(),
        },
        format!("{} ({})", super::sem_identificacao(erro), quando.format("%d/%m/%Y %H:%M")),
    )
}

/// As tabelas de apoio, as licitações e o radar.
fn itens_de_apoio(c: &Contagens) -> Vec<ItemRelatorio> {
    let minimo = |n: i64, esperado: i64| if n >= esperado { "ok" } else { "falha" };
    vec![
        item("Tabela de CNAE", minimo(c.cnae, 1300), format!("{} CNAEs", milhar(c.cnae)), "o IBGE tem cerca de 1.330"),
        item(
            "Tabela de municípios",
            minimo(c.municipios, 5500),
            format!("{} municípios; {} com o código da Receita", milhar(c.municipios), milhar(c.municipios_com_codigo_receita)),
            "o IBGE tem 5.571",
        ),
        item(
            "Setores com CNAE",
            if c.setores > 0 && c.setores_sem_cnae == 0 { "ok" } else if c.setores == 0 { "falha" } else { "atencao" },
            format!("{} setores; {} sem nenhum CNAE", milhar(c.setores), milhar(c.setores_sem_cnae)),
            "setor sem CNAE não acha empresa na campanha",
        ),
        item(
            "Tabelas da Receita (CNAE e municípios)",
            if c.receita_cnae > 0 && c.receita_municipio > 0 { "ok" } else { "atencao" },
            format!("{} CNAEs e {} municípios", milhar(c.receita_cnae), milhar(c.receita_municipio)),
            "vêm junto com a importação da Receita",
        ),
        item(
            "Endereços localizados no mapa",
            "info",
            format!("{} procurados, {} achados ({})", milhar(c.enderecos), milhar(c.enderecos_achados), porcento(c.enderecos_achados, c.enderecos)),
            "",
        ),
        item("Estabelecimentos de saúde guardados (CNES)", "info", milhar(c.cnes_estabelecimentos), "guardados por município no Raio-X"),
        item(
            "Licitações (PNCP)",
            match c.edital_mais_novo {
                None => "atencao",
                Some(d) if dias_desde(d) > EDITAIS_VELHOS => "atencao",
                _ => "ok",
            },
            format!("{} editais guardados", milhar(c.editais)),
            format!("edital mais novo achado: {}", quando(c.edital_mais_novo)),
        ),
        item(
            "Radar de notícias",
            if c.noticia_mais_nova.is_some() { "ok" } else { "atencao" },
            format!("{} fonte(s) cadastradas, além das buscas automáticas", milhar(c.radar_fontes)),
            format!("notícia mais nova coletada: {}", quando(c.noticia_mais_nova)),
        ),
        item(
            "CRM",
            "info",
            format!("{} empresas, {} leads, {} Raio-X ({} nos últimos 90 dias)", milhar(c.empresas), milhar(c.leads), milhar(c.raio_x), milhar(c.raio_x_90_dias)),
            "",
        ),
    ]
}

/// Um cruzamento: falha quando a origem tem linhas e nada cruza; atenção abaixo de `bom` por cento. `bom` = 0 quer
/// dizer que cruzar só uma parte é normal (F27-R04): acima de zero, o item só informa.
fn item_cruzamento(nome: &str, x: Cruzamento, bom: f64, explicacao: &str) -> ItemRelatorio {
    let pct = if x.olhados > 0 { x.achados as f64 * 100.0 / x.olhados as f64 } else { 0.0 };
    item(
        nome,
        if x.olhados == 0 {
            "info"
        } else if x.achados == 0 {
            "falha"
        } else if bom <= 0.0 {
            "info"
        } else if pct < bom {
            "atencao"
        } else {
            "ok"
        },
        if x.olhados == 0 {
            "nada para cruzar".to_string()
        } else {
            format!("{} de {} ({})", milhar(x.achados), milhar(x.olhados), porcento(x.achados, x.olhados))
        },
        explicacao,
    )
}

/// [F26-R04] Os itens dos cruzamentos. `c` são as contagens já lidas para as bases.
pub async fn itens_dos_cruzamentos(db: &Db, c: &Contagens) -> Resultado<Vec<ItemRelatorio>> {
    let mut v = vec![
        item_cruzamento(
            "Municípios da Receita com código do IBGE",
            Relatorios::municipios_da_receita(db).await?,
            99.0,
            "sem o código, a cidade some dos filtros, do mapa e do painel de setores",
        ),
        item_cruzamento(
            "CNAEs da Receita na tabela de CNAE",
            Relatorios::cnaes_da_receita(db).await?,
            99.0,
            "CNAE fora da tabela não entra em setor nem em obrigação",
        ),
        item_cruzamento(
            "Obras do CNO com o CNPJ na base da Receita",
            Relatorios::obras_na_receita(db).await?,
            0.0,
            "amostra; só as empresas ativas das UFs importadas da Receita podem cruzar",
        ),
        item_cruzamento(
            "Empresas do CRM com o CNPJ na base da Receita",
            Relatorios::empresas_na_receita(db).await?,
            0.0,
            "amostra; empresa fechada ou de fora das UFs importadas não cruza",
        ),
        item_cruzamento(
            "Municípios da RAIS e das CAT na tabela de municípios",
            Relatorios::municipios_do_emprego(db).await?,
            99.0,
            "sem o município, o painel Setores da cidade fica vazio",
        ),
        item(
            "Empresas do CRM com CNPJ, município e setor",
            "info",
            format!(
                "CNPJ {}; município {}; setor {}",
                porcento(c.empresas_com_cnpj, c.empresas),
                porcento(c.empresas_com_municipio, c.empresas),
                porcento(c.empresas_com_setor, c.empresas)
            ),
            format!("de {} empresas", milhar(c.empresas)),
        ),
    ];
    for (fonte, nome) in bases::conhecidas() {
        if let Some(x) = Relatorios::base_na_receita(db, fonte).await? {
            // [F27-R04] a Receita guarda só as empresas ativas e as bases têm empresas fechadas e de outras UFs:
            // cruzar uma parte é normal; zero é a ligação quebrada
            v.push(item_cruzamento(
                &format!("{nome} × base da Receita"),
                x,
                0.0,
                "amostra de até 5.000 registros, pela raiz do CNPJ; só as empresas ativas da Receita cruzam",
            ));
        }
    }
    Ok(v)
}
