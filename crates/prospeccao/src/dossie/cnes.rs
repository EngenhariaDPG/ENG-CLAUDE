//! CNES (Cadastro Nacional de Estabelecimentos de Saúde) pela API aberta do Ministério da Saúde
//! (`apidadosabertos.saude.gov.br/cnes/estabelecimentos`). A API não filtra por CNPJ, só por
//! município (20 por página): na primeira pesquisa de uma empresa de saúde, o Eng baixa os
//! estabelecimentos do município e guarda em `cnes_estabelecimento`; refaz depois de 30 dias.

use super::repositorio::{Cnes, EstabelecimentoCnes};
use super::{evidencia, Alvo, Extras};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::db::{self, Db};
use serde_json::Value;

const API: &str = "https://apidadosabertos.saude.gov.br/cnes/estabelecimentos";
/// Páginas de 20 no máximo por município (6.000 estabelecimentos).
const MAX_PAGINAS: usize = 300;

/// Palavras de saúde no nome da empresa ou nas categorias do Maps.
const PALAVRAS_SAUDE: [&str; 8] = [
    "hospital",
    "clinica",
    "laboratorio",
    "odontolog",
    "pronto socorro",
    "maternidade",
    "medic",
    "saude",
];

/// A empresa é de saúde: CNAE da divisão 86, ou palavra de saúde no nome ou numa categoria do Maps.
pub fn e_de_saude(alvo: &Alvo, lugar: Option<&super::maps::Lugar>) -> bool {
    if alvo.cnae.is_some_and(|c| c / 100_000 == 86) {
        return true;
    }
    let tem = |t: &str| {
        let n = eng_plataforma::texto::normalizar(t);
        PALAVRAS_SAUDE.iter().any(|p| n.contains(p))
    };
    tem(&alvo.nome)
        || tem(&alvo.razao_social)
        || lugar.is_some_and(|l| l.categorias.iter().any(|c| tem(c)))
}

/// Nome do tipo de unidade (os mais comuns; o resto vai pelo número).
pub fn tipo_unidade(t: i32) -> String {
    match t {
        5 => "hospital geral".into(),
        7 => "hospital especializado".into(),
        20 | 21 => "pronto-socorro".into(),
        22 => "consultório isolado".into(),
        36 => "clínica ou centro de especialidade".into(),
        39 => "unidade de apoio diagnóstico e terapia".into(),
        62 => "hospital-dia".into(),
        73 => "pronto atendimento".into(),
        outro => format!("tipo {outro} do CNES"),
    }
}

fn cnpj_de(v: &Value) -> Option<String> {
    let s = eng_plataforma::texto::so_digitos(v.as_str()?);
    (s.len() == 14).then_some(s)
}

/// Um estabelecimento a partir do registro da API.
pub fn ler(x: &Value) -> Option<EstabelecimentoCnes> {
    let txt = |k: &str| {
        x[k].as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
    };
    let sim = |k: &str| x[k].as_i64() == Some(1);
    Some(EstabelecimentoCnes {
        codigo_cnes: x["codigo_cnes"].as_i64()?,
        cnpj: cnpj_de(&x["numero_cnpj"]).or_else(|| cnpj_de(&x["numero_cnpj_entidade"])),
        municipio_ibge: x["codigo_municipio"].as_i64()? as i32,
        razao_social: txt("nome_razao_social"),
        nome_fantasia: txt("nome_fantasia"),
        tipo_unidade: x["codigo_tipo_unidade"].as_i64().map(|t| t as i32),
        centro_cirurgico: sim("estabelecimento_possui_centro_cirurgico"),
        centro_obstetrico: sim("estabelecimento_possui_centro_obstetrico"),
        centro_neonatal: sim("estabelecimento_possui_centro_neonatal"),
        atendimento_hospitalar: sim("estabelecimento_possui_atendimento_hospitalar"),
        telefone: txt("numero_telefone_estabelecimento"),
        email: txt("endereco_email_estabelecimento"),
    })
}

/// As evidências de um estabelecimento (fortes: é o cadastro oficial).
pub fn evidencias(e: &EstabelecimentoCnes) -> Vec<super::Evidencia> {
    let nome = e
        .nome_fantasia
        .clone()
        .or(e.razao_social.clone())
        .unwrap_or_default();
    let mut v = vec![evidencia(
        "cnes",
        format!(
            "CNES {}: {nome}, {}",
            e.codigo_cnes,
            e.tipo_unidade
                .map(tipo_unidade)
                .unwrap_or("estabelecimento de saúde".into())
        ),
        "forte",
        None,
    )];
    for (tem, o_que) in [
        (e.centro_cirurgico, "centro cirúrgico"),
        (e.centro_obstetrico, "centro obstétrico"),
        (e.centro_neonatal, "centro neonatal"),
        (
            e.atendimento_hospitalar,
            "internação (atendimento hospitalar)",
        ),
    ] {
        if tem {
            v.push(evidencia(
                "cnes",
                format!("CNES {}: tem {o_que}", e.codigo_cnes),
                "forte",
                None,
            ));
        }
    }
    for x in &mut v {
        x.tema = Some("saude".into());
    }
    v
}

/// Baixa os estabelecimentos do município (6 dígitos), página por página.
async fn baixar(
    http: &reqwest::Client,
    municipio: i32,
    t: &Trabalho,
) -> Result<Vec<EstabelecimentoCnes>, String> {
    let mut todos = Vec::new();
    for pagina in 0..MAX_PAGINAS {
        if pagina % 10 == 0 {
            t.texto(format!(
                "CNES: baixando o município ({} estabelecimentos)",
                todos.len()
            ));
        }
        let r = http
            .get(API)
            .query(&[
                ("codigo_municipio", municipio.to_string()),
                ("limit", "20".into()),
                ("offset", (pagina * 20).to_string()),
            ])
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !r.status().is_success() {
            return Err(format!("o CNES respondeu {}", r.status()));
        }
        let v: Value = r.json().await.map_err(|e| e.to_string())?;
        let lista: Vec<EstabelecimentoCnes> = v["estabelecimentos"]
            .as_array()
            .map(|a| a.iter().filter_map(ler).collect())
            .unwrap_or_default();
        let fim = lista.len() < 20;
        todos.extend(lista);
        if fim {
            break;
        }
    }
    Ok(todos)
}

/// Procura o CNPJ no CNES (baixando o município se preciso) e junta as evidências.
pub async fn coletar(db: &Db, http: &reqwest::Client, alvo: &Alvo, x: &mut Extras, t: &Trabalho) {
    let Some(cnpj) = alvo.cnpj.clone() else {
        return x.consulta("cnes", "pulado", "Empresa sem CNPJ");
    };
    let (Some(cidade), Some(uf)) = (&alvo.cidade, &alvo.uf) else {
        return x.consulta("cnes", "pulado", "Empresa sem cidade");
    };
    let municipio = match eng_base::cadastros::validar_municipio(db, cidade, uf).await {
        Ok(m) => m.codigo_ibge / 10,
        Err(_) => return x.consulta("cnes", "pulado", "Cidade fora da lista do IBGE"),
    };
    let velho = match Cnes::baixado_em(db, municipio).await {
        Ok(Some(d)) => (db::agora() - d).num_days() > 30,
        Ok(None) => true,
        Err(e) => return x.consulta("cnes", "falhou", e.to_string()),
    };
    if velho {
        match baixar(http, municipio, t).await {
            Ok(lista) if !lista.is_empty() => {
                if let Err(e) = Cnes::gravar(db, &lista).await {
                    return x.consulta("cnes", "falhou", e.to_string());
                }
            }
            Ok(_) => {
                return x.consulta(
                    "cnes",
                    "nada",
                    "O CNES não devolveu estabelecimentos do município",
                )
            }
            Err(e) => return x.consulta("cnes", "falhou", e),
        }
    }
    match Cnes::por_cnpj(db, &cnpj).await {
        Ok(l) if !l.is_empty() => {
            for e in &l {
                x.evidencias.extend(evidencias(e));
            }
            x.consulta(
                "cnes",
                "ok",
                format!("{} estabelecimento(s) com este CNPJ", l.len()),
            );
        }
        Ok(_) => x.consulta("cnes", "nada", "CNPJ não está no CNES deste município"),
        Err(e) => x.consulta("cnes", "falhou", e.to_string()),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_o_registro_da_api_e_monta_evidencias() {
        // formato real da API (05/11/2026), campos que o Eng usa
        let x = serde_json::json!({
            "codigo_cnes": 9630341, "numero_cnpj_entidade": null,
            "nome_razao_social": "CLINICA DE OLHOS E DE IMAGEM DE JUIZ DE FORA LTDA",
            "nome_fantasia": "BELA VISTA OFTALMOLOGIA", "codigo_tipo_unidade": 22,
            "numero_telefone_estabelecimento": "32 33210011", "numero_cnpj": "03392351000183",
            "codigo_municipio": 313670, "estabelecimento_possui_centro_cirurgico": 1,
            "estabelecimento_possui_centro_obstetrico": 0, "estabelecimento_possui_centro_neonatal": 0,
            "estabelecimento_possui_atendimento_hospitalar": 0
        });
        let e = ler(&x).unwrap();
        assert_eq!(e.cnpj.as_deref(), Some("03392351000183"));
        assert_eq!(e.municipio_ibge, 313670);
        assert!(e.centro_cirurgico && !e.atendimento_hospitalar);
        let ev = evidencias(&e);
        assert_eq!(
            ev[0].fato,
            "CNES 9630341: BELA VISTA OFTALMOLOGIA, consultório isolado"
        );
        assert_eq!(ev[1].fato, "CNES 9630341: tem centro cirúrgico");
        assert!(ev
            .iter()
            .all(|x| x.tema.as_deref() == Some("saude") && x.forca == "forte"));
    }

    #[test]
    fn saude_pelo_cnae_ou_pela_categoria() {
        let mut a = Alvo {
            cnae: Some(8610101),
            ..Default::default()
        };
        assert!(e_de_saude(&a, None));
        a.cnae = Some(4120400);
        assert!(!e_de_saude(&a, None));
        let l = super::super::maps::Lugar {
            categorias: vec!["Clínica médica".into()],
            ..Default::default()
        };
        assert!(e_de_saude(&a, Some(&l)));
        a.razao_social = "CLINICA DE OLHOS LTDA".into();
        assert!(e_de_saude(&a, None), "pelo nome");
    }
}
