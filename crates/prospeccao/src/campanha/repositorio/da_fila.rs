//! Gravações automáticas do lead: fila (pesquisa e mensagens), validação dos contatos e respostas por e-mail.

#![allow(clippy::type_complexity)]

use super::*;

/// O que a fila apurou na pesquisa do lead (Receita, internet e IA).
pub struct PesquisaFeita<'a> {
    /// O que a empresa faz (só quando a IA respondeu)
    pub resumo: Option<String>,
    /// Pontos que a pesquisa achou.
    pub pontos: Vec<String>,
    /// Aderência dada pela IA.
    pub aderencia: Option<i32>,
    /// Nota final.
    pub nota: i32,
    /// Por que a nota.
    pub justificativa: Option<String>,
    /// Serviços do catálogo que combinam.
    pub servicos: Vec<String>,
    /// Quem decide a compra.
    pub decisor: Option<String>,
    /// Site.
    pub site: Option<String>,
    /// Contatos achados.
    pub contatos: &'a crate::pesquisa::Contatos,
    /// Continua urgente (para escrever as mensagens logo em seguida).
    pub urgente: bool,
    /// A nota passou do mínimo: a fila escreve as mensagens.
    pub pede_mensagens: bool,
}

/// O site cabe em 300 caracteres na tabela.
fn site_curto(site: Option<&String>) -> Option<String> {
    site.map(|s| s.chars().take(300).collect())
}

/// Gravações da fila das campanhas (pesquisa e mensagens geradas).
impl Leads {
    /// Quem ficou "pesquisando" numa sessão interrompida volta para a fila.
    pub async fn devolver_interrompidos(db: &Db) -> Resultado<()> {
        sqlx::query("UPDATE campanha_lead SET etapa='novo' WHERE etapa='pesquisando'")
            .execute(db)
            .await?;
        Ok(())
    }

    /// O próximo lead da fila: urgentes, depois os que só esperam mensagens, depois a prioridade.
    pub async fn proximo_da_fila(db: &Db) -> Resultado<Option<i64>> {
        // o lead que a fila pode pegar: campanha ativa (ou lead urgente), menos de três tentativas
        let r: Option<(i64,)> = sqlx::query_as(
            "SELECT l.id FROM campanha_lead l JOIN campanha c ON c.id=l.campanha_id \
             WHERE (c.status='ativa' OR l.urgente) AND c.arquivado_em IS NULL AND l.tentativas < 3 \
             AND (l.etapa='novo' OR (l.etapa='pesquisado' AND l.forcar_mensagens)) \
             ORDER BY l.urgente DESC, (l.etapa='pesquisado') DESC, l.prioridade DESC, l.id LIMIT 1",
        )
        .fetch_optional(db)
        .await?;
        Ok(r.map(|x| x.0))
    }

    /// Quantos leads esperam na fila (todas as campanhas ativas).
    pub async fn pendentes_na_fila(db: &Db) -> Resultado<i64> {
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM campanha_lead l JOIN campanha c ON c.id=l.campanha_id \
             WHERE (c.status='ativa' OR l.urgente) AND c.arquivado_em IS NULL AND l.tentativas < 3 \
             AND (l.etapa IN ('novo','pesquisando') OR (l.etapa='pesquisado' AND l.forcar_mensagens))",
        )
        .fetch_one(db)
        .await?;
        Ok(n)
    }

    /// Reserva o lead novo para a pesquisa; falso se outro já pegou.
    pub async fn comecar_pesquisa(db: &Db, id: i64) -> Resultado<bool> {
        let r = sqlx::query(
            "UPDATE campanha_lead SET etapa='pesquisando', tentativas=tentativas+1 WHERE id=$1 AND etapa='novo'",
        )
        .bind(id)
        .execute(db)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// A pesquisa falhou: volta para a fila com o erro (a tentativa já contou).
    pub async fn falhou_a_pesquisa(db: &Db, id: i64, erro: &str) -> Resultado<()> {
        sqlx::query("UPDATE campanha_lead SET etapa='novo', erro=$1, urgente=FALSE WHERE id=$2")
            .bind(erro)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    /// As mensagens falharam: conta a tentativa e anota o erro.
    pub async fn falharam_as_mensagens(db: &Db, id: i64, erro: &str) -> Resultado<()> {
        sqlx::query(
            "UPDATE campanha_lead SET erro=$1, tentativas=tentativas+1, urgente=FALSE WHERE id=$2",
        )
        .bind(erro)
        .bind(id)
        .execute(db)
        .await?;
        Ok(())
    }

    /// Troca as fontes do lead pelas da coleta e guarda o site e os contatos achados.
    pub async fn gravar_coleta(
        db: &Db,
        id: i64,
        coleta: &crate::pesquisa::Coleta,
    ) -> Resultado<()> {
        let mut tx = db.begin().await?;
        sqlx::query("DELETE FROM lead_fonte WHERE lead_id=$1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        for (i, f) in coleta.fontes.iter().enumerate() {
            sqlx::query("INSERT INTO lead_fonte (lead_id, ordem, tipo, url, titulo, texto) VALUES ($1, $2, $3, $4, $5, $6)")
                .bind(id)
                .bind(i as i32 + 1)
                .bind(&f.tipo)
                .bind(f.url.chars().take(1000).collect::<String>())
                .bind(f.titulo.chars().take(300).collect::<String>())
                .bind(&f.texto)
                .execute(&mut *tx)
                .await?;
        }
        sqlx::query("UPDATE campanha_lead SET site=COALESCE($1, site), contatos=$2 WHERE id=$3")
            .bind(site_curto(coleta.site.as_ref()))
            .bind(Json(&coleta.contatos))
            .bind(id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Grava o resultado da pesquisa: o lead passa a "pesquisado" e o erro some.
    pub async fn gravar_pesquisa(db: &Db, id: i64, p: &PesquisaFeita<'_>) -> Resultado<()> {
        sqlx::query(
            "UPDATE campanha_lead SET etapa='pesquisado', resumo=COALESCE($1, resumo), pontos=$2, aderencia_ia=$3, nota=$4, \
             justificativa=$5, servicos_sugeridos=$6, decisor=$7, site=COALESCE($8, site), contatos=$9, pesquisado_em=LOCALTIMESTAMP(3), \
             erro=NULL, tentativas=0, urgente=$10, forcar_mensagens=(forcar_mensagens OR $11) WHERE id=$12",
        )
        .bind(&p.resumo)
        .bind(Json(&p.pontos))
        .bind(p.aderencia)
        .bind(p.nota)
        .bind(&p.justificativa)
        .bind(Json(&p.servicos))
        .bind(&p.decisor)
        .bind(site_curto(p.site.as_ref()))
        .bind(Json(p.contatos))
        .bind(p.urgente)
        .bind(p.pede_mensagens)
        .bind(id)
        .execute(db)
        .await?;
        Ok(())
    }

    /// Grava a mensagem escrita pela fila como rascunho (substitui a do mesmo canal).
    pub async fn gravar_mensagem_gerada(
        db: &Db,
        lead_id: i64,
        canal: Canal,
        assunto: Option<&str>,
        conteudo: &str,
        pela_ia: bool,
    ) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO lead_mensagem (lead_id, canal, assunto, conteudo, status, editada, pela_ia) VALUES ($1, $2, $3, $4, 'rascunho', FALSE, $5) \
             ON CONFLICT (lead_id, canal) DO UPDATE SET assunto=EXCLUDED.assunto, conteudo=EXCLUDED.conteudo, status='rascunho', editada=FALSE, \
             pela_ia=EXCLUDED.pela_ia, gerada_em=LOCALTIMESTAMP(3), enviada_em=NULL",
        )
        .bind(lead_id)
        .bind(canal.as_str())
        .bind(assunto)
        .bind(conteudo)
        .bind(pela_ia)
        .execute(db)
        .await?;
        Ok(())
    }

    /// Sem modelo nem IA: a fila desiste das mensagens (o engenheiro escreve).
    pub async fn desistir_das_mensagens(db: &Db, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE campanha_lead SET forcar_mensagens=FALSE, urgente=FALSE WHERE id=$1")
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    /// As mensagens estão prontas para revisar.
    pub async fn mensagens_prontas(db: &Db, id: i64) -> Resultado<()> {
        sqlx::query(
            "UPDATE campanha_lead SET etapa='mensagens', mensagens_em=LOCALTIMESTAMP(3), forcar_mensagens=FALSE, urgente=FALSE, \
             erro=NULL, tentativas=0 WHERE id=$1",
        )
        .bind(id)
        .execute(db)
        .await?;
        Ok(())
    }
}

/// Gravações da validação dos contatos no lead.
impl Leads {
    /// Guarda o site achado no Maps, se o lead ainda não tem.
    pub async fn completar_site(db: &Db, id: i64, site: &str) -> Resultado<()> {
        sqlx::query("UPDATE campanha_lead SET site=$1 WHERE id=$2 AND site IS NULL")
            .bind(site.chars().take(300).collect::<String>())
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    /// Guarda o que a pesquisa leu no Google Maps (pela página), para a validação usar.
    pub async fn gravar_maps(
        db: &Db,
        id: i64,
        maps: &(impl serde::Serialize + Sync),
    ) -> Resultado<()> {
        sqlx::query("UPDATE campanha_lead SET maps=$1 WHERE id=$2")
            .bind(Json(maps))
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    /// Grava o resultado da validação (situação, contatos escolhidos e o Maps) com a data de agora.
    pub async fn gravar_validacao(
        db: &Db,
        id: i64,
        situacao: &str,
        escolhidos: &(impl serde::Serialize + Sync),
        maps: Option<&(impl serde::Serialize + Sync)>,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE campanha_lead SET validacao=$1, contatos_validos=$2, validado_em=LOCALTIMESTAMP(3), maps=$3 WHERE id=$4",
        )
        .bind(situacao)
        .bind(Json(escolhidos))
        .bind(maps.map(Json))
        .bind(id)
        .execute(db)
        .await?;
        Ok(())
    }

    /// Regrava a escolha dos contatos depois de uma mudança do engenheiro (a data da validação fica).
    pub async fn regravar_validacao(
        db: &Db,
        id: i64,
        situacao: &str,
        escolhidos: &(impl serde::Serialize + Sync),
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE campanha_lead SET validacao=$1, contatos_validos=$2, validado_em=COALESCE(validado_em, LOCALTIMESTAMP(3)) WHERE id=$3",
        )
        .bind(situacao)
        .bind(Json(escolhidos))
        .bind(id)
        .execute(db)
        .await?;
        Ok(())
    }

    /// Depois de 30 dias, o Maps guardado fica só com o identificador do lugar (termos do Google).
    pub async fn expirar_maps(db: &Db) -> Resultado<u64> {
        let r = sqlx::query(
            "UPDATE campanha_lead SET maps=jsonb_build_object('place_id', maps->'place_id', \
             'consultado_em', maps->'consultado_em', 'expirado', TRUE) \
             WHERE maps IS NOT NULL AND maps->'expirado' IS NULL \
             AND validado_em < LOCALTIMESTAMP - INTERVAL '30 day'",
        )
        .execute(db)
        .await?;
        Ok(r.rows_affected())
    }
}

/// Gravações do e-mail no lead.
impl Leads {
    /// O lead respondeu (por e-mail).
    pub async fn marcar_respondeu(db: &Db, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE campanha_lead SET respondeu=TRUE WHERE id=$1")
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }
}
