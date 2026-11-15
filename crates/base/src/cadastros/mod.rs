//! Cadastros que validam os dados do Eng: nada de texto solto onde existe uma lista.
//!
//! - CNAE: tabela oficial do IBGE (CNAE 2.3, 1.332 subclasses), que vem com o Eng —
//!   valida mesmo sem a base da Receita importada.
//! - Municípios: tabela oficial do IBGE, com o código da Receita e o DDD.
//! - Setores: nome + CNAEs (validados) + palavras no nome. Campanhas e segmentos usam setores.
//! - Tipos de equipamento e categorias de contas: listas cadastráveis, sem duplicados.
//!
//! Regra geral contra duplicados: dois nomes que só diferem em maiúsculas, acentos ou
//! espaços são o mesmo nome ("Plano de Rigging" = "plano de rigging").
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | nomes, CNAE, município, setor e o evento [`SetorMudou`] |
//! | repositório | [`repositorio`] | o SQL ([`Nomes`], [`Cnaes`], [`Municipios`], [`Setores`], [`Listas`]) |
//! | serviço | este arquivo | buscar, validar, salvar e arquivar |

pub mod modelo;
pub mod repositorio;

pub use modelo::{
    chave_nome, cnae_do_valor, formatar_cnae, ja_existe, ler_cnae, limpar_nome, mensagem_municipio,
    separar_palavras, Cnae, DadosSetor, Municipio, Setor, SetorLinha, SetorMudou,
};
pub use repositorio::{Cnaes, Municipios, Nomes, Setores};

use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::evento;
use eng_sistema::db::{auditar, obrigatorio, opcional, Db};
use serde_json::json;

// ===================================================================== nomes

/// Procura um nome igual (pela chave) numa tabela. Devolve (id, nome) do existente.
pub async fn nome_existente(
    db: &Db,
    tabela: &str,
    coluna: &str,
    nome: &str,
    exceto: Option<i64>,
    so_ativos: bool,
) -> Resultado<Option<(i64, String)>> {
    let alvo = chave_nome(nome);
    let todos = Nomes::todos(db, tabela, coluna, exceto, so_ativos).await?;
    Ok(todos.into_iter().find(|(_, n)| chave_nome(n) == alvo))
}

// ===================================================================== CNAE

/// Busca na tabela oficial: por código (completo ou começo: divisão, grupo, classe)
/// ou por palavras (na descrição e nas atividades da subclasse).
pub async fn buscar_cnaes(db: &Db, texto: &str) -> Resultado<Vec<Cnae>> {
    let t = texto.trim();
    if t.is_empty() {
        return Ok(vec![]);
    }
    let digitos: String = t.chars().filter(|c| c.is_ascii_digit()).collect();
    let so_codigo = t.chars().all(|c| c.is_ascii_digit() || "-./ ".contains(c));
    if so_codigo && !digitos.is_empty() {
        return Cnaes::pelo_inicio(db, &digitos).await;
    }
    let palavras: Vec<String> = eng_plataforma::texto::normalizar(t)
        .split_whitespace()
        .filter(|p| p.len() >= 2)
        .take(5)
        .map(String::from)
        .collect();
    if palavras.is_empty() {
        return Ok(vec![]);
    }
    Cnaes::pelas_palavras(db, &palavras).await
}

/// Os CNAEs existem na tabela oficial? Devolve-os ordenados e sem repetição.
pub async fn validar_cnaes(db: &Db, cnaes: &[i32]) -> Resultado<Vec<i32>> {
    let mut v: Vec<i32> = cnaes.to_vec();
    v.sort_unstable();
    v.dedup();
    let achados = Cnaes::existentes(db, &v).await?;
    if let Some(f) = v.iter().find(|c| !achados.contains(c)) {
        return Err(Erro::validacao(
            "cnaes",
            format!(
                "O CNAE {} não existe na tabela oficial do IBGE (CNAE 2.3). Procure pela atividade e escolha da lista.",
                formatar_cnae(*f)
            ),
        ));
    }
    Ok(v)
}

/// Os CNAEs dos códigos, por código.
pub async fn cnaes_por_codigo(db: &Db, codigos: &[i32]) -> Resultado<Vec<Cnae>> {
    Cnaes::por_codigos(db, codigos).await
}

// ===================================================================== municípios

/// Os municípios que começam com o texto (capitais primeiro), da UF se dada.
pub async fn buscar_municipios(
    db: &Db,
    uf: Option<&str>,
    texto: &str,
) -> Resultado<Vec<Municipio>> {
    Municipios::buscar(db, uf, texto).await
}

/// Cidade + UF precisam ser um município oficial. Devolve o município (com o nome oficial).
pub async fn validar_municipio(db: &Db, cidade: &str, uf: &str) -> Resultado<Municipio> {
    let uf = uf.trim().to_uppercase();
    if uf.len() != 2 {
        return Err(Erro::validacao("uf", "Informe a UF junto com a cidade"));
    }
    if let Some(m) = Municipios::achar(db, &uf, &limpar_nome(cidade)).await? {
        return Ok(m);
    }
    let inicio: String = cidade.chars().take(4).collect();
    let parecidos = buscar_municipios(db, Some(&uf), &inicio).await?;
    Err(Erro::validacao(
        "cidade",
        mensagem_municipio(cidade, &uf, &parecidos),
    ))
}

// ===================================================================== setores

/// Junta às linhas os CNAEs de cada setor e quantas campanhas e segmentos o usam.
async fn completar(db: &Db, linhas: Vec<SetorLinha>) -> Resultado<Vec<Setor>> {
    let rel = Setores::cnaes_de_todos(db).await?;
    let mut codigos: Vec<i32> = rel.iter().map(|r| r.1).collect();
    codigos.sort_unstable();
    codigos.dedup();
    let cnaes = cnaes_por_codigo(db, &codigos).await?;
    // uso: campanhas ativas e segmentos guardam os ids nos filtros (JSON)
    let usados: Vec<i64> = Setores::usos(db)
        .await
        .unwrap_or_default()
        .iter()
        .flat_map(|j| serde_json::from_str::<Vec<i64>>(j).unwrap_or_default())
        .collect();
    Ok(linhas
        .into_iter()
        .map(|s| {
            let meus: Vec<i32> = rel.iter().filter(|r| r.0 == s.id).map(|r| r.1).collect();
            Setor {
                cnaes: cnaes
                    .iter()
                    .filter(|c| meus.contains(&c.codigo))
                    .cloned()
                    .collect(),
                em_uso: usados.iter().filter(|u| **u == s.id).count() as i64,
                s,
            }
        })
        .collect())
}

/// Os setores por nome (os arquivados também, se pedido).
pub async fn setores(db: &Db, arquivados: bool) -> Resultado<Vec<Setor>> {
    let linhas = Setores::linhas(db, arquivados).await?;
    completar(db, linhas).await
}

/// O setor `id`.
pub async fn setor(db: &Db, id: i64) -> Resultado<Setor> {
    let l = Setores::linha(db, id)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Setor".into()))?;
    Ok(completar(db, vec![l]).await?.remove(0))
}

/// Cria ou edita o setor: nome sem repetir, ao menos um CNAE da tabela oficial, palavras.
/// Na edição avisa [`SetorMudou`] (as hipóteses que usam o setor são medidas de novo).
pub async fn setor_salvar(db: &Db, id: Option<i64>, d: DadosSetor) -> Resultado<Setor> {
    let nome = limpar_nome(&obrigatorio("nome", "Nome do setor", &d.nome)?);
    if nome.chars().count() > 120 {
        return Err(Erro::validacao("nome", "Nome com até 120 letras"));
    }
    if let Some((_, existente)) = nome_existente(db, "setor", "nome", &nome, id, false).await? {
        return Err(ja_existe("nome", "o setor", &existente));
    }
    let codigos = validar_cnaes(db, &d.codigos()?).await?;
    if codigos.is_empty() {
        return Err(Erro::validacao(
            "cnaes",
            "Escolha ao menos uma atividade (CNAE) da tabela oficial para o setor",
        ));
    }
    let palavras = separar_palavras(d.palavras.as_deref());
    let palavras = (!palavras.is_empty()).then(|| palavras.join(", "));
    let obs = opcional(&d.observacao).map(|o| o.chars().take(500).collect::<String>());
    let mut tx = db.begin().await?;
    let id = match id {
        None => {
            Setores::inserir(
                &mut tx,
                &nome,
                obs.as_deref(),
                palavras.as_deref(),
                d.incluir_secundarios,
                d.origem(),
            )
            .await?
        }
        Some(id) => {
            let existe = Setores::atualizar(
                &mut tx,
                id,
                &nome,
                obs.as_deref(),
                palavras.as_deref(),
                d.incluir_secundarios,
            )
            .await?;
            if !existe {
                return Err(Erro::NaoEncontrado("Setor".into()));
            }
            evento::avisar(&mut tx, &SetorMudou { setor_id: id }).await?;
            id
        }
    };
    Setores::trocar_cnaes(&mut tx, id, &codigos).await?;
    auditar(
        &mut tx,
        "setor",
        id,
        "salvar",
        None::<&()>,
        Some(&json!({ "nome": nome, "cnaes": codigos, "palavras": palavras })),
    )
    .await?;
    tx.commit().await?;
    setor(db, id).await
}

/// Arquiva ou desarquiva o setor.
pub async fn setor_arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<Setor> {
    let mut tx = db.begin().await?;
    Setores::marcar_arquivado(&mut tx, id, arquivar).await?;
    let acao = if arquivar { "arquivar" } else { "desarquivar" };
    auditar(&mut tx, "setor", id, acao, None::<&()>, None::<&()>).await?;
    tx.commit().await?;
    setor(db, id).await
}

/// Setor com exatamente esses CNAEs e palavras.
pub async fn setor_igual(
    db: &Db,
    cnaes: &[i32],
    palavras: Option<&str>,
    secundarios: bool,
) -> Resultado<Option<i64>> {
    let mut alvo = cnaes.to_vec();
    alvo.sort_unstable();
    alvo.dedup();
    let chave_p = |p: Option<&str>| {
        let mut v: Vec<String> = separar_palavras(p).iter().map(|x| chave_nome(x)).collect();
        v.sort();
        v
    };
    let alvo_p = chave_p(palavras);
    for s in setores(db, false).await? {
        let meus: Vec<i32> = s.cnaes.iter().map(|c| c.codigo).collect();
        if meus == alvo
            && chave_p(s.s.palavras.as_deref()) == alvo_p
            && s.s.incluir_secundarios == secundarios
        {
            return Ok(Some(s.s.id));
        }
    }
    Ok(None)
}
