//! Repositório do lead: leitura, eventos, mensagens e as gravações feitas pelas telas.

#![allow(clippy::type_complexity)]

use super::*;

/// Todo o SQL dos leads (a linha do lead, os eventos, as fontes, as mensagens e o "não contatar").
pub struct Leads;

impl Repositorio for Leads {
    type Entidade = Lead;
    const TABELA: &'static str = "campanha_lead";
    const NOME: &'static str = "Lead";
    const APELIDO: &'static str = "l";
    const SELECT: &'static str = "SELECT l.id, l.campanha_id, l.cnpj, l.razao_social, l.nome_fantasia, l.cnae, l.cnae_descricao, \
        l.endereco, l.bairro, l.cep, l.cidade, l.uf, l.porte, l.capital_social, l.data_abertura, l.matriz, l.telefone1, l.telefone2, \
        l.email, l.socios, l.prioridade, l.etapa, l.nota, l.aderencia_ia, l.resumo, l.pontos, l.justificativa, l.servicos_sugeridos, \
        l.decisor, l.site, l.contatos, l.erro, l.tentativas, l.urgente, l.forcar_mensagens, l.pesquisado_em, l.mensagens_em, \
        l.contatado_em, l.motivo_descarte, l.empresa_id, l.oportunidade_id, l.notas, l.respondeu, l.ultimo_resultado, l.validacao, \
        l.contatos_validos, l.validado_em, l.criado_em, l.atualizado_em FROM campanha_lead l";
}

/// O que o engenheiro preencheu na pesquisa feita à mão.
pub struct PesquisaManual {
    /// Site.
    pub site: Option<String>,
    /// O que a empresa faz.
    pub resumo: Option<String>,
    /// Anotações livres.
    pub notas: Option<String>,
    /// Nota 0–100 dada pelo engenheiro.
    pub nota: Option<i32>,
    /// Quem decide a compra.
    pub decisor: Option<String>,
    /// Contatos achados.
    pub contatos: crate::pesquisa::Contatos,
}

impl Leads {
    /// A página de leads com filtro e o total.
    pub async fn listar(db: &Db, f: &FiltroLead) -> Resultado<(Vec<LeadLista>, i64)> {
        let (lim, off) = db::limites(f.limite.or(Some(50)), f.pagina);
        let mut q = QueryBuilder::new("SELECT COUNT(*) FROM campanha_lead l");
        filtrar_leads(&mut q, f);
        let total: i64 = q.build_query_scalar().fetch_one(db).await?;
        let mut q = QueryBuilder::new(
            "SELECT l.id, l.campanha_id, l.cnpj, l.razao_social, l.nome_fantasia, l.cidade, l.uf, l.cnae_descricao, l.porte, \
             l.prioridade, l.etapa, l.nota, l.telefone1, l.email, l.site, l.erro, l.tentativas, l.validacao, \
             (SELECT COUNT(*) FROM lead_mensagem x WHERE x.lead_id=l.id) AS mensagens, l.urgente, l.atualizado_em FROM campanha_lead l",
        );
        filtrar_leads(&mut q, f);
        q.push(match f.ordem.as_deref() {
            Some("nota") => " ORDER BY l.nota IS NULL, l.nota DESC, l.prioridade DESC",
            Some("recentes") => " ORDER BY l.atualizado_em DESC",
            Some("nome") => " ORDER BY COALESCE(NULLIF(l.nome_fantasia,''), l.razao_social)",
            Some("cidade") => " ORDER BY l.uf, l.cidade, l.prioridade DESC",
            _ => " ORDER BY l.prioridade DESC, l.id",
        });
        q.push(" LIMIT ")
            .push_bind(lim)
            .push(" OFFSET ")
            .push_bind(off);
        Ok((q.build_query_as().fetch_all(db).await?, total))
    }

    /// Os ids dos leads que casam com o filtro (para o trabalho em lote), na ordem de prioridade.
    pub async fn ids_do_filtro(db: &Db, f: &FiltroLead, maximo: i64) -> Resultado<Vec<i64>> {
        let mut q = QueryBuilder::new("SELECT l.id FROM campanha_lead l");
        filtrar_leads(&mut q, f);
        q.push(" ORDER BY l.prioridade DESC, l.id LIMIT ")
            .push_bind(maximo);
        Ok(q.build_query_scalar().fetch_all(db).await?)
    }

    /// Os leads completos que casam com o filtro (para exportar), na ordem de prioridade.
    pub async fn completos_do_filtro(db: &Db, f: &FiltroLead, maximo: i64) -> Resultado<Vec<Lead>> {
        let mut q = QueryBuilder::new(Self::SELECT);
        filtrar_leads(&mut q, f);
        q.push(" ORDER BY l.prioridade DESC, l.id LIMIT ")
            .push_bind(maximo);
        Ok(q.build_query_as().fetch_all(db).await?)
    }

    /// Os erros da fila da campanha agrupados pelo motivo: (grupo, um exemplo, quantos, quantos
    /// já desistiram depois de três tentativas).
    pub async fn grupos_de_erro(
        db: &Db,
        campanha_id: i64,
    ) -> Resultado<Vec<(String, String, i64, i64)>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {SQL_TIPO_DO_ERRO} AS grupo, MIN(l.erro) AS exemplo, COUNT(*) AS n, \
             CAST(SUM(CASE WHEN l.tentativas>=3 THEN 1 ELSE 0 END) AS BIGINT) AS parados \
             FROM campanha_lead l WHERE l.campanha_id=$1 AND l.erro IS NOT NULL \
             AND l.etapa NOT IN ('descartado','convertido') GROUP BY 1 ORDER BY 3 DESC LIMIT 30"
        ))
        .bind(campanha_id)
        .fetch_all(db)
        .await?)
    }

    /// Marca (só lead na fila) ou desmarca o lead como urgente: vai na frente da fila.
    pub async fn marcar_urgente(tx: &mut Tx<'_>, id: i64, urgente: bool) -> Resultado<bool> {
        let r = sqlx::query(
            "UPDATE campanha_lead SET urgente=$1 WHERE id=$2 AND urgente<>$1 AND (NOT $1 OR etapa='novo')",
        )
        .bind(urgente)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// As fontes lidas na pesquisa do lead (o texto cortado em 3000 letras).
    pub async fn fontes(db: &Db, lead_id: i64) -> Resultado<Vec<FonteLead>> {
        Ok(sqlx::query_as(
            "SELECT id, ordem, tipo, url, titulo, LEFT(texto, 3000) AS texto, coletado_em FROM lead_fonte WHERE lead_id=$1 ORDER BY ordem, id",
        )
        .bind(lead_id)
        .fetch_all(db)
        .await?)
    }

    /// Tipo, URL, título e texto inteiro das fontes do lead (para o Raio-X).
    pub async fn fontes_completas(
        tx: &mut Tx<'_>,
        lead_id: i64,
    ) -> Resultado<Vec<(String, String, Option<String>, Option<String>)>> {
        Ok(sqlx::query_as(
            "SELECT tipo, url, titulo, texto FROM lead_fonte WHERE lead_id=$1 ORDER BY ordem, id",
        )
        .bind(lead_id)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// A linha do tempo do lead, da mais nova.
    pub async fn eventos(db: &Db, lead_id: i64) -> Resultado<Vec<Evento>> {
        Ok(sqlx::query_as(
            "SELECT id, tipo, canal, descricao, criado_em FROM lead_evento WHERE lead_id=$1 ORDER BY id DESC",
        )
        .bind(lead_id)
        .fetch_all(db)
        .await?)
    }

    /// O lead anterior (`antes`) ou o próximo na ordem de prioridade da campanha.
    pub async fn vizinho(db: &Db, lead: &Lead, antes: bool) -> Resultado<Option<i64>> {
        let sql = if antes {
            "SELECT id FROM campanha_lead WHERE campanha_id=$1 AND (prioridade, -id) > ($2, $3) \
             ORDER BY prioridade ASC, id DESC LIMIT 1"
        } else {
            "SELECT id FROM campanha_lead WHERE campanha_id=$1 AND (prioridade, -id) < ($2, $3) \
             ORDER BY prioridade DESC, id ASC LIMIT 1"
        };
        Ok(sqlx::query_scalar(sql)
            .bind(lead.campanha_id)
            .bind(lead.prioridade)
            .bind(-lead.id)
            .fetch_optional(db)
            .await?)
    }

    /// As mensagens do lead, na ordem dos canais.
    pub async fn mensagens(db: &Db, lead_id: i64) -> Resultado<Vec<Mensagem>> {
        Ok(sqlx::query_as(
            "SELECT id, lead_id, canal, assunto, conteudo, status, editada, pela_ia, gerada_em, enviada_em FROM lead_mensagem \
             WHERE lead_id=$1 ORDER BY array_position(ARRAY['whatsapp', 'email', 'ligacao', 'visita']::text[], canal::text)",
        )
        .bind(lead_id)
        .fetch_all(db)
        .await?)
    }

    /// Anota um acontecimento na linha do tempo do lead.
    pub async fn registrar_evento(
        tx: &mut Tx<'_>,
        lead_id: i64,
        tipo: &str,
        canal: Option<&str>,
        descricao: &str,
    ) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO lead_evento (lead_id, tipo, canal, descricao) VALUES ($1, $2, $3, $4)",
        )
        .bind(lead_id)
        .bind(tipo)
        .bind(canal)
        .bind(descricao)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Grava a etapa.
    pub async fn gravar_etapa(tx: &mut Tx<'_>, id: i64, etapa: EtapaLead) -> Resultado<()> {
        sqlx::query("UPDATE campanha_lead SET etapa=$1 WHERE id=$2")
            .bind(etapa.as_str())
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Anota o motivo do descarte (sai das filas de urgência).
    pub async fn anotar_descarte(tx: &mut Tx<'_>, id: i64, motivo: Option<&str>) -> Resultado<()> {
        sqlx::query("UPDATE campanha_lead SET motivo_descarte=$1, urgente=FALSE, forcar_mensagens=FALSE WHERE id=$2")
            .bind(motivo)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Põe o CNPJ na lista de não contatar.
    pub async fn nao_contatar(tx: &mut Tx<'_>, cnpj: &str, motivo: &str) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO nao_contatar (cnpj, motivo) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        )
        .bind(cnpj)
        .bind(motivo)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Tira o CNPJ da lista de não contatar.
    pub async fn liberar_contato(tx: &mut Tx<'_>, cnpj: &str) -> Resultado<()> {
        sqlx::query("DELETE FROM nao_contatar WHERE cnpj=$1")
            .bind(cnpj)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Volta para a fila, com urgência e sem o erro.
    pub async fn reprocessar(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE campanha_lead SET tentativas=0, erro=NULL, urgente=TRUE, motivo_descarte=NULL WHERE id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Pede mensagens com urgência (mesmo abaixo da nota mínima).
    pub async fn pedir_mensagens(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE campanha_lead SET forcar_mensagens=TRUE, urgente=TRUE WHERE id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Anota que as mensagens foram feitas agora.
    pub async fn marcar_mensagens_feitas(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE campanha_lead SET mensagens_em=LOCALTIMESTAMP(3), forcar_mensagens=FALSE WHERE id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// A mensagem do canal como está (assunto, texto, se foi a IA que escreveu, se já foi editada),
    /// travada para a correção.
    pub async fn mensagem_atual(
        tx: &mut Tx<'_>,
        lead_id: i64,
        canal: Canal,
    ) -> Resultado<Option<(Option<String>, String, bool, bool)>> {
        Ok(sqlx::query_as(
            "SELECT assunto, conteudo, pela_ia, editada FROM lead_mensagem WHERE lead_id=$1 AND canal=$2 FOR UPDATE",
        )
        .bind(lead_id)
        .bind(canal.as_str())
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// Grava a mensagem do canal escrita pelo engenheiro (a já enviada continua enviada).
    pub async fn gravar_mensagem_editada(
        tx: &mut Tx<'_>,
        lead_id: i64,
        canal: Canal,
        assunto: Option<String>,
        conteudo: &str,
    ) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO lead_mensagem (lead_id, canal, assunto, conteudo, status, editada) VALUES ($1, $2, $3, $4, 'rascunho', TRUE) \
             ON CONFLICT (lead_id, canal) DO UPDATE SET assunto=EXCLUDED.assunto, conteudo=EXCLUDED.conteudo, editada=TRUE, \
             status=CASE WHEN lead_mensagem.status='enviada' THEN 'enviada' ELSE 'rascunho' END",
        )
        .bind(lead_id)
        .bind(canal.as_str())
        .bind(assunto)
        .bind(conteudo)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Anota que a pesquisa foi feita agora (a nota começa pela prioridade).
    pub async fn marcar_pesquisado(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE campanha_lead SET pesquisado_em=LOCALTIMESTAMP(3), erro=NULL, nota=COALESCE(nota, prioridade) WHERE id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava a pesquisa feita à mão.
    pub async fn gravar_pesquisa_manual(
        tx: &mut Tx<'_>,
        id: i64,
        p: &PesquisaManual,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE campanha_lead SET site=$1, resumo=$2, notas=$3, nota=COALESCE($4, nota), decisor=$5, contatos=$6 WHERE id=$7",
        )
        .bind(&p.site)
        .bind(&p.resumo)
        .bind(&p.notas)
        .bind(p.nota)
        .bind(&p.decisor)
        .bind(Json(&p.contatos))
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// As mensagens em rascunho ficam aprovadas.
    pub async fn aprovar_mensagens(tx: &mut Tx<'_>, lead_id: i64) -> Resultado<()> {
        sqlx::query(
            "UPDATE lead_mensagem SET status='aprovada' WHERE lead_id=$1 AND status='rascunho'",
        )
        .bind(lead_id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Anota o contato feito (a primeira vez fica) e o último resultado.
    pub async fn anotar_contato(
        tx: &mut Tx<'_>,
        id: i64,
        respondeu: bool,
        resultado: &str,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE campanha_lead SET contatado_em=COALESCE(contatado_em, LOCALTIMESTAMP(3)), \
             respondeu=respondeu OR $1, ultimo_resultado=$2 WHERE id=$3",
        )
        .bind(respondeu)
        .bind(resultado)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// A mensagem do canal foi enviada agora.
    pub async fn marcar_mensagem_enviada(
        tx: &mut Tx<'_>,
        lead_id: i64,
        canal: &str,
    ) -> Resultado<()> {
        sqlx::query("UPDATE lead_mensagem SET status='enviada', enviada_em=LOCALTIMESTAMP(3) WHERE lead_id=$1 AND canal=$2")
            .bind(lead_id)
            .bind(canal)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Liga o lead convertido à empresa e à oportunidade.
    pub async fn ligar_conversao(
        tx: &mut Tx<'_>,
        id: i64,
        empresa_id: i64,
        oportunidade_id: i64,
    ) -> Resultado<()> {
        sqlx::query("UPDATE campanha_lead SET empresa_id=$1, oportunidade_id=$2 WHERE id=$3")
            .bind(empresa_id)
            .bind(oportunidade_id)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava a análise da IA (aderência, nota, resumo, justificativa e pontos).
    pub async fn gravar_analise(
        db: &Db,
        id: i64,
        aderencia: i32,
        nota: i32,
        resumo: &str,
        justificativa: Option<&str>,
        pontos: &[String],
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE campanha_lead SET aderencia_ia=$1, nota=$2, resumo=$3, justificativa=$4, pontos=$5 WHERE id=$6",
        )
        .bind(aderencia)
        .bind(nota)
        .bind(resumo)
        .bind(justificativa)
        .bind(Json(pontos))
        .bind(id)
        .execute(db)
        .await?;
        Ok(())
    }
}

/// O grupo do erro da fila: o começo da mensagem (até o primeiro ": "), sem endereços nem
/// números, para juntar os leads que falharam pelo mesmo motivo.
pub const SQL_TIPO_DO_ERRO: &str =
    "btrim(regexp_replace(regexp_replace(left(split_part(l.erro, ': ', 1), 120), \
     'https?://[^ ]+', '(site)', 'g'), '[0-9]+', '#', 'g'))";

/// Celular (DDD + 9 + 8 dígitos), que pode ter WhatsApp.
const CELULAR: &str = "'^[0-9]{2}9[0-9]{8}$'";

/// O contato do lead: o escolhido pela validação; sem validação, o da pesquisa ou o da Receita
/// (o mesmo critério de `whatsapp_do_lead`, `email_do_lead` e `telefone_do_lead`).
fn sql_tem_contato(tipo: &str) -> String {
    let bruto = match tipo {
        "whatsapp" => format!(
            "jsonb_array_length(COALESCE(l.contatos->'whatsapp','[]'::jsonb))>0 OR l.telefone1 ~ {CELULAR} OR l.telefone2 ~ {CELULAR}"
        ),
        "email" => "jsonb_array_length(COALESCE(l.contatos->'emails','[]'::jsonb))>0 OR l.email IS NOT NULL".into(),
        _ => "l.telefone1 IS NOT NULL OR l.telefone2 IS NOT NULL OR jsonb_array_length(COALESCE(l.contatos->'telefones','[]'::jsonb))>0".into(),
    };
    let campo = match tipo {
        "whatsapp" => "whatsapp",
        "email" => "email",
        _ => "telefone",
    };
    // COALESCE: comparação com coluna vazia dá NULL, e NOT NULL não vira verdadeiro
    format!("COALESCE(l.contatos_validos->>'{campo}' IS NOT NULL OR (l.contatos_validos IS NULL AND ({bruto})), FALSE)")
}

/// O WHERE da lista de leads.
fn filtrar_leads(q: &mut QueryBuilder<'_, Postgres>, f: &FiltroLead) {
    q.push(" WHERE 1=1");
    if let Some(c) = f.campanha_id {
        q.push(" AND l.campanha_id=").push_bind(c);
    }
    if let Some(e) = f.etapa {
        q.push(" AND l.etapa=").push_bind(e.as_str());
    }
    if let Some(ids) = f.ids.as_ref().filter(|v| !v.is_empty()) {
        q.push(" AND l.id = ANY(").push_bind(ids.clone()).push(")");
    }
    if let Some(n) = f.nota_min {
        q.push(" AND l.nota>=").push_bind(n);
    }
    if let Some(n) = f.nota_max {
        q.push(" AND l.nota<=").push_bind(n);
    }
    if f.com_erro {
        q.push(" AND l.erro IS NOT NULL AND l.tentativas>=3 AND l.etapa IN ('novo','pesquisado')");
    }
    if let Some(t) = db::opcional(&f.erro_tipo) {
        q.push(format!(" AND l.erro IS NOT NULL AND {SQL_TIPO_DO_ERRO}="))
            .push_bind(t);
    }
    filtrar_validacao(q, f.validacao.as_deref());
    filtrar_cadastro(q, f);
    filtrar_pesquisa(q, f);
    if let Some(t) = db::opcional(&f.texto) {
        let like = db::padrao_like(&t);
        q.push(" AND (eng_norm(l.razao_social) LIKE ")
            .push_bind(like.clone())
            .push(" OR eng_norm(l.nome_fantasia) LIKE ")
            .push_bind(like.clone())
            .push(" OR eng_norm(l.cidade) LIKE ")
            .push_bind(like)
            .push(" OR l.cnpj=")
            .push_bind(db::normalizar_cnpj(&t))
            .push(")");
    }
}

/// A situação da validação ("pendente" = nunca validado; "problema" junta as fechadas).
fn filtrar_validacao(q: &mut QueryBuilder<'_, Postgres>, v: Option<&str>) {
    match v {
        Some("pendente") => {
            q.push(" AND l.validado_em IS NULL");
        }
        Some("problema") => {
            q.push(" AND l.validacao IN ('problema','fechada')");
        }
        Some(x) if !x.is_empty() => {
            q.push(" AND l.validacao=").push_bind(x.to_string());
        }
        _ => {}
    }
}

/// O que vem da Receita: UF, cidade, porte, CNAE e o contato que o lead tem.
fn filtrar_cadastro(q: &mut QueryBuilder<'_, Postgres>, f: &FiltroLead) {
    if let Some(ufs) = f.ufs.as_ref().filter(|v| !v.is_empty()) {
        let ufs: Vec<String> = ufs.iter().map(|u| u.trim().to_uppercase()).collect();
        q.push(" AND l.uf = ANY(").push_bind(ufs).push(")");
    }
    if let Some(c) = db::opcional(&f.cidade) {
        q.push(" AND eng_norm(l.cidade) LIKE ")
            .push_bind(db::padrao_like(&c));
    }
    if let Some(p) = f.portes.as_ref().filter(|v| !v.is_empty()) {
        q.push(" AND l.porte = ANY(").push_bind(p.clone()).push(")");
    }
    let cnae = f
        .cnae
        .as_deref()
        .map(eng_plataforma::texto::so_digitos)
        .unwrap_or_default();
    if !cnae.is_empty() {
        q.push(" AND lpad(l.cnae::text, 7, '0') LIKE ")
            .push_bind(format!("{cnae}%"));
    }
    match f.contato.as_deref() {
        Some(t @ ("whatsapp" | "email" | "telefone")) => {
            q.push(format!(" AND {}", sql_tem_contato(t)));
        }
        Some("nenhum") => {
            q.push(format!(
                " AND NOT {} AND NOT {} AND NOT {}",
                sql_tem_contato("whatsapp"),
                sql_tem_contato("email"),
                sql_tem_contato("telefone")
            ));
        }
        _ => {}
    }
}

/// O que veio da pesquisa e do contato: site, Raio-X, resposta, idade da pesquisa, urgência.
fn filtrar_pesquisa(q: &mut QueryBuilder<'_, Postgres>, f: &FiltroLead) {
    match f.com_site {
        Some(true) => {
            q.push(" AND NULLIF(l.site,'') IS NOT NULL");
        }
        Some(false) => {
            q.push(" AND NULLIF(l.site,'') IS NULL");
        }
        None => {}
    }
    if let Some(r) = f.respondeu {
        q.push(" AND l.respondeu=").push_bind(r);
    }
    if let Some(r) = db::opcional(&f.ultimo_resultado) {
        q.push(" AND l.ultimo_resultado=").push_bind(r);
    }
    if let Some(u) = f.urgente {
        q.push(" AND l.urgente=").push_bind(u);
    }
    if let Some(d) = f.pesquisa_dias.filter(|d| *d >= 0) {
        q.push(" AND l.pesquisado_em < LOCALTIMESTAMP(3) - make_interval(days => ")
            .push_bind(d)
            .push(")");
    }
    match f.raio_x.as_deref() {
        Some("com") => {
            q.push(" AND EXISTS (SELECT 1 FROM raio_x r WHERE r.lead_id=l.id)");
        }
        Some("sem") => {
            q.push(" AND NOT EXISTS (SELECT 1 FROM raio_x r WHERE r.lead_id=l.id)");
        }
        Some("falhou") => {
            q.push(" AND EXISTS (SELECT 1 FROM raio_x r WHERE r.lead_id=l.id AND r.dados->'consultas' @> '[{\"situacao\":\"falhou\"}]'::jsonb)");
        }
        _ => {}
    }
    if let Some(t) = db::opcional(&f.tema) {
        q.push(" AND EXISTS (SELECT 1 FROM raio_x r WHERE r.lead_id=l.id AND r.dados->'necessidades' @> jsonb_build_array(jsonb_build_object('tema', ")
            .push_bind(t)
            .push(")))");
    }
    if let Some(s) = f.servico_id {
        q.push(" AND EXISTS (SELECT 1 FROM raio_x r WHERE r.lead_id=l.id AND r.dados->'servicos' @> jsonb_build_array(jsonb_build_object('servico_id', ")
            .push_bind(s)
            .push(")))");
    }
}
