//! Repositório dos equipamentos: todo o SQL do schema `equipamento` (o tipo, o equipamento, a obra, a
//! estadia e os ajustes). O cliente (a locadora) só é lido do cadastro, pelo nome.

use crate::modelo::{Ajustes, CampoTipo, DadosEquipamento, DadosObra, DadosTipo, ItemChecklist};
use crate::periodicidade::{Periodicidade, Unidade};
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use sqlx::types::Json;
use std::collections::BTreeMap;

/// A periodicidade a partir das duas colunas.
fn periodicidade(numero: i32, unidade: &str) -> Resultado<Periodicidade> {
    Ok(Periodicidade {
        numero,
        unidade: Unidade::de_texto(unidade)?,
    })
}

// ------------------------------------------------------------------ tipo

/// O tipo de equipamento como está no banco, com quantos equipamentos em uso são dele.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaTipo {
    /// Id.
    pub id: i64,
    nome: String,
    campos: Json<Vec<CampoTipo>>,
    checklist: Json<Vec<ItemChecklist>>,
    periodicidade_numero: i32,
    periodicidade_unidade: String,
    modelo_id: Option<i64>,
    /// Arquivado em.
    pub arquivado_em: Option<NaiveDateTime>,
    /// Os equipamentos em uso deste tipo.
    pub equipamentos: i64,
}

impl LinhaTipo {
    /// A ficha.
    pub fn dados(&self) -> Resultado<DadosTipo> {
        Ok(DadosTipo {
            nome: self.nome.clone(),
            campos: self.campos.0.clone(),
            checklist: self.checklist.0.clone(),
            periodicidade: periodicidade(self.periodicidade_numero, &self.periodicidade_unidade)?,
            modelo_id: self.modelo_id,
        })
    }
}

const SELECT_TIPO: &str = "SELECT t.id, t.nome, t.campos, t.checklist, t.periodicidade_numero, t.periodicidade_unidade, \
    t.modelo_id, t.arquivado_em, (SELECT count(*) FROM equipamento.equipamento e WHERE e.tipo_id = t.id AND e.arquivado_em IS NULL) \
    AS equipamentos FROM equipamento.tipo t";

/// O SQL dos tipos de equipamento.
pub struct Tipos;

impl Tipos {
    /// Os tipos em uso (ou os arquivados), pelo nome.
    pub async fn listar(db: &Db, arquivados: bool) -> Resultado<Vec<LinhaTipo>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_TIPO} WHERE (t.arquivado_em IS NOT NULL) = $1 ORDER BY eng_norm(t.nome)"
        ))
        .bind(arquivados)
        .fetch_all(db)
        .await?)
    }

    /// O tipo `id`.
    pub async fn buscar(db: &Db, id: i64) -> Resultado<LinhaTipo> {
        sqlx::query_as(&format!("{SELECT_TIPO} WHERE t.id=$1"))
            .bind(id)
            .fetch_optional(db)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Tipo de equipamento".into()))
    }

    /// O tipo `id` travado até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<LinhaTipo> {
        sqlx::query_as(&format!("{SELECT_TIPO} WHERE t.id=$1 FOR UPDATE OF t"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Tipo de equipamento".into()))
    }

    /// Outro tipo em uso já tem este nome.
    pub async fn nome_usado(tx: &mut Tx<'_>, nome: &str, fora: Option<i64>) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM equipamento.tipo WHERE eng_norm(nome) = eng_norm($1) \
             AND arquivado_em IS NULL AND ($2::bigint IS NULL OR id <> $2))",
        )
        .bind(nome)
        .bind(fora)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Grava o tipo novo (ou a ficha do `id`); devolve o id.
    pub async fn gravar(tx: &mut Tx<'_>, id: Option<i64>, d: &DadosTipo) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO equipamento.tipo AS t (id, nome, campos, checklist, periodicidade_numero, periodicidade_unidade, \
             modelo_id) VALUES (coalesce($1, nextval(pg_get_serial_sequence('equipamento.tipo', 'id'))), $2, $3, $4, $5, \
             $6, $7) ON CONFLICT (id) DO UPDATE SET nome=EXCLUDED.nome, campos=EXCLUDED.campos, \
             checklist=EXCLUDED.checklist, periodicidade_numero=EXCLUDED.periodicidade_numero, \
             periodicidade_unidade=EXCLUDED.periodicidade_unidade, modelo_id=EXCLUDED.modelo_id, \
             atualizado_em=LOCALTIMESTAMP(3) RETURNING t.id",
        )
        .bind(id)
        .bind(&d.nome)
        .bind(Json(&d.campos))
        .bind(Json(&d.checklist))
        .bind(d.periodicidade.numero)
        .bind(d.periodicidade.unidade.as_str())
        .bind(d.modelo_id)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca só o checklist modelo do tipo.
    pub async fn gravar_checklist(
        tx: &mut Tx<'_>,
        id: i64,
        itens: &[ItemChecklist],
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.tipo SET checklist=$2, atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(Json(itens))
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Arquiva ou desarquiva.
    pub async fn arquivar(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.tipo SET arquivado_em = CASE WHEN $2 THEN LOCALTIMESTAMP(3) END, \
             atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(arquivar)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}

// ------------------------------------------------------------------ equipamento

/// O equipamento como está no banco, com o cliente, o tipo e a obra atual (se está numa).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaEquipamento {
    /// Id.
    pub id: i64,
    /// Código (EQP-2026-0001).
    pub codigo: String,
    /// O cliente.
    pub parceiro_id: i64,
    /// O nome do cliente.
    pub parceiro_nome: String,
    /// O tipo.
    pub tipo_id: i64,
    /// O nome do tipo.
    pub tipo_nome: String,
    identificacao: String,
    fabricante: Option<String>,
    modelo: Option<String>,
    numero_serie: Option<String>,
    capacidade: Option<String>,
    campos: Json<BTreeMap<String, String>>,
    /// O checklist do equipamento (vazio = o do tipo).
    pub checklist: Json<Vec<ItemChecklist>>,
    observacoes: Option<String>,
    /// Arquivado em.
    pub arquivado_em: Option<NaiveDateTime>,
    /// A estadia aberta (a obra atual).
    pub estadia_id: Option<i64>,
    /// A obra atual.
    pub obra_id: Option<i64>,
    /// O nome da obra atual.
    pub obra_nome: Option<String>,
    /// A construtora da obra atual.
    pub construtora: Option<String>,
    /// A liberação inicial na obra atual.
    pub liberacao_inicial: Option<NaiveDate>,
    periodicidade_numero: Option<i32>,
    periodicidade_unidade: Option<String>,
    /// A última inspeção feita na obra atual (sem as arquivadas).
    pub ultima_inspecao: Option<NaiveDate>,
}

impl LinhaEquipamento {
    /// A ficha.
    pub fn dados(&self) -> DadosEquipamento {
        DadosEquipamento {
            parceiro_id: self.parceiro_id,
            tipo_id: self.tipo_id,
            identificacao: self.identificacao.clone(),
            fabricante: self.fabricante.clone(),
            modelo: self.modelo.clone(),
            numero_serie: self.numero_serie.clone(),
            capacidade: self.capacidade.clone(),
            campos: self.campos.0.clone(),
            observacoes: self.observacoes.clone(),
        }
    }

    /// A periodicidade na obra atual.
    pub fn periodicidade(&self) -> Resultado<Option<Periodicidade>> {
        match (
            self.periodicidade_numero,
            self.periodicidade_unidade.as_deref(),
        ) {
            (Some(n), Some(u)) => Ok(Some(periodicidade(n, u)?)),
            _ => Ok(None),
        }
    }
}

const SELECT_EQUIPAMENTO: &str = "SELECT e.id, e.codigo, e.parceiro_id, coalesce(nullif(c.nome_fantasia, ''), c.nome) AS parceiro_nome, \
    e.tipo_id, t.nome AS tipo_nome, e.identificacao, e.fabricante, e.modelo, e.numero_serie, e.capacidade, e.campos, \
    e.checklist, e.observacoes, e.arquivado_em, s.id AS estadia_id, s.obra_id, o.nome AS obra_nome, o.construtora, \
    s.liberacao_inicial, s.periodicidade_numero, s.periodicidade_unidade, (SELECT max(i.data) FROM equipamento.inspecao i WHERE i.estadia_id = s.id AND i.arquivado_em IS NULL) AS ultima_inspecao \
    FROM equipamento.equipamento e JOIN cadastro.parceiro c ON c.id = e.parceiro_id \
    JOIN equipamento.tipo t ON t.id = e.tipo_id \
    LEFT JOIN equipamento.estadia s ON s.equipamento_id = e.id AND s.saida IS NULL \
    LEFT JOIN equipamento.obra o ON o.id = s.obra_id";

/// Os filtros da lista de equipamentos.
#[derive(Debug, Clone, Default)]
pub struct Filtro<'a> {
    /// Parte da identificação, do código, do número de série, do cliente ou da obra.
    pub busca: Option<&'a str>,
    /// Um cliente.
    pub parceiro_id: Option<i64>,
    /// Uma obra (os que estão nela agora).
    pub obra_id: Option<i64>,
    /// Um tipo.
    pub tipo_id: Option<i64>,
    /// Só os arquivados.
    pub arquivados: bool,
}

/// O SQL dos equipamentos e das estadias.
pub struct Equipamentos;

impl Equipamentos {
    /// Os equipamentos (até 2000), pelo cliente e pela identificação.
    pub async fn listar(db: &Db, f: &Filtro<'_>) -> Resultado<Vec<LinhaEquipamento>> {
        let busca = f.busca.map(str::trim).filter(|b| !b.is_empty());
        Ok(sqlx::query_as(&format!(
            "{SELECT_EQUIPAMENTO} WHERE (e.arquivado_em IS NOT NULL) = $1 \
               AND ($2::bigint IS NULL OR e.parceiro_id = $2) AND ($3::bigint IS NULL OR s.obra_id = $3) \
               AND ($4::bigint IS NULL OR e.tipo_id = $4) \
               AND ($5::text IS NULL OR eng_norm(e.identificacao || ' ' || coalesce(e.numero_serie, '') || ' ' || \
                    coalesce(c.nome_fantasia, '') || ' ' || c.nome || ' ' || coalesce(o.nome, '') || ' ' || \
                    coalesce(o.construtora, '')) LIKE '%' || eng_norm($5) || '%' OR upper(e.codigo) LIKE '%' || upper($5) || '%') \
             ORDER BY eng_norm(coalesce(nullif(c.nome_fantasia, ''), c.nome)), eng_norm(e.identificacao) LIMIT 2000"
        ))
        .bind(f.arquivados)
        .bind(f.parceiro_id)
        .bind(f.obra_id)
        .bind(f.tipo_id)
        .bind(busca)
        .fetch_all(db)
        .await?)
    }

    /// O equipamento `id`.
    pub async fn buscar(db: &Db, id: i64) -> Resultado<LinhaEquipamento> {
        sqlx::query_as(&format!("{SELECT_EQUIPAMENTO} WHERE e.id=$1"))
            .bind(id)
            .fetch_optional(db)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Equipamento".into()))
    }

    /// O equipamento `id` travado até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<LinhaEquipamento> {
        sqlx::query_as(&format!(
            "{SELECT_EQUIPAMENTO} WHERE e.id=$1 FOR UPDATE OF e"
        ))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Equipamento".into()))
    }

    /// O cliente existe.
    pub async fn cliente_existe(tx: &mut Tx<'_>, id: i64) -> Resultado<bool> {
        Ok(
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM cadastro.parceiro WHERE id=$1)")
                .bind(id)
                .fetch_one(&mut **tx)
                .await?,
        )
    }

    /// Grava o equipamento novo; devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, codigo: &str, d: &DadosEquipamento) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO equipamento.equipamento (codigo, parceiro_id, tipo_id, identificacao, fabricante, modelo, \
             numero_serie, capacidade, campos, observacoes) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) RETURNING id",
        )
        .bind(codigo)
        .bind(d.parceiro_id)
        .bind(d.tipo_id)
        .bind(&d.identificacao)
        .bind(&d.fabricante)
        .bind(&d.modelo)
        .bind(&d.numero_serie)
        .bind(&d.capacidade)
        .bind(Json(&d.campos))
        .bind(&d.observacoes)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Regrava a ficha.
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, d: &DadosEquipamento) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.equipamento SET parceiro_id=$2, tipo_id=$3, identificacao=$4, fabricante=$5, modelo=$6, \
             numero_serie=$7, capacidade=$8, campos=$9, observacoes=$10, atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(d.parceiro_id)
        .bind(d.tipo_id)
        .bind(&d.identificacao)
        .bind(&d.fabricante)
        .bind(&d.modelo)
        .bind(&d.numero_serie)
        .bind(&d.capacidade)
        .bind(Json(&d.campos))
        .bind(&d.observacoes)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Troca o checklist do equipamento.
    pub async fn gravar_checklist(
        tx: &mut Tx<'_>,
        id: i64,
        itens: &[ItemChecklist],
    ) -> Resultado<()> {
        sqlx::query("UPDATE equipamento.equipamento SET checklist=$2, atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1")
            .bind(id)
            .bind(Json(itens))
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Arquiva ou desarquiva.
    pub async fn arquivar(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.equipamento SET arquivado_em = CASE WHEN $2 THEN LOCALTIMESTAMP(3) END, \
             atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(arquivar)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}

// ------------------------------------------------------------------ estadia

/// Uma estadia (o equipamento numa obra), com o nome da obra e do equipamento.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaEstadia {
    /// Id.
    pub id: i64,
    /// O equipamento.
    pub equipamento_id: i64,
    /// O código do equipamento.
    pub equipamento_codigo: String,
    /// Como o equipamento se chama.
    pub equipamento_nome: String,
    /// A obra.
    pub obra_id: i64,
    /// O nome da obra.
    pub obra_nome: String,
    /// A construtora.
    pub construtora: Option<String>,
    /// Entrada na obra.
    pub entrada: NaiveDate,
    /// A liberação inicial.
    pub liberacao_inicial: NaiveDate,
    periodicidade_numero: i32,
    periodicidade_unidade: String,
    /// Saída da obra (vazia = está lá).
    pub saida: Option<NaiveDate>,
}

impl LinhaEstadia {
    /// A periodicidade.
    pub fn periodicidade(&self) -> Resultado<Periodicidade> {
        periodicidade(self.periodicidade_numero, &self.periodicidade_unidade)
    }
}

const SELECT_ESTADIA: &str = "SELECT s.id, s.equipamento_id, e.codigo AS equipamento_codigo, e.identificacao AS equipamento_nome, \
    s.obra_id, o.nome AS obra_nome, o.construtora, s.entrada, s.liberacao_inicial, s.periodicidade_numero, \
    s.periodicidade_unidade, s.saida FROM equipamento.estadia s \
    JOIN equipamento.equipamento e ON e.id = s.equipamento_id JOIN equipamento.obra o ON o.id = s.obra_id";

/// O SQL das estadias.
pub struct Estadias;

impl Estadias {
    /// As obras do equipamento, da atual para a mais antiga.
    pub async fn do_equipamento(db: &Db, equipamento_id: i64) -> Resultado<Vec<LinhaEstadia>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_ESTADIA} WHERE s.equipamento_id=$1 ORDER BY s.saida DESC NULLS FIRST, s.entrada DESC, s.id DESC"
        ))
        .bind(equipamento_id)
        .fetch_all(db)
        .await?)
    }

    /// Os equipamentos que já saíram da obra, do que saiu por último para o mais antigo.
    pub async fn anteriores_da_obra(db: &Db, obra_id: i64) -> Resultado<Vec<LinhaEstadia>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_ESTADIA} WHERE s.obra_id=$1 AND s.saida IS NOT NULL ORDER BY s.saida DESC, s.id DESC"
        ))
        .bind(obra_id)
        .fetch_all(db)
        .await?)
    }

    /// A estadia `id` travada até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<LinhaEstadia> {
        sqlx::query_as(&format!("{SELECT_ESTADIA} WHERE s.id=$1 FOR UPDATE OF s"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Obra do equipamento".into()))
    }

    /// Abre a estadia (o equipamento entra na obra); devolve o id.
    pub async fn abrir(
        tx: &mut Tx<'_>,
        equipamento_id: i64,
        obra_id: i64,
        entrada: NaiveDate,
        liberacao_inicial: NaiveDate,
        p: Periodicidade,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO equipamento.estadia (equipamento_id, obra_id, entrada, liberacao_inicial, \
             periodicidade_numero, periodicidade_unidade) VALUES ($1,$2,$3,$4,$5,$6) RETURNING id",
        )
        .bind(equipamento_id)
        .bind(obra_id)
        .bind(entrada)
        .bind(liberacao_inicial)
        .bind(p.numero)
        .bind(p.unidade.as_str())
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Fecha a estadia com a data da saída.
    pub async fn fechar(tx: &mut Tx<'_>, id: i64, saida: NaiveDate) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.estadia SET saida=$2, atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(saida)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Corrige a entrada, a liberação inicial e a periodicidade.
    pub async fn corrigir(
        tx: &mut Tx<'_>,
        id: i64,
        entrada: NaiveDate,
        liberacao_inicial: NaiveDate,
        p: Periodicidade,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.estadia SET entrada=$2, liberacao_inicial=$3, periodicidade_numero=$4, \
             periodicidade_unidade=$5, atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(entrada)
        .bind(liberacao_inicial)
        .bind(p.numero)
        .bind(p.unidade.as_str())
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}

// ------------------------------------------------------------------ obra

/// A obra como está no banco, com quantos equipamentos estão nela agora.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaObra {
    /// Id.
    pub id: i64,
    nome: String,
    endereco: Option<String>,
    cidade: Option<String>,
    uf: Option<String>,
    construtora: Option<String>,
    contato_nome: Option<String>,
    contato_telefone: Option<String>,
    observacoes: Option<String>,
    cno: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    relatorio_so_da_obra: bool,
    /// Arquivada em.
    pub arquivado_em: Option<NaiveDateTime>,
    /// Os equipamentos na obra agora.
    pub equipamentos: i64,
    /// O que a última conferência no CNO achou (F9-R02).
    #[sqlx(flatten)]
    pub no_cno: crate::cno::NoCno,
}

impl LinhaObra {
    /// A ficha.
    pub fn dados(&self) -> DadosObra {
        DadosObra {
            nome: self.nome.clone(),
            endereco: self.endereco.clone(),
            cidade: self.cidade.clone(),
            uf: self.uf.clone(),
            construtora: self.construtora.clone(),
            contato_nome: self.contato_nome.clone(),
            contato_telefone: self.contato_telefone.clone(),
            observacoes: self.observacoes.clone(),
            cno: self.cno.clone(),
            latitude: self.latitude,
            longitude: self.longitude,
            relatorio_so_da_obra: self.relatorio_so_da_obra,
        }
    }
}

const SELECT_OBRA: &str = "SELECT o.id, o.nome, o.endereco, o.cidade, o.uf, o.construtora, o.contato_nome, \
    o.contato_telefone, o.observacoes, o.cno, o.latitude, o.longitude, o.relatorio_so_da_obra, o.arquivado_em, o.cno_achado, o.cno_situacao, o.cno_situacao_data, \
    o.cno_inicio, o.cno_responsavel, o.cno_responsavel_cnpj, o.cno_conferido_em, \
    (SELECT count(*) FROM equipamento.estadia s WHERE s.obra_id = o.id AND s.saida IS NULL) AS equipamentos \
    FROM equipamento.obra o";

/// O SQL das obras.
pub struct Obras;

impl Obras {
    /// As obras em andamento (ou as arquivadas), pelo nome.
    pub async fn listar(
        db: &Db,
        busca: Option<&str>,
        arquivadas: bool,
    ) -> Resultado<Vec<LinhaObra>> {
        let busca = busca.map(str::trim).filter(|b| !b.is_empty());
        Ok(sqlx::query_as(&format!(
            "{SELECT_OBRA} WHERE (o.arquivado_em IS NOT NULL) = $1 AND ($2::text IS NULL OR \
               eng_norm(o.nome || ' ' || coalesce(o.construtora, '') || ' ' || coalesce(o.endereco, '') || ' ' || \
               coalesce(o.cidade, '')) LIKE '%' || eng_norm($2) || '%') ORDER BY eng_norm(o.nome) LIMIT 2000"
        ))
        .bind(arquivadas)
        .bind(busca)
        .fetch_all(db)
        .await?)
    }

    /// A obra `id`.
    pub async fn buscar(db: &Db, id: i64) -> Resultado<LinhaObra> {
        sqlx::query_as(&format!("{SELECT_OBRA} WHERE o.id=$1"))
            .bind(id)
            .fetch_optional(db)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Obra".into()))
    }

    /// A obra `id` travada até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<LinhaObra> {
        sqlx::query_as(&format!("{SELECT_OBRA} WHERE o.id=$1 FOR UPDATE OF o"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Obra".into()))
    }

    /// Grava a obra nova (ou a ficha do `id`); devolve o id.
    pub async fn gravar(tx: &mut Tx<'_>, id: Option<i64>, d: &DadosObra) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO equipamento.obra AS o (id, nome, endereco, cidade, uf, construtora, contato_nome, \
             contato_telefone, observacoes, cno, latitude, longitude, relatorio_so_da_obra) \
             VALUES (coalesce($1, nextval(pg_get_serial_sequence('equipamento.obra', 'id'))), $2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13) \
             ON CONFLICT (id) DO UPDATE SET nome=EXCLUDED.nome, endereco=EXCLUDED.endereco, cidade=EXCLUDED.cidade, \
             uf=EXCLUDED.uf, construtora=EXCLUDED.construtora, contato_nome=EXCLUDED.contato_nome, \
             contato_telefone=EXCLUDED.contato_telefone, observacoes=EXCLUDED.observacoes, \
             cno_achado = CASE WHEN o.cno IS DISTINCT FROM EXCLUDED.cno THEN NULL ELSE o.cno_achado END, \
             cno_conferido_em = CASE WHEN o.cno IS DISTINCT FROM EXCLUDED.cno THEN NULL ELSE o.cno_conferido_em END, \
             cno=EXCLUDED.cno, latitude=EXCLUDED.latitude, longitude=EXCLUDED.longitude, \
             relatorio_so_da_obra=EXCLUDED.relatorio_so_da_obra, atualizado_em=LOCALTIMESTAMP(3) RETURNING o.id",
        )
        .bind(id)
        .bind(&d.nome)
        .bind(&d.endereco)
        .bind(&d.cidade)
        .bind(&d.uf)
        .bind(&d.construtora)
        .bind(&d.contato_nome)
        .bind(&d.contato_telefone)
        .bind(&d.observacoes)
        .bind(&d.cno)
        .bind(d.latitude)
        .bind(d.longitude)
        .bind(d.relatorio_so_da_obra)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// O nome da outra obra que já tem este número do CNO (F9-R01: o mesmo número em duas obras é recusado).
    pub async fn cno_em_uso(
        tx: &mut Tx<'_>,
        cno: &str,
        outra_que: Option<i64>,
    ) -> Resultado<Option<String>> {
        Ok(sqlx::query_scalar(
            "SELECT nome FROM equipamento.obra WHERE cno = $1 AND id IS DISTINCT FROM $2",
        )
        .bind(cno)
        .bind(outra_que)
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// Arquiva ou desarquiva.
    pub async fn arquivar(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.obra SET arquivado_em = CASE WHEN $2 THEN LOCALTIMESTAMP(3) END, \
             atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(arquivar)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}

// ------------------------------------------------------------------ ajustes

/// O SQL dos ajustes (uma linha só).
pub struct LinhaAjustes;

impl LinhaAjustes {
    /// Os ajustes.
    pub async fn ler(db: &Db) -> Resultado<Ajustes> {
        Ok(sqlx::query_as(
            "SELECT aviso_dias, relatorio_titulo, relatorio_rodape, relatorio_logo FROM equipamento.ajuste WHERE id=1",
        )
        .fetch_one(db)
        .await?)
    }

    /// Os ajustes travados até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>) -> Resultado<Ajustes> {
        Ok(sqlx::query_as(
            "SELECT aviso_dias, relatorio_titulo, relatorio_rodape, relatorio_logo FROM equipamento.ajuste \
             WHERE id=1 FOR UPDATE",
        )
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Grava os ajustes.
    pub async fn gravar(tx: &mut Tx<'_>, a: &Ajustes) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.ajuste SET aviso_dias=$1, relatorio_titulo=$2, relatorio_rodape=$3, \
             relatorio_logo=$4, atualizado_em=LOCALTIMESTAMP(3) WHERE id=1",
        )
        .bind(a.aviso_dias)
        .bind(&a.relatorio_titulo)
        .bind(&a.relatorio_rodape)
        .bind(&a.relatorio_logo)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Os ajustes do servidor de campo (fase 8, etapa E).
    pub async fn campo(db: &Db) -> Resultado<crate::campo::ConfigCampo> {
        Ok(sqlx::query_as(
            "SELECT campo_ligado AS ligado, campo_porta AS porta, campo_chave AS chave FROM equipamento.ajuste WHERE id=1",
        )
        .fetch_one(db)
        .await?)
    }

    /// Os ajustes do servidor de campo travados até o fim da transação.
    pub async fn travar_campo(tx: &mut Tx<'_>) -> Resultado<crate::campo::ConfigCampo> {
        Ok(sqlx::query_as(
            "SELECT campo_ligado AS ligado, campo_porta AS porta, campo_chave AS chave FROM equipamento.ajuste \
             WHERE id=1 FOR UPDATE",
        )
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Grava os ajustes do servidor de campo.
    pub async fn gravar_campo(tx: &mut Tx<'_>, c: &crate::campo::ConfigCampo) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.ajuste SET campo_ligado=$1, campo_porta=$2, campo_chave=$3, \
             atualizado_em=LOCALTIMESTAMP(3) WHERE id=1",
        )
        .bind(c.ligado)
        .bind(c.porta)
        .bind(&c.chave)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}
