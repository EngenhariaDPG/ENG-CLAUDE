//! A importação do que veio do celular (F8-R13): receber na sincronia (só guarda), a lista "Vindos do
//! celular" com as fichas parecidas, aceitar (grava pela mesma função das telas, com a auditoria, na mesma
//! transação), recusar (arquiva junto o que depende) e "Aceitar tudo". As regras sem banco estão em
//! [`crate::mudancas`]; o que cada mudança grava está em [`crate::mudancas_aplicar`].

use crate::mudancas::{self, Guardada, Mudanca, MudancaRecebida};
use crate::mudancas_aplicar::{self, Contexto};
use crate::mudancas_repositorio::{LinhaMudanca, Mudancas};
use crate::repositorio::{Equipamentos, Filtro, Obras};
use crate::{obras, servico, tipos};
use chrono::NaiveDateTime;
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::Db;
use serde::Serialize;
use serde_json::json;
use ts_rs::TS;

/// Uma ficha do ERP parecida com a coisa nova do celular (para o "É o mesmo que").
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct Parecida {
    /// O id no ERP.
    pub id: i64,
    /// O nome.
    pub nome: String,
    /// A cidade, o cliente, o número de série…
    #[ts(optional = nullable)]
    pub detalhe: Option<String>,
}

/// Uma mudança na lista "Vindos do celular".
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ResumoMudanca {
    /// Id.
    pub id: i64,
    /// A mudança como veio.
    pub mudanca: Mudanca,
    /// O texto da lista ("Obra nova: Residencial Exemplo").
    pub descricao: String,
    /// De quem é: o equipamento e a obra pelos nomes ("Elevador 3 → Residencial Exemplo").
    #[ts(optional = nullable)]
    pub onde: Option<String>,
    /// Quando o RT fez no celular.
    pub feita_em: NaiveDateTime,
    /// espera, aceita ou recusada.
    pub situacao: String,
    /// O id gravado no ERP (aceita).
    #[ts(optional = nullable)]
    pub resultado_id: Option<i64>,
    /// As mudanças (ids) que precisam ser aceitas antes desta.
    pub espera_por: Vec<i64>,
    /// As fichas parecidas (só nas coisas novas que esperam).
    pub parecidas: Vec<Parecida>,
}

/// Uma mudança que o "Aceitar tudo" não conseguiu aceitar.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct FalhaMudanca {
    /// Id.
    pub id: i64,
    /// O texto da lista.
    pub descricao: String,
    /// Por que não entrou.
    pub erro: String,
}

/// O resultado do "Aceitar tudo".
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ResultadoAceitarTudo {
    /// Quantas entraram.
    pub aceitas: i64,
    /// As que ficaram esperando, com o motivo.
    pub falharam: Vec<FalhaMudanca>,
}

/// Guarda o que veio do celular (F8-R13 passo 1), sem mudar ficha nenhuma. A mesma mudança (o mesmo `uuid`)
/// entra uma vez só. Devolve quantas entraram agora.
pub async fn receber(db: &Db, lote: Vec<MudancaRecebida>) -> Resultado<usize> {
    for r in &lote {
        r.mudanca.conferir()?;
    }
    let mut tx = db.begin().await?;
    let mut novas = 0;
    for r in &lote {
        if let Some(l) = r.mudanca.local_id() {
            if Mudancas::dono_do_local(&mut tx, l)
                .await?
                .is_some_and(|u| u != r.uuid)
            {
                return Err(Erro::Regra(
                    "O celular repetiu um id provisório: sincronize de novo".into(),
                ));
            }
        }
        if let Some(id) = Mudancas::inserir(&mut tx, r).await? {
            auditar::<(), _>(&mut tx, "mudanca_campo", id, "receber", None, Some(r)).await?;
            novas += 1;
        }
    }
    tx.commit().await?;
    Ok(novas)
}

/// Quantas mudanças esperam a importação (F8-R13 passo 8, o Hoje).
pub async fn contar(db: &Db) -> Resultado<i64> {
    Mudancas::contar_espera(db).await
}

/// A lista "Vindos do celular": as que esperam (todas = também as já resolvidas, as 300 mais novas).
pub async fn listar(db: &Db, todas: bool) -> Resultado<Vec<ResumoMudanca>> {
    let linhas = Mudancas::listar(db, todas).await?;
    let espera_l = Mudancas::listar(db, false).await?;
    let espera: Vec<Guardada> = espera_l
        .iter()
        .map(|l| Guardada {
            id: l.id,
            mudanca: &l.dados.0,
        })
        .collect();
    let mut saida = Vec::with_capacity(linhas.len());
    for l in &linhas {
        let m = &l.dados.0;
        let em_espera = l.situacao == "espera";
        let espera_por = if em_espera {
            mudancas::dependencias(
                &Guardada {
                    id: l.id,
                    mudanca: m,
                },
                &espera,
            )
        } else {
            vec![]
        };
        let parecidas = if em_espera {
            parecidas(db, m).await?
        } else {
            vec![]
        };
        saida.push(ResumoMudanca {
            id: l.id,
            mudanca: m.clone(),
            descricao: m.descricao(),
            onde: onde(db, m, &linhas).await?,
            feita_em: l.feita_em,
            situacao: l.situacao.clone(),
            resultado_id: l.resultado_id,
            espera_por,
            parecidas,
        });
    }
    Ok(saida)
}

/// O nome de um equipamento (do ERP, ou o da mudança nova do celular).
async fn nome_equipamento(db: &Db, r: i64, linhas: &[LinhaMudanca]) -> Resultado<String> {
    if r > 0 {
        return Ok(Equipamentos::buscar(db, r)
            .await
            .map(|e| e.dados().identificacao)
            .unwrap_or_else(|_| format!("equipamento {r}")));
    }
    Ok(linhas
        .iter()
        .find_map(|l| match &l.dados.0 {
            Mudanca::EquipamentoNovo {
                local_id,
                equipamento,
            } if *local_id == r => Some(format!("{} (novo)", equipamento.identificacao)),
            _ => None,
        })
        .unwrap_or_else(|| "equipamento novo do celular".into()))
}

/// O nome de uma obra (do ERP, ou o da mudança nova do celular).
async fn nome_obra(db: &Db, r: i64, linhas: &[LinhaMudanca]) -> Resultado<String> {
    if r > 0 {
        return Ok(Obras::buscar(db, r)
            .await
            .map(|o| o.dados().nome)
            .unwrap_or_else(|_| format!("obra {r}")));
    }
    Ok(linhas
        .iter()
        .find_map(|l| match &l.dados.0 {
            Mudanca::ObraNova { local_id, obra } if *local_id == r => {
                Some(format!("{} (nova)", obra.nome))
            }
            _ => None,
        })
        .unwrap_or_else(|| "obra nova do celular".into()))
}

/// "Elevador 3 → Residencial Exemplo" (o que a mudança toca, pelos nomes).
async fn onde(db: &Db, m: &Mudanca, linhas: &[LinhaMudanca]) -> Resultado<Option<String>> {
    Ok(match m {
        Mudanca::Ida {
            equipamento, obra, ..
        } => Some(format!(
            "{} → {}",
            nome_equipamento(db, *equipamento, linhas).await?,
            nome_obra(db, *obra, linhas).await?
        )),
        Mudanca::ObraEditada { obra, .. } => Some(nome_obra(db, *obra, linhas).await?),
        Mudanca::Saida { equipamento, .. }
        | Mudanca::EquipamentoEditado { equipamento, .. }
        | Mudanca::Arquivo { equipamento, .. }
        | Mudanca::Inspecao { equipamento, .. }
        | Mudanca::InspecaoCorrigida { equipamento, .. }
        | Mudanca::Laudo { equipamento, .. } => {
            Some(nome_equipamento(db, *equipamento, linhas).await?)
        }
        Mudanca::EquipamentoNovo { equipamento, .. } => {
            // o tipo de modelo pronto do celular (F13-R03) aparece pelo nome do modelo
            if let Some(p) = equipamento
                .modelo_pronto
                .as_deref()
                .filter(|_| equipamento.tipo_id <= 0)
            {
                return Ok(
                    eng_erp_inspecao_base::modelos_prontos::pela_chave(p).map(|m| {
                        format!(
                            "{} (modelo pronto)",
                            m.dados.nome.trim_end_matches(" (pronto)")
                        )
                    }),
                );
            }
            let tipo = tipos::listar(db, true)
                .await?
                .into_iter()
                .find(|t| t.id == equipamento.tipo_id);
            tipo.map(|t| t.dados.nome)
        }
        // o modelo e o tipo do celular (F16-R03) aparecem pelo próprio nome
        Mudanca::ModeloNovo { dados, .. } | Mudanca::ModeloEditado { dados, .. } => {
            Some(dados.nome.clone())
        }
        Mudanca::TipoNovo { dados, .. } => Some(dados.nome.clone()),
        Mudanca::ClienteNovo { .. } | Mudanca::ObraNova { .. } | Mudanca::ClienteEditado { .. } => {
            None
        }
    })
}

/// As fichas do ERP parecidas com a coisa nova (F8-R13 passo 2): o cliente pelo nome, a obra pelo nome e o
/// equipamento pelo número de série ou pela identificação. Até 5.
async fn parecidas(db: &Db, m: &Mudanca) -> Resultado<Vec<Parecida>> {
    let mut l = match m {
        Mudanca::ClienteNovo { nome, .. } => eng_erp_cadastro::parceiro::parecidos(db, nome, None)
            .await?
            .into_iter()
            .map(|p| Parecida {
                id: p.id,
                nome: p.nome,
                detalhe: p.cidade,
            })
            .collect(),
        Mudanca::ObraNova { obra, .. } => obras::listar(db, Some(obra.nome.trim()), false)
            .await?
            .into_iter()
            .map(|o| Parecida {
                id: o.id,
                detalhe: o.dados.construtora.clone(),
                nome: o.dados.nome,
            })
            .collect(),
        Mudanca::EquipamentoNovo { equipamento: e, .. } => {
            let busca = e
                .numero_serie
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(&e.identificacao);
            let f = Filtro {
                busca: Some(busca.trim()),
                ..Default::default()
            };
            servico::listar(db, &f)
                .await?
                .into_iter()
                .map(|q| {
                    let serie = q
                        .numero_serie
                        .map(|s| format!(" · série {s}"))
                        .unwrap_or_default();
                    Parecida {
                        id: q.id,
                        nome: format!("{} {}", q.codigo, q.identificacao),
                        detalhe: Some(format!("{}{serie}", q.parceiro_nome)),
                    }
                })
                .collect()
        }
        _ => vec![],
    };
    l.truncate(5);
    Ok(l)
}

/// Aceita a mudança (F8-R13 passos 3 a 5): grava a ficha pela mesma função das telas, marca a mudança como
/// aceita e audita, tudo numa transação. Nas coisas novas, `mesmo_que` liga o id provisório a uma ficha que
/// já existe, sem criar. Devolve o id gravado no ERP.
pub async fn aceitar(db: &Db, id: i64, mesmo_que: Option<i64>) -> Resultado<i64> {
    let ctx = Contexto {
        db: db.clone(),
        empresa: eng_erp_cadastro::empresa::ver(db).await?,
        ajustes: tipos::ajustes(db).await?,
    };
    let mut tx = db.begin().await?;
    let espera_l = Mudancas::espera_travadas(&mut tx).await?;
    let espera: Vec<Guardada> = espera_l
        .iter()
        .map(|l| Guardada {
            id: l.id,
            mudanca: &l.dados.0,
        })
        .collect();
    let Some(g) = espera.iter().find(|g| g.id == id) else {
        return Err(Erro::Regra("Esta mudança já foi aceita ou recusada".into()));
    };
    if let Some(antes) = mudancas::dependencias(g, &espera).first() {
        let d = espera
            .iter()
            .find(|x| x.id == *antes)
            .map(|x| x.mudanca.descricao())
            .unwrap_or_default();
        return Err(Erro::Regra(format!("Aceite antes: {d}")));
    }
    if mesmo_que.is_some() && !g.mudanca.e_nova() {
        return Err(Erro::Regra(
            "\"É o mesmo que\" vale só para as coisas novas do celular".into(),
        ));
    }
    let tamanho = match g.mudanca {
        Mudanca::Arquivo { arquivo, .. } => mudancas_aplicar::tamanho_no_cofre(arquivo).await?,
        _ => 0,
    };
    let resultado = mudancas_aplicar::aplicar(&mut tx, g.mudanca, mesmo_que, tamanho, &ctx).await?;
    Mudancas::resolver(&mut tx, id, "aceita", Some(resultado)).await?;
    let registro = json!({ "resultado_id": resultado, "mesmo_que": mesmo_que });
    auditar::<(), _>(
        &mut tx,
        "mudanca_campo",
        id,
        "aceitar",
        None,
        Some(&registro),
    )
    .await?;
    tx.commit().await?;
    Ok(resultado)
}

/// Recusa a mudança e as que dependem dela (F8-R13 passo 6): ficam arquivadas, nada é apagado. Devolve
/// quantas foram recusadas.
pub async fn recusar(db: &Db, id: i64) -> Resultado<usize> {
    let mut tx = db.begin().await?;
    let espera_l = Mudancas::espera_travadas(&mut tx).await?;
    let espera: Vec<Guardada> = espera_l
        .iter()
        .map(|l| Guardada {
            id: l.id,
            mudanca: &l.dados.0,
        })
        .collect();
    if !espera.iter().any(|g| g.id == id) {
        return Err(Erro::Regra("Esta mudança já foi aceita ou recusada".into()));
    }
    let caem = mudancas::recusadas_junto(id, &espera);
    for c in &caem {
        Mudancas::resolver(&mut tx, *c, "recusada", None).await?;
        let registro = json!({ "por_causa_de": id });
        auditar::<(), _>(
            &mut tx,
            "mudanca_campo",
            *c,
            "recusar",
            None,
            Some(&registro),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(caem.len())
}

/// "Aceitar tudo" (F8-R13 passo 7): aceita na ordem (clientes, obras, equipamentos, idas, saídas,
/// correções, arquivos, inspeções), cada uma na sua transação. Repete enquanto alguma entra (uma saída
/// libera a ida seguinte do mesmo equipamento); a que não entra fica esperando, com o motivo.
pub async fn aceitar_tudo(db: &Db) -> Resultado<ResultadoAceitarTudo> {
    let mut aceitas = 0;
    loop {
        let mut l = Mudancas::listar(db, false).await?;
        l.sort_by_key(|x| (x.dados.0.ordem(), x.id));
        let mut falharam = Vec::new();
        let antes = aceitas;
        for x in &l {
            match aceitar(db, x.id, None).await {
                Ok(_) => aceitas += 1,
                Err(e) => falharam.push(FalhaMudanca {
                    id: x.id,
                    descricao: x.dados.0.descricao(),
                    erro: e.to_string(),
                }),
            }
        }
        if falharam.is_empty() || aceitas == antes {
            return Ok(ResultadoAceitarTudo { aceitas, falharam });
        }
    }
}

/// O arquivo anexado no celular, já no cofre (a resposta de `POST /campo/arquivo`).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ArquivoGuardado {
    /// O SHA-256 no cofre.
    pub sha256: String,
    /// A extensão no cofre.
    pub extensao: String,
    /// O tamanho em bytes.
    pub tamanho: i64,
}

/// O maior arquivo que o celular anexa (um manual em PDF cabe; o corpo chega em base64).
pub const ARQUIVO_MAXIMO: usize = 30 * 1024 * 1024;

/// Guarda no cofre o arquivo anexado no celular (F8-R14 passo 5), antes da mudança que o cita. Qualquer tipo
/// de arquivo; o documento só é criado quando o RT aceita a mudança.
pub async fn guardar_arquivo(nome: &str, conteudo: &str) -> Resultado<ArquivoGuardado> {
    use base64::Engine;
    let b64 = conteudo.split_once(',').map(|(_, b)| b).unwrap_or(conteudo);
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .map_err(|_| Erro::validacao("arquivo", "O arquivo não chegou inteiro"))?;
    if bytes.is_empty() || bytes.len() > ARQUIVO_MAXIMO {
        return Err(Erro::validacao(
            "arquivo",
            "Arquivo vazio ou grande demais (até 30 MB)",
        ));
    }
    let nome = eng_sistema::arquivos::nome_seguro(nome);
    let g =
        tokio::task::spawn_blocking(move || eng_sistema::arquivos::guardar_bytes(&nome, &bytes))
            .await
            .map_err(|e| Erro::Regra(e.to_string()))??;
    Ok(ArquivoGuardado {
        sha256: g.sha256,
        extensao: g.extensao,
        tamanho: g.tamanho as i64,
    })
}
