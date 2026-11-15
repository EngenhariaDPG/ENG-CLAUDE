//! Empresas (clientes e fornecedores) e os contatos de cada uma — módulo Base.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | empresa, contato, dados das telas, origens e a validação sem banco |
//! | repositório | [`repositorio`] | todo o SQL de `empresa` e `contato` ([`Empresas`], [`Contatos`]) |
//! | serviço | este arquivo | criar, editar, arquivar, listar; contatos |

pub mod modelo;
pub mod repositorio;

pub use modelo::{
    validar_telefone, Contato, DadosContato, DadosEmpresa, Empresa, EmpresaExistente, EmpresaLista,
    FiltroEmpresa, ORIGENS,
};
pub use repositorio::{Contatos, Empresas};

use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Repositorio;
use eng_sistema::db::{
    auditar, auditar_acao, obrigatorio, opcional, proximo_codigo, validar_email, Db, Tx,
};

/// Confere o que depende do banco: papel (cliente/fornecedor), município oficial, setor cadastrado
/// e nome repetido (quando não há CNPJ). Completa cidade, UF, código do município e segmento.
pub async fn validar_referencias(d: &mut DadosEmpresa, db: &Db, id: Option<i64>) -> Resultado<()> {
    if d.cliente == Some(false) && !d.fornecedor {
        return Err(Erro::validacao(
            "cliente",
            "Marque se é cliente, fornecedor ou os dois",
        ));
    }
    match opcional(&d.cidade) {
        Some(c) => {
            let m =
                crate::cadastros::validar_municipio(db, &c, d.uf.as_deref().unwrap_or("")).await?;
            d.cidade = Some(m.nome);
            d.uf = Some(m.uf);
            d.municipio_ibge = Some(m.codigo_ibge);
        }
        None => d.municipio_ibge = None,
    }
    match d.setor_id {
        Some(sid) => {
            let st = crate::cadastros::setor(db, sid).await.map_err(|_| {
                Erro::validacao("setor_id", "Setor não encontrado: escolha da lista")
            })?;
            d.segmento = Some(st.s.nome);
        }
        // sem setor: mantém o texto antigo (empresas de antes dos setores), nada novo
        None => {
            d.segmento = match id {
                Some(id) => Empresas::segmento_gravado(db, id).await?,
                None => None,
            }
        }
    }
    if d.cnpj.is_none() {
        let existente = crate::cadastros::nome_existente(
            db,
            "empresa",
            "razao_social",
            &d.razao_social,
            id,
            true,
        )
        .await?;
        if let Some((_, existente)) = existente {
            return Err(crate::cadastros::ja_existe(
                "razao_social",
                "a empresa",
                &existente,
            ));
        }
    }
    Ok(())
}

/// Cadastra a empresa (dados conferidos e auditados).
pub async fn empresa_criar(db: &Db, dados: DadosEmpresa) -> Resultado<Empresa> {
    let mut d = dados.normalizar()?;
    validar_referencias(&mut d, db, None).await?;
    let mut tx = db.begin().await?;
    let id = inserir_empresa(&mut tx, &d).await?;
    let nova = empresa_tx(&mut tx, id).await?;
    auditar(&mut tx, "empresa", id, "criar", None::<&()>, Some(&nova)).await?;
    tx.commit().await?;
    Ok(nova)
}

/// Insere a empresa já conferida, com o próximo código `EMP` (usado também pela importação).
pub async fn inserir_empresa(tx: &mut Tx<'_>, d: &DadosEmpresa) -> Resultado<i64> {
    let codigo = proximo_codigo(tx, "EMP").await?;
    Empresas::inserir(tx, &codigo, d).await
}

/// Edita a empresa (dados conferidos e auditados).
pub async fn empresa_editar(db: &Db, id: i64, dados: DadosEmpresa) -> Resultado<Empresa> {
    let mut d = dados.normalizar()?;
    validar_referencias(&mut d, db, Some(id)).await?;
    let mut tx = db.begin().await?;
    let antiga = empresa_tx(&mut tx, id).await?;
    Empresas::atualizar(&mut tx, id, &d).await?;
    let nova = empresa_tx(&mut tx, id).await?;
    auditar(&mut tx, "empresa", id, "editar", Some(&antiga), Some(&nova)).await?;
    tx.commit().await?;
    Ok(nova)
}

/// Arquiva (exclusão lógica) ou reativa uma empresa.
pub async fn empresa_arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<Empresa> {
    let mut tx = db.begin().await?;
    empresa_tx(&mut tx, id).await?;
    Empresas::marcar_arquivada(&mut tx, id, arquivar).await?;
    auditar_acao(
        &mut tx,
        "empresa",
        id,
        if arquivar { "arquivar" } else { "reativar" },
    )
    .await?;
    let e = empresa_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok(e)
}

/// A empresa com este CNPJ (já normalizado, só dígitos), se houver.
pub async fn empresa_por_cnpj(db: &Db, cnpj: &str) -> Resultado<Option<EmpresaExistente>> {
    Empresas::por_cnpj(db, cnpj).await
}

/// A empresa `id`.
pub async fn empresa_buscar(db: &Db, id: i64) -> Resultado<Empresa> {
    Empresas::buscar(db, id).await
}

/// A empresa travada para alteração dentro da transação (`FOR UPDATE`).
pub async fn empresa_tx(tx: &mut Tx<'_>, id: i64) -> Resultado<Empresa> {
    Empresas::travar(tx, id).await
}

/// A lista de empresas com filtro.
pub async fn empresa_listar(db: &Db, f: FiltroEmpresa) -> Resultado<Vec<EmpresaLista>> {
    Empresas::listar(db, &f).await
}

/// Cria ou edita o contato: nome obrigatório, e-mail e telefones válidos; marcar como principal
/// tira a marca dos outros contatos da empresa.
pub async fn contato_salvar(db: &Db, id: Option<i64>, d: DadosContato) -> Resultado<Contato> {
    let nome = obrigatorio("nome", "Nome", &d.nome)?;
    let email = validar_email(&d.email)?;
    let d = DadosContato {
        telefone: validar_telefone("telefone", &d.telefone)?,
        whatsapp: validar_telefone("whatsapp", &d.whatsapp)?,
        ..d
    };
    let mut tx = db.begin().await?;
    empresa_tx(&mut tx, d.empresa_id).await?;
    if d.principal {
        Contatos::tirar_principal(&mut tx, d.empresa_id).await?;
    }
    let (id, acao) = match id {
        None => (
            Contatos::inserir(&mut tx, &nome, email.as_deref(), &d).await?,
            "criar",
        ),
        Some(id) => {
            let mudou = Contatos::atualizar(&mut tx, id, &nome, email.as_deref(), &d).await?;
            // nenhuma linha pode ser só "nada mudou": confirma que existe
            if !mudou && !Contatos::existe(&mut tx, id, d.empresa_id).await? {
                return Err(Erro::NaoEncontrado("Contato".into()));
            }
            (id, "editar")
        }
    };
    let c = Contatos::travar(&mut tx, id).await?;
    auditar(&mut tx, "contato", id, acao, None::<&()>, Some(&c)).await?;
    tx.commit().await?;
    Ok(c)
}

/// Os contatos da empresa (o principal primeiro).
pub async fn contato_listar(db: &Db, empresa_id: i64) -> Resultado<Vec<Contato>> {
    Contatos::da_empresa(db, empresa_id).await
}

/// Arquiva o contato (continua guardado).
pub async fn contato_arquivar(db: &Db, id: i64) -> Resultado<()> {
    Contatos::arquivar(db, id).await
}
