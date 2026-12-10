//! Os modelos de checklist para as telas (fase 11, F11-R02 e F11-R03): listar, ver, gravar, copiar, arquivar e a
//! prévia do relatório em PDF com os dados de exemplo. As regras do modelo ficam em
//! `inspecao-base::modelo_checklist` (iguais no celular). Toda gravação é auditada na mesma transação; nada é apagado.

use crate::imagens;
use crate::modelo::DadosTipo;
use crate::modelos_repositorio::{Imagens, LinhaModelo, Modelos};
use crate::periodicidade::Periodicidade;
use crate::relatorio_inspecao;
use crate::repositorio::{LinhaAjustes, Tipos};
use base64::Engine;
use eng_erp_inspecao_base::modelo_checklist::{conferir_modelo, DadosModelo};
use eng_erp_inspecao_base::modelos_prontos::{self, ModeloPronto};
use eng_erp_inspecao_base::pdf::{exemplo, relatorio};
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use serde::Serialize;
use ts_rs::TS;

/// Um modelo de checklist para a tela.
#[derive(Debug, Clone, Serialize, serde::Deserialize, TS, PartialEq)]
pub struct ModeloChecklist {
    /// Id.
    pub id: i64,
    /// A ficha inteira (as perguntas, as assinaturas e o relatório).
    pub dados: DadosModelo,
    /// O modelo pronto de onde veio (F11-R06): a tela avisa para conferir antes do primeiro uso.
    #[ts(optional = nullable)]
    pub pronto: Option<String>,
    /// Quantos tipos em uso escolheram este modelo.
    pub tipos: i64,
    /// Arquivado.
    pub arquivado: bool,
}

/// O modelo para a tela.
pub(crate) fn para_tela(l: &LinhaModelo) -> ModeloChecklist {
    ModeloChecklist {
        id: l.id,
        dados: l.dados.0.clone(),
        pronto: l.pronto.clone(),
        tipos: l.tipos,
        arquivado: l.arquivado_em.is_some(),
    }
}

/// Os modelos em uso (ou os arquivados).
pub async fn listar(db: &Db, arquivados: bool) -> Resultado<Vec<ModeloChecklist>> {
    Ok(Modelos::listar(db, arquivados)
        .await?
        .iter()
        .map(para_tela)
        .collect())
}

/// O modelo `id`.
pub async fn ver(db: &Db, id: i64) -> Resultado<ModeloChecklist> {
    Ok(para_tela(&Modelos::buscar(db, id).await?))
}

/// O modelo do tipo (vazio = sem modelo; o arquivado continua valendo para o tipo que ainda aponta para ele).
pub(crate) async fn do_tipo(db: &Db, modelo_id: Option<i64>) -> Resultado<Option<ModeloChecklist>> {
    Ok(match modelo_id {
        Some(id) => Some(ver(db, id).await?),
        None => None,
    })
}

/// Confere o modelo e as imagens da biblioteca que o relatório cita.
async fn conferir(db: &Db, dados: DadosModelo) -> Resultado<DadosModelo> {
    let d = conferir_modelo(dados)?;
    let pedidas = d.imagens_da_biblioteca();
    let achadas = Imagens::varias(db, &pedidas).await?;
    if let Some(falta) = pedidas
        .iter()
        .find(|id| !achadas.iter().any(|l| l.id == **id))
    {
        return Err(Erro::validacao(
            "relatorio",
            format!("A imagem {falta} não está na biblioteca"),
        ));
    }
    Ok(d)
}

/// Grava o modelo (sem `id`, cria; `pronto` = o modelo pronto de onde veio). O nome não se repete entre os modelos
/// em uso.
pub(crate) async fn gravar(
    db: &Db,
    id: Option<i64>,
    dados: DadosModelo,
    pronto: Option<&str>,
) -> Resultado<ModeloChecklist> {
    let d = conferir(db, dados).await?;
    let mut tx = db.begin().await?;
    if Modelos::nome_usado(&mut tx, &d.nome, id).await? {
        return Err(Erro::validacao("nome", "Já existe um modelo com este nome"));
    }
    let id = match id {
        None => {
            let id = Modelos::gravar(&mut tx, None, &d, pronto).await?;
            auditar::<(), _>(&mut tx, "equipamento_modelo", id, "criar", None, Some(&d)).await?;
            id
        }
        Some(id) => {
            let antes = Modelos::travar(&mut tx, id).await?.dados.0;
            Modelos::gravar(&mut tx, Some(id), &d, None).await?;
            auditar(
                &mut tx,
                "equipamento_modelo",
                id,
                "editar",
                Some(&antes),
                Some(&d),
            )
            .await?;
            id
        }
    };
    tx.commit().await?;
    ver(db, id).await
}

/// Grava o modelo (sem `id`, cria).
pub async fn salvar(db: &Db, id: Option<i64>, dados: DadosModelo) -> Resultado<ModeloChecklist> {
    gravar(db, id, dados, None).await
}

/// O primeiro nome livre a partir de `base`: "Betoneira (cópia)", "Betoneira (cópia 2)"…
pub(crate) async fn nome_livre(db: &Db, base: &str) -> Resultado<String> {
    let em_uso: Vec<String> = Modelos::listar(db, false)
        .await?
        .into_iter()
        .map(|l| l.dados.0.nome.to_lowercase())
        .collect();
    let candidatos = std::iter::once(base.to_string()).chain((1..).map(|n| match n {
        1 => format!("{base} (cópia)"),
        n => format!("{base} (cópia {n})"),
    }));
    Ok(candidatos
        .map(|c| c.chars().take(160).collect::<String>())
        .find(|c| !em_uso.contains(&c.to_lowercase()))
        .unwrap_or_default())
}

/// Copia o modelo com um nome livre ("… (cópia)"). A cópia é um modelo novo, sem tipos.
pub async fn copiar(db: &Db, id: i64) -> Resultado<ModeloChecklist> {
    let mut d = Modelos::buscar(db, id).await?.dados.0;
    // o nome em uso vira "… (cópia)", "… (cópia 2)"…
    d.nome = nome_livre(db, &d.nome).await?;
    gravar(db, None, d, None).await
}

/// Arquiva (ou desarquiva) o modelo. O modelo que um tipo em uso escolheu fica.
pub async fn arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<ModeloChecklist> {
    let mut tx = db.begin().await?;
    let l = Modelos::travar(&mut tx, id).await?;
    if arquivar && l.tipos > 0 {
        return Err(Erro::Regra(format!(
            "{} tipo(s) de equipamento usam este modelo: escolha outro modelo neles antes",
            l.tipos
        )));
    }
    if !arquivar && Modelos::nome_usado(&mut tx, &l.dados.0.nome, Some(id)).await? {
        return Err(Erro::Regra(
            "Já existe um modelo em uso com este nome".into(),
        ));
    }
    Modelos::arquivar(&mut tx, id, arquivar).await?;
    let acao = if arquivar { "arquivar" } else { "desarquivar" };
    auditar::<(), ()>(&mut tx, "equipamento_modelo", id, acao, None, None).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// A prévia do relatório (F11-R03) ou do laudo (`laudo`, F12-R02): o PDF com os dados de exemplo, os ajustes e as imagens da biblioteca, como
/// endereço `data:application/pdf;base64,…` (a tela mostra num quadro).
pub async fn previa(db: &Db, dados: DadosModelo, laudo: bool) -> Resultado<String> {
    let d = conferir(db, dados).await?;
    let ajustes = LinhaAjustes::ler(db).await?;
    let empresa = eng_erp_cadastro::empresa::ver(db).await?;
    let logo = relatorio_inspecao::logo(&ajustes).await;
    let mut exemplo = exemplo::dados_de_exemplo(
        &d,
        &ajustes.relatorio_titulo,
        &relatorio_inspecao::nome_da_empresa(&empresa),
        logo,
    );
    exemplo.rodape = ajustes.relatorio_rodape.clone();
    exemplo.imagens.extend(
        imagens::da_biblioteca(Imagens::varias(db, &d.imagens_da_biblioteca()).await?).await,
    );
    // o relatório da inspeção ou o laudo (fase 12, F12-R02)
    let layout = if laudo { d.laudo } else { d.relatorio };
    let pdf = tokio::task::spawn_blocking(move || relatorio::gerar_com(&exemplo, &layout))
        .await
        .map_err(|e| Erro::Regra(e.to_string()))??;
    Ok(format!(
        "data:application/pdf;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(pdf)
    ))
}

/// Os modelos prontos (F11-R06).
pub fn prontos() -> Vec<ModeloPronto> {
    modelos_prontos::todos()
}

/// Copia um modelo pronto para os modelos do Denys (com um nome livre). A tela avisa para conferir antes do uso.
pub async fn usar_pronto(db: &Db, chave: &str) -> Resultado<ModeloChecklist> {
    let p = modelos_prontos::pela_chave(chave)
        .ok_or_else(|| Erro::NaoEncontrado("Modelo pronto".into()))?;
    let mut d = p.dados;
    d.nome = nome_livre(db, d.nome.trim_end_matches(" (pronto)")).await?;
    gravar(db, None, d, Some(&p.chave)).await
}

/// O tipo do ERP para o equipamento que o celular cadastrou com um modelo pronto (fase 13, F13-R03), dentro da
/// transação que aplica as mudanças. Usa o tipo em uso cujo modelo veio desse pronto; sem ele, cria o modelo (cópia do
/// pronto, com um nome livre) e o tipo com esse modelo, os dois auditados. Devolve o id do tipo.
pub(crate) async fn tipo_do_pronto(tx: &mut Tx<'_>, chave: &str) -> Resultado<i64> {
    if let Some(id) = Modelos::tipo_do_pronto(tx, chave).await? {
        return Ok(id);
    }
    let p = modelos_prontos::pela_chave(chave)
        .ok_or_else(|| Erro::validacao("tipo_id", "O modelo pronto do celular não existe"))?;
    let base = p.dados.nome.trim_end_matches(" (pronto)").to_string();
    // o modelo, cópia do pronto
    let mut d = conferir_modelo(p.dados)?;
    d.nome = livre(tx, &base, false).await?;
    let modelo = Modelos::gravar(tx, None, &d, Some(chave)).await?;
    auditar::<(), _>(tx, "equipamento_modelo", modelo, "criar", None, Some(&d)).await?;
    // o tipo com esse modelo, conferido mensalmente até o Denys mudar
    let t = DadosTipo {
        nome: livre(tx, &base, true).await?,
        campos: vec![],
        checklist: vec![],
        periodicidade: Periodicidade::default(),
        modelo_id: Some(modelo),
    };
    let t = crate::modelo::conferir_tipo(t)?;
    let id = Tipos::gravar(tx, None, &t).await?;
    auditar::<(), _>(tx, "equipamento_tipo", id, "criar", None, Some(&t)).await?;
    Ok(id)
}

/// O primeiro nome livre a partir de `base` ("base", "base (2)"…) entre os tipos (`tipo`) ou os modelos em uso.
pub(crate) async fn livre(tx: &mut Tx<'_>, base: &str, tipo: bool) -> Resultado<String> {
    for n in 1.. {
        let nome: String = match n {
            1 => base.to_string(),
            n => format!("{base} ({n})"),
        }
        .chars()
        .take(120)
        .collect();
        let usado = if tipo {
            Tipos::nome_usado(tx, &nome, None).await?
        } else {
            Modelos::nome_usado(tx, &nome, None).await?
        };
        if !usado {
            return Ok(nome);
        }
    }
    unreachable!("os números não acabam")
}
