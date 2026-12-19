//! Atividades poluidoras (F24-R02): as pessoas jurídicas inscritas no Cadastro Técnico Federal de Atividades
//! Potencialmente Poluidoras do IBAMA (CTF/APP), no portal CKAN `dadosabertos.ibama.gov.br` (conjunto
//! `pessoas-juridicas-inscritas-no-ctf-app`, CSV). Quando o portal separa o arquivo por UF, só entram as UFs da base da
//! Receita; as colunas vêm pelo nome, como nas outras bases.
//!
//! Quem está no CTF tem atividade que o IBAMA fiscaliza: caldeira e vaso de pressão, tanque de combustível, produto
//! químico, forno. O tema do Raio-X sai das palavras da categoria e da atividade.

use super::comum::{self, campo, Colunas, Recurso};
use super::fase24_repositorio::{AtividadeCtf, AtividadesCtf};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::db::Db;

/// O portal de dados abertos do IBAMA (a variável `ENG_BASE_IBAMA_CTF` troca nos testes).
const PORTAL: &str = "https://dadosabertos.ibama.gov.br";

/// O conjunto das pessoas jurídicas do CTF/APP.
const CONJUNTO: &str = "pessoas-juridicas-inscritas-no-ctf-app";

/// A consulta pública do certificado de regularidade do CTF.
const CONSULTA: &str =
    "https://servicos.ibama.gov.br/ctf/publico/certificado_regularidade_consulta.php";

/// As palavras da categoria ou da atividade e o tema do catálogo (a primeira que casa vale).
const TEMAS: [(&str, &str); 17] = [
    ("perigos", "inflamaveis"),
    ("combust", "inflamaveis"),
    ("petrol", "inflamaveis"),
    ("inflam", "inflamaveis"),
    ("quimic", "inflamaveis"),
    ("explosiv", "inflamaveis"),
    ("solvente", "inflamaveis"),
    ("caldeira", "vasos_pressao"),
    ("vapor", "vasos_pressao"),
    ("aliment", "alimentos"),
    ("bebida", "alimentos"),
    ("frigor", "alimentos"),
    ("laticin", "alimentos"),
    ("abate", "alimentos"),
    ("metal", "maquinas"),
    ("mecanic", "maquinas"),
    ("fundic", "maquinas"),
];

/// As colunas do CTF, achadas no cabeçalho.
struct Indices {
    cnpj: usize,
    nome: Option<usize>,
    categoria: Option<usize>,
    atividade: Option<usize>,
    situacao: Option<usize>,
    municipio: Option<usize>,
    uf: Option<usize>,
    inicio: Option<usize>,
}

impl Indices {
    fn de(c: &Colunas) -> Resultado<Self> {
        Ok(Indices {
            cnpj: c.exigir("CTF do IBAMA", "do CNPJ", &["cnpj", "cpf cnpj"])?,
            nome: c.achar(&["razao social", "nome"]),
            categoria: c.achar(&["categoria", "descricao da categoria", "nome da categoria"]),
            atividade: c.achar(&[
                "atividade",
                "descricao da atividade",
                "detalhe",
                "descricao",
            ]),
            situacao: c.achar(&["situacao da atividade", "situacao cadastral", "situacao"]),
            municipio: c.achar(&["municipio", "cidade"]),
            uf: c.achar(&["uf", "sigla uf", "estado"]),
            inicio: c.achar(&[
                "data de inicio da atividade",
                "data inicio atividade",
                "data de inicio",
                "data de inscricao",
            ]),
        })
    }

    /// Uma linha do arquivo (só pessoa jurídica).
    fn atividade(&self, l: &[String]) -> Option<AtividadeCtf> {
        let cnpj = comum::cnpj(campo(l, Some(self.cnpj)))?;
        // o código numérico da categoria às vezes vem numa coluna parecida: só vale texto com letra
        let com_letra = |i: Option<usize>, max: usize| {
            comum::texto(campo(l, i), max).filter(|t| t.chars().any(char::is_alphabetic))
        };
        Some(AtividadeCtf {
            cnpj,
            nome: comum::texto(campo(l, self.nome), 250),
            categoria: com_letra(self.categoria, 250),
            atividade: com_letra(self.atividade, 500),
            situacao: comum::texto(campo(l, self.situacao), 60),
            municipio: comum::texto(campo(l, self.municipio), 120),
            uf: comum::texto(campo(l, self.uf), 2)
                .filter(|u| u.len() == 2)
                .map(|u| u.to_uppercase()),
            inicio: comum::data(campo(l, self.inicio)),
        })
    }
}

/// Lê o CSV do CTF (UTF-8 ou latin1, com `;` ou `,`), só das UFs pedidas.
pub fn ler<R: std::io::Read>(leitor: R, ufs: &[String]) -> Resultado<Vec<AtividadeCtf>> {
    let mut lista = Vec::new();
    let mut idx = None;
    comum::ler_csv(leitor, "CTF do IBAMA", |c, l| {
        let i = match &idx {
            Some(i) => i,
            None => idx.insert(Indices::de(c)?),
        };
        lista.extend(
            i.atividade(l)
                .filter(|a| a.uf.is_none() || comum::uf_aceita(ufs, a.uf.as_deref())),
        );
        Ok(())
    })?;
    Ok(lista)
}

/// A UF de um arquivo do portal, pelo endereço ("…/MG/pessoasJuridicas.csv") ou pelo nome ("… - MG").
pub fn uf_do_recurso(r: &Recurso) -> Option<&'static str> {
    let ultimas: Vec<&str> = r.url.rsplit('/').take(2).collect();
    let texto = format!("{} {}", ultimas.join(" "), r.nome);
    texto
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_uppercase()))
        .find_map(|p| comum::UFS.iter().find(|(u, _)| *u == p).map(|(u, _)| *u))
}

/// [F29-R01] O portal saiu do ar: o nome não existe mais na internet (o DNS não acha). A mensagem diz isso, para não
/// parecer defeito do computador.
fn fora_do_ar(e: Erro) -> Erro {
    let t = e.to_string();
    if t.contains("nome do site não foi achado") {
        Erro::Regra(format!(
            "{t}. O portal de dados abertos do IBAMA (dadosabertos.ibama.gov.br) está fora do ar: o endereço não \
             existe na internet agora. Quando o IBAMA voltar com o portal, importe de novo."
        ))
    } else {
        e
    }
}

/// [F29-R01] Lê o arquivo baixado: o CSV de uma UF (o formato antigo) ou o zip com um CSV por UF (o portal passou a
/// entregar assim em 2026). Do zip, só entram os CSVs das UFs da Receita, pelo nome do arquivo.
pub fn ler_arquivo(caminho: &std::path::Path, ufs: &[String]) -> Resultado<Vec<AtividadeCtf>> {
    let mut assinatura = [0u8; 2];
    {
        use std::io::Read;
        let _ = std::fs::File::open(caminho)?.read(&mut assinatura);
    }
    if &assinatura != b"PK" {
        return ler(std::fs::File::open(caminho)?, ufs);
    }
    let mut z = zip::ZipArchive::new(std::fs::File::open(caminho)?)
        .map_err(|e| Erro::Regra(format!("CTF do IBAMA: o zip veio estragado ({e})")))?;
    let mut lista = Vec::new();
    let mut lidos = 0;
    for i in 0..z.len() {
        let entrada = z
            .by_index(i)
            .map_err(|e| Erro::Regra(format!("CTF do IBAMA: o zip veio estragado ({e})")))?;
        let nome = entrada.name().to_string();
        // sem a UF no nome, o arquivo entra e a leitura filtra pela coluna da UF
        let uf = uf_do_nome(&nome);
        if !nome.to_lowercase().ends_with(".csv") || (uf.is_some() && !comum::uf_aceita(ufs, uf)) {
            continue;
        }
        lidos += 1;
        lista.extend(ler(entrada, ufs)?);
    }
    if lidos == 0 {
        return Err(Erro::Regra("CTF do IBAMA: o zip não tem o CSV das UFs da Receita".into()));
    }
    Ok(lista)
}

/// A UF no caminho de um arquivo do zip ("MG.csv", "pessoasJuridicas_MG.csv", "MG/pessoasJuridicas.csv"); `None`
/// quando não dá para saber.
fn uf_do_nome(nome: &str) -> Option<&'static str> {
    nome.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_uppercase()))
        .find_map(|p| comum::UFS.iter().find(|(u, _)| *u == p).map(|(u, _)| *u))
}

/// Os arquivos a baixar: os das UFs pedidas quando o portal separa por UF; senão o mais novo.
pub fn escolher(recursos: Vec<Recurso>, ufs: &[String]) -> Vec<Recurso> {
    let por_uf: Vec<Recurso> = recursos
        .iter()
        .filter(|r| uf_do_recurso(r).is_some())
        .cloned()
        .collect();
    if por_uf.len() > 1 {
        return por_uf
            .into_iter()
            .filter(|r| comum::uf_aceita(ufs, uf_do_recurso(r)))
            .collect();
    }
    recursos
        .into_iter()
        .max_by(|a, b| a.data.cmp(&b.data))
        .into_iter()
        .collect()
}

/// Baixa os arquivos do CTF e troca a cópia local.
pub async fn importar(db: &Db, ufs: &[String], t: &Trabalho) -> Resultado<u64> {
    let portal = comum::endereco("ibama_ctf", PORTAL);
    let pacote = comum::pacote_ckan("CTF do IBAMA", &portal, CONJUNTO)
        .await
        .map_err(fora_do_ar)?;
    let arquivos = escolher(comum::recursos(&pacote, &["CSV"]), ufs);
    if arquivos.is_empty() {
        return Err(Erro::Regra(
            "CTF do IBAMA: o portal não tem arquivo para baixar".into(),
        ));
    }
    let mut lista = Vec::new();
    let mut referencia = String::new();
    for r in &arquivos {
        if t.cancelado() {
            return Err(Erro::Regra("Importação cancelada".into()));
        }
        let caminho = super::baixar(&r.url, "ibama_ctf.dados", t).await?;
        t.texto(format!("CTF do IBAMA: lendo {}", r.nome));
        let (c, u) = (caminho.clone(), ufs.to_vec());
        let parte = tokio::task::spawn_blocking(move || ler_arquivo(&c, &u))
            .await
            .map_err(|e| Erro::Regra(format!("CTF do IBAMA: {e}")))??;
        let _ = std::fs::remove_file(&caminho);
        lista.extend(parte);
        referencia = referencia.max(r.data.get(..10).unwrap_or("").to_string());
    }
    AtividadesCtf::substituir(db, &lista, &format!("IBAMA, {referencia}")).await
}

/// O tema do catálogo pelas palavras da categoria e da atividade.
fn tema(a: &AtividadeCtf) -> Option<&'static str> {
    let texto = eng_plataforma::texto::normalizar(&format!(
        "{} {}",
        a.categoria.as_deref().unwrap_or(""),
        a.atividade.as_deref().unwrap_or("")
    ));
    TEMAS
        .iter()
        .find(|(p, _)| texto.contains(p))
        .map(|(_, t)| *t)
}

/// A atividade está encerrada ou cancelada?
fn encerrada(a: &AtividadeCtf) -> bool {
    let s = eng_plataforma::texto::normalizar(a.situacao.as_deref().unwrap_or(""));
    ["encerr", "cancel", "baixad", "inativ", "suspen"]
        .iter()
        .any(|p| s.contains(p))
}

/// As evidências do Raio-X (fortes: cadastro oficial), as atividades em vigor primeiro.
pub fn evidencias(l: &[AtividadeCtf], cnpj: &str) -> Vec<crate::dossie::Evidencia> {
    let mut ordem: Vec<&AtividadeCtf> = l.iter().collect();
    ordem.sort_by_key(|a| (encerrada(a), a.cnpj != cnpj));
    ordem
        .into_iter()
        .take(3)
        .map(|a| {
            let oque = match (&a.categoria, &a.atividade) {
                (Some(c), Some(at)) if c != at => format!("{c}: {at}"),
                (Some(c), _) => c.clone(),
                (None, Some(at)) => at.clone(),
                (None, None) => "Atividade potencialmente poluidora".into(),
            };
            let mut e = crate::dossie::evidencia(
                "ibama_ctf",
                format!(
                    "{}{oque} no Cadastro Técnico Federal do IBAMA{}",
                    if a.cnpj == cnpj {
                        ""
                    } else {
                        "Outra unidade da empresa: "
                    },
                    a.situacao
                        .as_ref()
                        .map(|s| format!(", situação {}", s.to_lowercase()))
                        .unwrap_or_default(),
                ),
                if encerrada(a) { "media" } else { "forte" },
                Some(CONSULTA.into()),
            );
            e.tema = tema(a).map(str::to_string);
            e
        })
        .collect()
}

/// Procura o CNPJ na cópia local.
pub async fn coletar(db: &Db, alvo: &crate::dossie::Alvo, x: &mut crate::dossie::Extras) {
    let Some(cnpj) = &alvo.cnpj else {
        return x.consulta("ibama_ctf", "pulado", "Empresa sem CNPJ");
    };
    match super::repositorio::Bases::importada(db, "ibama_ctf").await {
        Ok(false) => {
            return x.consulta(
                "ibama_ctf",
                "pulado",
                "Base não importada (Configurações → Bases públicas)",
            )
        }
        Err(e) => return x.consulta("ibama_ctf", "falhou", e.to_string()),
        Ok(true) => {}
    }
    match AtividadesCtf::por_cnpj(db, cnpj).await {
        Ok(l) if l.is_empty() => x.consulta("ibama_ctf", "nada", "Sem atividade no CTF do IBAMA"),
        Ok(l) => {
            x.consulta(
                "ibama_ctf",
                "ok",
                format!("{} atividade(s) no CTF do IBAMA", l.len()),
            );
            x.evidencias.extend(evidencias(&l, cnpj));
        }
        Err(e) => x.consulta("ibama_ctf", "falhou", e.to_string()),
    }
}


/// [F26-R06] O relatório de funcionamento: pergunta ao portal do IBAMA os arquivos das UFs, sem baixar.
pub(super) async fn sondar(ufs: &[String]) -> Resultado<String> {
    let portal = comum::endereco("ibama_ctf", PORTAL);
    let pacote = comum::pacote_ckan("CTF do IBAMA", &portal, CONJUNTO).await?;
    let arquivos = escolher(comum::recursos(&pacote, &["CSV"]), ufs);
    if arquivos.is_empty() {
        return Err(Erro::Regra("CTF do IBAMA: o portal não tem arquivo das UFs da Receita".into()));
    }
    Ok(format!("{} arquivo(s) das UFs da Receita no portal", arquivos.len()))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F29-R01] O zip novo do portal (um CSV por UF): só entram os CSVs das UFs pedidas.
    #[test]
    fn f29_r01_zip_com_um_csv_por_uf() {
        use std::io::Write;
        let csv = |uf: &str, cnpj: &str| {
            format!("CNPJ;Razão Social;Categoria;Atividade;UF\n{cnpj};EMPRESA {uf};Indústria Química;Fabricação;{uf}\n")
        };
        let caminho = std::env::temp_dir().join(format!("ctf-{}.zip", std::process::id()));
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&caminho).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            for (nome, uf, cnpj) in [("pessoasJuridicas_MG.csv", "MG", "11222333000181"), ("SP/pessoasJuridicas.csv", "SP", "22333444000172"), ("leia-me.txt", "", "")] {
                z.start_file(nome, o).unwrap();
                z.write_all(if uf.is_empty() { b"texto".to_vec() } else { csv(uf, cnpj).into_bytes() }.as_slice()).unwrap();
            }
            z.finish().unwrap();
        }
        let lidas = ler_arquivo(&caminho, &["MG".into()]).unwrap();
        assert_eq!(lidas.iter().map(|a| a.cnpj.as_str()).collect::<Vec<_>>(), ["11222333000181"]);
        assert_eq!(uf_do_nome("SP/pessoasJuridicas.csv"), Some("SP"));
        assert_eq!(uf_do_nome("pessoasJuridicas.csv"), None);
        let _ = std::fs::remove_file(caminho);
    }

    /// [F29-R01] O portal fora do ar (DNS) diz que é o IBAMA, não o computador.
    #[test]
    fn f29_r01_portal_fora_do_ar() {
        let e = fora_do_ar(Erro::Regra("CTF do IBAMA: o portal não respondeu: o nome do site não foi achado (internet ou DNS)".into()));
        assert!(e.to_string().contains("está fora do ar"), "{e}");
        let outro = fora_do_ar(Erro::Regra("CTF do IBAMA respondeu 500".into()));
        assert!(!outro.to_string().contains("fora do ar"));
    }

    /// [F24-R02] o CSV do CTF (latin1, com o código da categoria ao lado do nome): só CNPJ e só as UFs pedidas.
    #[test]
    fn f24_r02_le_o_ctf_do_ibama() {
        let csv = "CNPJ;Razão Social;Código da Categoria;Categoria;Atividade;Situação Cadastral;Município;UF;\
                   Data de início da atividade\n\
                   11.222.333/0001-81;INDUSTRIA EXEMPLO LTDA;15;Indústria Química;Fabricação de resinas;Ativa;\
                   Juiz de Fora;MG;05/03/2015\n\
                   11.222.333/0002-62;INDUSTRIA EXEMPLO LTDA;18;Transporte, Terminais e Depósitos;Transporte de \
                   cargas perigosas;Encerrada;Matias Barbosa;MG;\n\
                   123.456.789-09;FULANO;20;Uso de Recursos Naturais;Exploração de madeira;Ativa;Juiz de Fora;MG;\n\
                   22.333.444/0001-90;OUTRA SA;4;Indústria Mecânica;Fabricação de máquinas;Ativa;Campinas;SP;\n";
        let latin1: Vec<u8> = csv.chars().map(|c| c as u32 as u8).collect();
        let l = ler(latin1.as_slice(), &["MG".into()]).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].categoria.as_deref(), Some("Indústria Química"));
        assert_eq!(l[0].inicio, chrono::NaiveDate::from_ymd_opt(2015, 3, 5));
        let ev = evidencias(&l, "11222333000181");
        assert_eq!(
            ev[0].fato,
            "Indústria Química: Fabricação de resinas no Cadastro Técnico Federal do IBAMA, situação ativa"
        );
        assert_eq!(ev[0].tema.as_deref(), Some("inflamaveis"));
        assert!(ev[1].fato.starts_with("Outra unidade da empresa: "));
        assert_eq!(ev[1].forca, "media");
    }

    /// [F24-R02] o portal separado por UF: só os arquivos das UFs da base da Receita.
    #[test]
    fn f24_r02_arquivos_por_uf() {
        let r = |nome: &str, url: &str| Recurso {
            url: url.into(),
            nome: nome.into(),
            data: "2026-11-01".into(),
        };
        let lista = vec![
            r(
                "Pessoas Jurídicas - MG",
                "https://x/dados/CTF/APP/MG/pessoasJuridicas.csv",
            ),
            r(
                "Pessoas Jurídicas - SP",
                "https://x/dados/CTF/APP/SP/pessoasJuridicas.csv",
            ),
        ];
        let e = escolher(lista.clone(), &["MG".into()]);
        assert_eq!(e.len(), 1);
        assert_eq!(uf_do_recurso(&e[0]), Some("MG"));
        assert_eq!(escolher(lista, &[]).len(), 2);
        let unico = vec![r(
            "Pessoas jurídicas inscritas no CTF/APP",
            "https://x/pj.csv",
        )];
        assert_eq!(escolher(unico, &["MG".into()]).len(), 1);
    }
}
