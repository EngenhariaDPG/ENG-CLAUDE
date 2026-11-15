//! Dados do próprio escritório (registro único): aparecem nas propostas.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | [`Escritorio`] e os dados conferidos |
//! | repositório | [`repositorio`] | o SQL da tabela `escritorio` ([`RepositorioEscritorio`]) |
//! | serviço | este arquivo | ler e salvar (com validação) |

pub mod modelo;
pub mod repositorio;

pub use modelo::{Escritorio, EscritorioConferido};
pub use repositorio::RepositorioEscritorio;

use eng_plataforma::erro::Resultado;
use eng_sistema::db::{auditar, opcional, validar_cnpj, validar_email, validar_uf, Db};

/// Os dados do escritório (vazios se ainda não preenchidos).
pub async fn ver(db: &Db) -> Resultado<Escritorio> {
    RepositorioEscritorio::ler(db).await
}

/// Confere os dados: CNPJ, UF, e-mail, telefone e a cidade (município oficial, como o IBGE escreve).
async fn conferir(db: &Db, mut d: Escritorio) -> Resultado<EscritorioConferido> {
    d.cnpj = match opcional(&d.cnpj) {
        Some(c) => Some(validar_cnpj(&c)?),
        None => None,
    };
    d.uf = validar_uf(&d.uf)?;
    d.email = validar_email(&d.email)?;
    d.telefone = crate::empresa::validar_telefone("telefone", &d.telefone)?;
    let mut municipio_ibge = None;
    d.cidade = match opcional(&d.cidade) {
        Some(c) => {
            let m =
                crate::cadastros::validar_municipio(db, &c, d.uf.as_deref().unwrap_or("")).await?;
            d.uf = Some(m.uf.clone());
            municipio_ibge = Some(m.codigo_ibge);
            Some(m.nome)
        }
        None => None,
    };
    d.custo_hora = d.custo_hora.filter(|c| *c > rust_decimal::Decimal::ZERO);
    Ok(EscritorioConferido {
        dados: d,
        municipio_ibge,
    })
}

/// Salva os dados do escritório (auditado).
pub async fn salvar(db: &Db, d: Escritorio) -> Resultado<Escritorio> {
    let c = conferir(db, d).await?;
    let mut tx = db.begin().await?;
    let antigo = RepositorioEscritorio::travar(&mut tx).await?;
    RepositorioEscritorio::gravar(&mut tx, &c).await?;
    let novo = RepositorioEscritorio::travar(&mut tx).await?;
    auditar(
        &mut tx,
        "escritorio",
        1,
        "editar",
        Some(&antigo),
        Some(&novo),
    )
    .await?;
    tx.commit().await?;
    Ok(novo)
}
