//! O SQL do JF Obras: um arquivo SQLite (`eng-obras.db`) na pasta de dados, ao lado do programa. Quatro tabelas:
//! - `obra`: as obras das cidades escolhidas, como vieram do CNO, com o ponto no mapa e quando apareceram;
//! - `marcacao`: o que o Denys marcou (visita, anotação, interesse, descarte). Fica mesmo se a obra sumir da base;
//! - `rota`: as rotas salvas (as obras na ordem, em JSON);
//! - `parametro`: a configuração e as datas da última atualização.
//!
//! Uma conexão só, atrás de um `Mutex` (o programa tem uma janela e um usuário).

use crate::modelo::{Config, Filtro, Interesse, Marcacao, Obra, Ordem, Rota};
use chrono::NaiveDateTime;
use eng_cno::{ObraCno, Situacao};
use eng_plataforma::erro::{Erro, Resultado};
use rusqlite::{params, Connection, OptionalExtension, Row};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

/// O esquema (criado na primeira abertura; `IF NOT EXISTS` deixa abrir de novo sem mexer).
const ESQUEMA: &str = "
CREATE TABLE IF NOT EXISTS obra (
    cno TEXT PRIMARY KEY,
    nome TEXT, situacao TEXT NOT NULL, data_inicio TEXT, cnpj TEXT, empresa TEXT, qualificacao TEXT,
    municipio TEXT, uf TEXT, cep TEXT, endereco TEXT, area REAL, unidade TEXT, cnaes TEXT NOT NULL DEFAULT '',
    lat REAL, lon REAL, aproximado INTEGER NOT NULL DEFAULT 1, procurado INTEGER NOT NULL DEFAULT 0,
    primeira_vez TEXT NOT NULL, vista_em TEXT NOT NULL, sumiu INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS marcacao (
    cno TEXT PRIMARY KEY, visitada INTEGER NOT NULL DEFAULT 0, data_visita TEXT, anotacao TEXT,
    interesse TEXT, motivo TEXT, alterado_em TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS rota (
    id INTEGER PRIMARY KEY AUTOINCREMENT, nome TEXT NOT NULL, obras TEXT NOT NULL, criada_em TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS parametro (chave TEXT PRIMARY KEY, valor TEXT NOT NULL);
";

/// As colunas da obra com a marcação, na ordem que [`obra_da_linha`] lê.
const COLUNAS: &str = "o.cno, o.nome, o.situacao, o.data_inicio, o.cnpj, o.empresa, o.qualificacao, o.municipio, o.uf, \
     o.cep, o.endereco, o.area, o.unidade, o.cnaes, o.lat, o.lon, o.aproximado, o.sumiu, \
     (o.primeira_vez >= COALESCE((SELECT valor FROM parametro WHERE chave = 'novas_desde'), '9999')) AS nova, \
     COALESCE(m.visitada, 0), m.data_visita, m.anotacao, m.interesse, m.motivo";

/// O erro do SQLite como a tela lê.
fn erro(e: rusqlite::Error) -> Erro {
    Erro::Regra(format!("Banco do JF Obras: {e}"))
}

/// A situação como o banco guarda ("ativa", "paralisada"…).
fn situacao_codigo(s: Situacao) -> String {
    serde_json::to_value(s)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_else(|| "outra".into())
}

/// A situação do banco.
fn situacao_do_codigo(c: &str) -> Situacao {
    serde_json::from_value(serde_json::Value::String(c.into())).unwrap_or(Situacao::Outra)
}

/// Uma linha de [`COLUNAS`] vira [`Obra`].
fn obra_da_linha(r: &Row<'_>) -> rusqlite::Result<Obra> {
    let qualificacao: Option<String> = r.get(6)?;
    let cnaes: String = r.get(13)?;
    let interesse: Option<String> = r.get(22)?;
    Ok(Obra {
        cno: r.get(0)?,
        nome: r.get(1)?,
        situacao: situacao_do_codigo(&r.get::<_, String>(2)?),
        data_inicio: r.get(3)?,
        cnpj: r.get(4)?,
        empresa: r.get(5)?,
        qualificacao: qualificacao
            .map(|q| eng_cno::qualificacao(&q).to_string())
            .unwrap_or_default(),
        municipio: r.get(7)?,
        uf: r.get(8)?,
        cep: r.get(9)?,
        endereco: r.get(10)?,
        area: r.get(11)?,
        unidade: r.get(12)?,
        cnaes: cnaes
            .split(',')
            .filter(|c| !c.is_empty())
            .map(str::to_string)
            .collect(),
        lat: r.get(14)?,
        lon: r.get(15)?,
        aproximado: r.get(16)?,
        sumiu: r.get(17)?,
        nova: r.get(18)?,
        marcacao: Marcacao {
            visitada: r.get(19)?,
            data_visita: r.get(20)?,
            anotacao: r.get(21)?,
            interesse: interesse.as_deref().and_then(Interesse::do_codigo),
            motivo: r.get(23)?,
        },
    })
}

/// A condição SQL de cada filtro da lista.
fn condicao(f: Filtro) -> &'static str {
    match f {
        Filtro::Todas => "o.sumiu = 0",
        Filtro::Novas => "o.sumiu = 0 AND nova",
        Filtro::NaoVisitadas => "o.sumiu = 0 AND COALESCE(m.visitada, 0) = 0 AND COALESCE(m.interesse, '') <> 'descartada'",
        Filtro::Visitadas => "COALESCE(m.visitada, 0) = 1",
        Filtro::Interesse => "m.interesse = 'interesse'",
        Filtro::Descartadas => "m.interesse = 'descartada'",
        Filtro::Sumidas => "o.sumiu = 1",
    }
}

/// O `ORDER BY` de cada ordem da lista (o número do CNO desempata).
fn ordenacao(o: Ordem) -> &'static str {
    match o {
        Ordem::Novas => "o.primeira_vez DESC, o.data_inicio DESC, o.cno",
        Ordem::MaiorArea => "o.area IS NULL, o.area DESC, o.cno",
        Ordem::MenorArea => "o.area IS NULL, o.area ASC, o.cno",
        Ordem::Inicio => "o.data_inicio IS NULL, o.data_inicio DESC, o.cno",
        Ordem::Construtora => "o.empresa IS NULL, sem_acento(o.empresa), o.cno",
        Ordem::JuridicaPrimeiro => "o.cnpj IS NULL, o.primeira_vez DESC, o.cno",
        Ordem::FisicaPrimeiro => "o.cnpj IS NOT NULL, o.primeira_vez DESC, o.cno",
    }
}

/// O que um ponto achado no mapa grava.
pub struct PontoAchado {
    /// O número do CNO.
    pub cno: String,
    /// Latitude e longitude (vazio = não achou pelo endereço nem pela cidade).
    pub ponto: Option<(f64, f64)>,
    /// O ponto é o centro da cidade.
    pub aproximado: bool,
    /// O endereço já foi procurado (não procura de novo).
    pub procurado: bool,
}

/// O banco aberto.
pub struct Banco {
    con: Mutex<Connection>,
}

impl Banco {
    /// Abre (ou cria) o arquivo e o esquema.
    pub fn abrir(arquivo: &Path) -> Resultado<Banco> {
        let con = Connection::open(arquivo).map_err(erro)?;
        con.execute_batch(ESQUEMA).map_err(erro)?;
        Ok(Banco {
            con: Mutex::new(con),
        })
    }

    /// Roda `f` com a conexão.
    fn com<T>(&self, f: impl FnOnce(&mut Connection) -> rusqlite::Result<T>) -> Resultado<T> {
        let mut g = self
            .con
            .lock()
            .map_err(|_| Erro::Regra("Banco do JF Obras travado".into()))?;
        f(&mut g).map_err(erro)
    }

    /// Um parâmetro guardado.
    pub fn parametro(&self, chave: &str) -> Resultado<Option<String>> {
        self.com(|c| {
            c.query_row(
                "SELECT valor FROM parametro WHERE chave = ?1",
                [chave],
                |r| r.get(0),
            )
            .optional()
        })
    }

    /// Guarda um parâmetro.
    pub fn guardar_parametro(&self, chave: &str, valor: &str) -> Resultado<()> {
        self.com(|c| {
            c.execute(
                "INSERT INTO parametro (chave, valor) VALUES (?1, ?2) ON CONFLICT(chave) DO UPDATE SET valor = ?2",
                [chave, valor],
            )
            .map(|_| ())
        })
    }

    /// A configuração (a padrão na primeira vez).
    pub fn config(&self) -> Resultado<Config> {
        Ok(self
            .parametro("config")?
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default())
    }

    /// Guarda a configuração.
    pub fn guardar_config(&self, cfg: &Config) -> Resultado<()> {
        let t = serde_json::to_string(cfg).map_err(|e| Erro::Regra(e.to_string()))?;
        self.guardar_parametro("config", &t)
    }

    /// Grava as obras lidas numa transação: a nova entra com `primeira_vez = agora`; a que já existia tem os
    /// dados trocados (o ponto fica, a não ser que o endereço tenha mudado); a que não veio fica marcada como
    /// sumida. As obras vistas antes desta atualização deixam de ser novas.
    pub fn gravar_obras(
        &self,
        obras: &[ObraCno],
        cnaes: &HashMap<String, Vec<String>>,
        agora: NaiveDateTime,
    ) -> Resultado<(usize, usize)> {
        self.com(|c| {
            let tx = c.transaction()?;
            let ja_tinha: i64 = tx.query_row("SELECT COUNT(*) FROM obra", [], |r| r.get(0))?;
            let mut novas = 0;
            for o in obras {
                novas += gravar_uma(&tx, o, cnaes.get(&o.cno), agora)?;
            }
            tx.execute("UPDATE obra SET sumiu = 1 WHERE vista_em < ?1", [agora])?;
            // na primeira carga nada é "novo"; depois, é novo o que apareceu agora
            let desde = if ja_tinha == 0 {
                "9999".to_string()
            } else {
                agora.to_string()
            };
            tx.execute(
                "INSERT INTO parametro (chave, valor) VALUES ('novas_desde', ?1) \
                 ON CONFLICT(chave) DO UPDATE SET valor = ?1",
                [desde],
            )?;
            tx.commit()?;
            // na primeira carga, nenhuma conta como nova
            Ok((obras.len(), if ja_tinha == 0 { 0 } else { novas }))
        })
    }

    /// As obras ainda sem o endereço procurado no mapa (as que têm cidade ou CEP).
    pub fn sem_ponto(
        &self,
    ) -> Resultado<
        Vec<(
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
        )>,
    > {
        self.com(|c| {
            let mut st = c.prepare(
                "SELECT cno, endereco, municipio, uf, cep FROM obra WHERE procurado = 0 AND sumiu = 0 ORDER BY primeira_vez DESC, cno",
            )?;
            let l = st
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(l)
        })
    }

    /// Grava o ponto achado (pelo endereço ou o centro da cidade).
    pub fn gravar_ponto(&self, p: &PontoAchado) -> Resultado<()> {
        self.com(|c| {
            c.execute(
                "UPDATE obra SET lat = COALESCE(?2, lat), lon = COALESCE(?3, lon), aproximado = ?4, \
                 procurado = (procurado OR ?5) WHERE cno = ?1",
                params![p.cno, p.ponto.map(|x| x.0), p.ponto.map(|x| x.1), p.aproximado, p.procurado],
            )
            .map(|_| ())
        })
    }

    /// Acerta o ponto à mão (o Denys clicou no mapa): deixa de ser aproximado.
    pub fn acertar_ponto(&self, cno: &str, lat: f64, lon: f64) -> Resultado<()> {
        let n = self.com(|c| {
            c.execute(
                "UPDATE obra SET lat = ?2, lon = ?3, aproximado = 0, procurado = 1 WHERE cno = ?1",
                params![cno, lat, lon],
            )
        })?;
        if n == 0 {
            return Err(Erro::NaoEncontrado("obra".into()));
        }
        Ok(())
    }

    /// As obras do filtro, com a busca (nome, construtora, CNPJ, endereço, número do CNO), as mais novas primeiro.
    /// `extra` são as condições do recorte (área, pessoa), montadas só de valores conferidos (`RecorteArea`, `Pessoa`).
    pub fn listar(
        &self,
        filtro: Filtro,
        busca: &str,
        extra: &str,
        ordem: Ordem,
    ) -> Resultado<Vec<Obra>> {
        let termo = format!("%{}%", eng_cno::ler::normalizar(busca));
        let digitos: String = busca.chars().filter(char::is_ascii_digit).collect();
        let sql = format!(
            "SELECT {COLUNAS} FROM obra o LEFT JOIN marcacao m ON m.cno = o.cno WHERE {} AND \
             (?1 = '%%' OR sem_acento(COALESCE(o.nome, '') || ' ' || COALESCE(o.empresa, '') || ' ' || \
              COALESCE(o.endereco, '') || ' ' || COALESCE(o.municipio, '')) LIKE ?1 \
              OR (?2 <> '' AND (o.cno LIKE '%' || ?2 || '%' OR COALESCE(o.cnpj, '') LIKE '%' || ?2 || '%'))){} \
             ORDER BY {} LIMIT 5000",
            condicao(filtro),
            extra,
            ordenacao(ordem)
        );
        self.com(|c| {
            registrar_sem_acento(c)?;
            let mut st = c.prepare(&sql)?;
            let l = st
                .query_map(params![termo, digitos], obra_da_linha)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(l)
        })
    }

    /// As obras pedidas, na ordem pedida (a que não existe fica de fora).
    pub fn obras(&self, cnos: &[String]) -> Resultado<Vec<Obra>> {
        let sql = format!(
            "SELECT {COLUNAS} FROM obra o LEFT JOIN marcacao m ON m.cno = o.cno WHERE o.cno = ?1"
        );
        self.com(|c| {
            let mut st = c.prepare(&sql)?;
            let mut l = Vec::new();
            for cno in cnos {
                if let Some(o) = st.query_row([cno], obra_da_linha).optional()? {
                    l.push(o);
                }
            }
            Ok(l)
        })
    }

    /// Quantas obras em cada filtro (para as abas).
    pub fn contagens(&self, extra: &str) -> Resultado<Vec<(Filtro, i64)>> {
        let filtros = [
            Filtro::Todas,
            Filtro::Novas,
            Filtro::NaoVisitadas,
            Filtro::Visitadas,
            Filtro::Interesse,
            Filtro::Descartadas,
            Filtro::Sumidas,
        ];
        self.com(|c| {
            filtros
                .into_iter()
                .map(|f| Ok((f, contar(c, f, extra)?)))
                .collect()
        })
    }

    /// Quantas obras (sem as sumidas), quantas no centro da cidade e quantas ainda sem o endereço procurado.
    pub fn totais(&self) -> Resultado<(i64, i64, i64)> {
        self.com(|c| {
            c.query_row(
                "SELECT COUNT(*), COALESCE(SUM(aproximado), 0), COALESCE(SUM(1 - procurado), 0) FROM obra WHERE sumiu = 0",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
        })
    }

    /// Grava as marcações da obra (a obra precisa existir).
    pub fn marcar(&self, cno: &str, m: &Marcacao, agora: NaiveDateTime) -> Resultado<()> {
        self.com(|c| {
            let existe: bool = c
                .query_row("SELECT 1 FROM obra WHERE cno = ?1", [cno], |_| Ok(true))
                .optional()?
                .unwrap_or(false);
            if !existe {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            c.execute(
                "INSERT INTO marcacao (cno, visitada, data_visita, anotacao, interesse, motivo, alterado_em) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) ON CONFLICT(cno) DO UPDATE SET visitada = ?2, \
                 data_visita = ?3, anotacao = ?4, interesse = ?5, motivo = ?6, alterado_em = ?7",
                params![
                    cno,
                    m.visitada,
                    m.data_visita,
                    m.anotacao,
                    m.interesse.map(Interesse::codigo),
                    m.motivo,
                    agora
                ],
            )
            .map(|_| ())
        })
        .map_err(|e| match e {
            Erro::Regra(t) if t.contains("Query returned no rows") => Erro::NaoEncontrado("obra".into()),
            e => e,
        })
    }

    /// As rotas salvas, a mais nova primeiro.
    pub fn rotas(&self) -> Resultado<Vec<Rota>> {
        self.com(|c| {
            let mut st = c.prepare(
                "SELECT id, nome, obras, criada_em FROM rota ORDER BY criada_em DESC, id DESC",
            )?;
            let l = st
                .query_map([], rota_da_linha)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(l)
        })
    }

    /// Uma rota.
    pub fn rota(&self, id: i64) -> Resultado<Rota> {
        self.com(|c| {
            c.query_row(
                "SELECT id, nome, obras, criada_em FROM rota WHERE id = ?1",
                [id],
                rota_da_linha,
            )
            .optional()
        })?
        .ok_or_else(|| Erro::NaoEncontrado("rota".into()))
    }

    /// Salva a rota (id 0 = nova). Devolve o id.
    pub fn salvar_rota(&self, r: &Rota, agora: NaiveDateTime) -> Resultado<i64> {
        let obras = serde_json::to_string(&r.obras).map_err(|e| Erro::Regra(e.to_string()))?;
        if r.id != 0 {
            self.rota(r.id)?;
        }
        self.com(|c| {
            if r.id == 0 {
                c.execute(
                    "INSERT INTO rota (nome, obras, criada_em) VALUES (?1, ?2, ?3)",
                    params![r.nome, obras, agora],
                )?;
                Ok(c.last_insert_rowid())
            } else {
                c.execute(
                    "UPDATE rota SET nome = ?2, obras = ?3 WHERE id = ?1",
                    params![r.id, r.nome, obras],
                )?;
                Ok(r.id)
            }
        })
    }

    /// Apaga a rota (as obras e as marcações ficam).
    pub fn apagar_rota(&self, id: i64) -> Resultado<()> {
        let n = self.com(|c| c.execute("DELETE FROM rota WHERE id = ?1", [id]))?;
        if n == 0 {
            return Err(Erro::NaoEncontrado("rota".into()));
        }
        Ok(())
    }
}

/// Grava uma obra lida (a transação é de quem chama). Devolve 1 se ela é nova.
fn gravar_uma(
    tx: &rusqlite::Transaction<'_>,
    o: &ObraCno,
    cnaes: Option<&Vec<String>>,
    agora: NaiveDateTime,
) -> rusqlite::Result<usize> {
    let endereco_antes: Option<Option<String>> = tx
        .query_row("SELECT endereco FROM obra WHERE cno = ?1", [&o.cno], |r| {
            r.get(0)
        })
        .optional()?;
    let cnaes = cnaes.map(|l| l.join(",")).unwrap_or_default();
    let dados = params![
        o.cno,
        o.nome,
        situacao_codigo(o.situacao),
        o.data_inicio,
        o.cnpj_responsavel,
        o.nome_empresarial,
        o.qualificacao,
        o.municipio,
        o.uf,
        o.cep,
        o.endereco,
        o.area,
        o.unidade,
        cnaes,
        agora
    ];
    match endereco_antes {
        None => {
            tx.execute(
                "INSERT INTO obra (cno, nome, situacao, data_inicio, cnpj, empresa, qualificacao, municipio, uf, cep, \
                 endereco, area, unidade, cnaes, primeira_vez, vista_em) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?15)",
                dados,
            )?;
            Ok(1)
        }
        Some(antes) => {
            // endereço novo: procura o ponto de novo
            let mudou = antes != o.endereco;
            tx.execute(
                "UPDATE obra SET nome = ?2, situacao = ?3, data_inicio = ?4, cnpj = ?5, empresa = ?6, qualificacao = ?7, \
                 municipio = ?8, uf = ?9, cep = ?10, endereco = ?11, area = ?12, unidade = ?13, cnaes = ?14, \
                 vista_em = ?15, sumiu = 0 WHERE cno = ?1",
                dados,
            )?;
            if mudou {
                tx.execute("UPDATE obra SET procurado = 0, aproximado = 1 WHERE cno = ?1 AND aproximado = 1", [&o.cno])?;
            }
            Ok(0)
        }
    }
}

/// Uma linha da rota.
fn rota_da_linha(r: &Row<'_>) -> rusqlite::Result<Rota> {
    let obras: String = r.get(2)?;
    Ok(Rota {
        id: r.get(0)?,
        nome: r.get(1)?,
        obras: serde_json::from_str(&obras).unwrap_or_default(),
        criada_em: r.get(3)?,
    })
}

/// Quantas obras no filtro.
fn contar(c: &Connection, f: Filtro, extra: &str) -> rusqlite::Result<i64> {
    let sql = format!(
        "SELECT COUNT(*) FROM (SELECT o.*, \
         (o.primeira_vez >= COALESCE((SELECT valor FROM parametro WHERE chave = 'novas_desde'), '9999')) AS nova \
         FROM obra o) o LEFT JOIN marcacao m ON m.cno = o.cno WHERE {}{}",
        condicao(f),
        extra
    );
    c.query_row(&sql, [], |r| r.get(0))
}

/// A função `sem_acento` do SQLite (a busca acha "construcao" em "CONSTRUÇÃO").
fn registrar_sem_acento(c: &Connection) -> rusqlite::Result<()> {
    c.create_scalar_function(
        "sem_acento",
        1,
        rusqlite::functions::FunctionFlags::SQLITE_UTF8
            | rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| {
            Ok(eng_cno::ler::normalizar(
                &ctx.get::<Option<String>>(0)?.unwrap_or_default(),
            ))
        },
    )
}
