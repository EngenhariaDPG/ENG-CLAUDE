//! Catálogo de serviços: preço base, checklist padrão e documentos obrigatórios.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | o serviço, os pacotes e a conferência dos dados |
//! | repositório | [`repositorio`] | todo o SQL do catálogo ([`Servicos`]) |
//! | serviço | este arquivo | salvar, listar, buscar, arquivar |
//! | temas | [`temas`] | vocabulário de temas do Raio-X que cada serviço atende (ADR 0026) |
//! | do ERP | [`erp`], [`erp_repositorio`] | a cópia do catálogo do Eng ERP e a conferência (2.44) |

pub mod erp;
pub mod exigencias;
pub mod modelo;
pub mod nr4;
pub mod repositorio;
pub mod erp_repositorio;
pub mod temas;

pub use modelo::{limpar_lista, DadosPacote, DadosServico, Pacote, Servico};
pub use repositorio::{ServicoConferido, Servicos};

use eng_plataforma::erro::Resultado;
use eng_plataforma::Repositorio;
use eng_sistema::db::{auditar, obrigatorio, opcional, Db, Tx};

/// Completa pacotes, relacionados e motivos dos serviços.
async fn completar(db: &Db, lista: &mut [Servico]) -> Resultado<()> {
    if lista.is_empty() {
        return Ok(());
    }
    let pacotes = Servicos::pacotes(db).await?;
    let rel = Servicos::relacionados(db).await?;
    let mot = Servicos::motivos(db).await?;
    for s in lista.iter_mut() {
        s.pacotes = pacotes
            .iter()
            .filter(|p| p.servico_id == s.id)
            .cloned()
            .collect();
        s.relacionados = rel.iter().filter(|r| r.0 == s.id).map(|r| r.1).collect();
        s.motivos = mot.iter().filter(|r| r.0 == s.id).map(|r| r.1).collect();
    }
    Ok(())
}

/// Cria ou edita o serviço (nome sem repetir); pacotes, relacionados e motivos são trocados só
/// se vierem.
pub async fn salvar(db: &Db, id: Option<i64>, d: DadosServico) -> Resultado<Servico> {
    let nome = eng_base::cadastros::limpar_nome(&obrigatorio("nome", "Nome", &d.nome)?);
    if let Some((_, existente)) =
        eng_base::cadastros::nome_existente(db, "servico_catalogo", "nome", &nome, id, false)
            .await?
    {
        return Err(eng_base::cadastros::ja_existe(
            "nome",
            "o serviço",
            &existente,
        ));
    }
    let unidade = opcional(&d.unidade).unwrap_or_else(|| "serviço".into());
    let preco = d.conferir()?;
    let checklist = limpar_lista(&d.checklist_padrao);
    let docs = limpar_lista(&d.docs_obrigatorios);
    let conferido = ServicoConferido {
        nome: &nome,
        unidade: &unidade,
        preco,
        exige_art: d.exige_art,
        recorrente: d.recorrente,
        checklist: &checklist,
        docs: &docs,
        descricao: opcional(&d.descricao_padrao),
        validade_meses: d.validade_meses,
    };
    let mut tx = db.begin().await?;
    let (id, acao) = match id {
        None => (Servicos::inserir(&mut tx, &conferido).await?, "criar"),
        Some(id) => {
            Servicos::atualizar(&mut tx, id, &conferido).await?;
            (id, "editar")
        }
    };
    if let Some(ps) = &d.pacotes {
        Servicos::trocar_pacotes(&mut tx, id, ps).await?;
    }
    if let Some(rs) = &d.relacionados {
        Servicos::trocar_relacionados(&mut tx, id, rs).await?;
    }
    if let Some(ms) = &d.motivos {
        Servicos::trocar_motivos(&mut tx, id, ms).await?;
    }
    if let Some(ts) = &d.temas {
        Servicos::trocar_temas(&mut tx, id, &temas::so_temas_validos(ts)).await?;
    }
    let s = Servicos::travar(&mut tx, id).await?;
    auditar(&mut tx, "servico_catalogo", id, acao, None::<&()>, Some(&s)).await?;
    tx.commit().await?;
    buscar(db, id).await
}

/// Os serviços ligados ao motivo de compra passam a ser estes (quem salva o motivo chama, na
/// transação dele, que audita).
pub async fn trocar_servicos_do_motivo_tx(
    tx: &mut Tx<'_>,
    motivo_id: i64,
    servicos: &[i64],
) -> Resultado<()> {
    Servicos::trocar_servicos_do_motivo(tx, motivo_id, servicos).await
}

/// Liga o motivo de compra ao serviço (sugestão da IA aceita). Audita.
pub async fn ligar_motivo(db: &Db, servico_id: i64, motivo_id: i64) -> Resultado<()> {
    let mut tx = db.begin().await?;
    Servicos::ligar_motivo(&mut tx, servico_id, motivo_id).await?;
    auditar(
        &mut tx,
        "servico_catalogo",
        servico_id,
        "ligar_motivo",
        None::<&()>,
        Some(&serde_json::json!({ "motivo_id": motivo_id })),
    )
    .await?;
    tx.commit().await.map_err(Into::into)
}

/// Os serviços por nome (os arquivados também, se pedido), completos.
pub async fn listar(db: &Db, incluir_arquivados: bool) -> Resultado<Vec<Servico>> {
    let mut v = Servicos::listar(db, incluir_arquivados).await?;
    completar(db, &mut v).await?;
    Ok(v)
}

/// O serviço `id`, completo.
pub async fn buscar(db: &Db, id: i64) -> Resultado<Servico> {
    let mut v = vec![Servicos::buscar(db, id).await?];
    completar(db, &mut v).await?;
    Ok(v.remove(0))
}

/// Arquiva o serviço (continua guardado).
pub async fn arquivar(db: &Db, id: i64) -> Resultado<()> {
    Servicos::arquivar(db, id).await
}
