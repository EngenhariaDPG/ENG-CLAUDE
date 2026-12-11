//! A inspeção e as pendências, sem banco (F8-R04 e F8-R05): o que o celular manda, as conferências e o
//! plano das pendências (quais abrem, quais continuam, quais fecham). O serviço (`inspecoes.rs`) grava o
//! plano numa transação; o Eng Campo usa as mesmas regras no celular.

use crate::checklist::{resposta_do_valor, DefinicaoItem, Formato, ItemChecklist, Responsavel};
use chrono::NaiveDate;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use ts_rs::TS;

enum_texto! {
    /// A resposta de um item do checklist.
    Resposta {
        /// Está certo.
        Conforme => "conforme",
        /// Está errado: abre uma pendência.
        NaoConforme => "nao_conforme",
        /// Não vale para este equipamento ou nesta visita.
        NaoSeAplica => "nao_se_aplica",
        /// Só informa (a lista, o texto, o sim ou não sem resposta certa; F11-R01).
        Informado => "informado",
    }
}

/// Uma foto no cofre de arquivos (pelo conteúdo).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(rename = "FotoInspecao")]
pub struct Foto {
    /// O SHA-256 do arquivo no cofre.
    pub sha256: String,
    /// A extensão (jpg, png, webp).
    pub extensao: String,
}

/// Um item do checklist com a resposta.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ItemRespondido {
    /// O id do item (o mesmo do checklist do equipamento; vazio = item novo).
    pub id: String,
    /// O que verificar.
    pub texto: String,
    /// A resposta.
    pub resposta: Resposta,
    /// O valor escrito: o número da medição, "sim" ou "nao", a opção da lista, o texto (F11-R01).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub valor: Option<String>,
    /// O formato da pergunta, a seção e o resto (vão junto: viram o checklist do equipamento).
    #[serde(flatten)]
    #[ts(flatten)]
    pub definicao: DefinicaoItem,
    /// A observação.
    #[serde(default)]
    pub observacao: Option<String>,
    /// As fotos.
    #[serde(default)]
    pub fotos: Vec<Foto>,
}

/// O que o RT respondeu sobre uma pendência aberta.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct RespostaPendencia {
    /// A pendência.
    pub pendencia_id: i64,
    /// `true` = corrigido; `false` = ainda pendente.
    pub corrigida: bool,
    /// A observação.
    #[serde(default)]
    pub observacao: Option<String>,
    /// As fotos novas.
    #[serde(default)]
    pub fotos: Vec<Foto>,
    /// O responsável trocado nesta visita (F18-R01); sem nada, fica o que estava.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub responsavel: Option<Responsavel>,
}

/// A pendência fora do checklist (fase 14, F14-R02): o RT escreve na inspeção o que achou e o checklist não pergunta.
/// Ela abre com a inspeção, como a de uma pergunta não conforme.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct PendenciaForaDoChecklist {
    /// O que está pendente.
    pub texto: String,
    /// A categoria: uma seção do checklist ou uma nova, escrita na hora; vazio = sem categoria.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub categoria: Option<String>,
    /// A observação.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub observacao: Option<String>,
    /// As fotos.
    #[serde(default)]
    #[ts(as = "Option<Vec<Foto>>", optional)]
    pub fotos: Vec<Foto>,
    /// Quem resolve (F18-R01); sem nada, o dono do equipamento.
    #[serde(default)]
    #[ts(as = "Option<Responsavel>", optional)]
    pub responsavel: Responsavel,
}

impl PendenciaForaDoChecklist {
    /// O texto da pendência como fica gravado: a categoria antes ("Categoria: texto"), até 300 letras.
    pub fn texto_da_pendencia(&self) -> String {
        match self.categoria.as_deref() {
            Some(c) => format!("{c}: {}", self.texto),
            None => self.texto.clone(),
        }
        .chars()
        .take(300)
        .collect()
    }
}

/// Uma assinatura da inspeção (F11-R05): o desenho com o dedo, em PNG no cofre, com o nome e o cargo. Nenhum CPF.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(rename = "AssinaturaInspecao")]
pub struct Assinatura {
    /// O papel pedido pelo modelo ("Responsável na obra", "Responsável técnico").
    pub papel: String,
    /// Quem assinou.
    pub nome: String,
    /// O cargo ou o registro ("Mestre de obras", "CREA-MG 000000").
    #[serde(default)]
    #[ts(optional = nullable)]
    pub cargo: Option<String>,
    /// O desenho (PNG).
    pub imagem: Foto,
}

/// A inspeção como o celular (ou a tela do ERP) manda.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct NovaInspecao {
    /// O identificador que o celular deu (a mesma inspeção entra uma vez só).
    pub uuid: String,
    /// O equipamento.
    pub equipamento_id: i64,
    /// O dia da inspeção.
    pub data: NaiveDate,
    /// Os itens respondidos, na ordem: viram o checklist do equipamento.
    pub itens: Vec<ItemRespondido>,
    /// As respostas às pendências abertas (a que não tem resposta continua).
    #[serde(default)]
    pub pendencias: Vec<RespostaPendencia>,
    /// Observações gerais.
    #[serde(default)]
    pub observacoes: Option<String>,
    /// As assinaturas (F11-R05).
    #[serde(default)]
    #[ts(as = "Option<Vec<Assinatura>>", optional)]
    pub assinaturas: Vec<Assinatura>,
    /// O modelo de checklist que a inspeção seguiu (F11-R02); o relatório sai com os blocos dele.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub modelo_id: Option<i64>,
    /// As pendências fora do checklist (fase 14, F14-R02); o celular antigo não manda.
    #[serde(default)]
    #[ts(as = "Option<Vec<PendenciaForaDoChecklist>>", optional)]
    pub fora_do_checklist: Vec<PendenciaForaDoChecklist>,
}

enum_texto! {
    /// O que aconteceu com a pendência numa inspeção (o histórico dela).
    Passo {
        /// Abriu nesta inspeção (o item não conforme).
        Aberta => "aberta",
        /// O RT viu e ainda está pendente.
        AindaPendente => "ainda_pendente",
        /// O RT marcou a correção.
        Corrigida => "corrigida",
    }
}

/// Uma vez em que a pendência foi vista.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct PassoPendencia {
    /// A inspeção.
    pub inspecao_id: i64,
    /// O dia.
    pub data: NaiveDate,
    /// Abriu, continua ou foi corrigida.
    pub passo: Passo,
    /// A observação do RT.
    pub observacao: Option<String>,
    /// As fotos.
    pub fotos: Vec<Foto>,
}

/// Uma pendência do equipamento, para a tela e o relatório.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct Pendencia {
    /// Id.
    pub id: i64,
    /// O equipamento.
    pub equipamento_id: i64,
    /// A inspeção que abriu.
    pub inspecao_id: i64,
    /// O item do checklist.
    pub item_id: String,
    /// O que está errado (o texto do item).
    pub texto: String,
    /// Quando abriu.
    pub aberta_em: NaiveDate,
    /// Ainda aberta.
    pub aberta: bool,
    /// Quando foi corrigida.
    pub corrigida_em: Option<NaiveDate>,
    /// Cada vez que foi vista, da primeira à última.
    pub historico: Vec<PassoPendencia>,
    /// Quem resolve (F18-R01): o dono do equipamento ou a obra.
    #[serde(default)]
    #[ts(as = "Option<Responsavel>", optional)]
    pub responsavel: Responsavel,
}

/// Uma pendência aberta, como o plano precisa.
#[derive(Debug, Clone, PartialEq)]
pub struct Aberta {
    /// Id.
    pub id: i64,
    /// O item do checklist que a abriu.
    pub item_id: String,
}

/// O que acontece com as pendências nesta inspeção.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlanoPendencias {
    /// Os itens não conformes que abrem pendência nova (índices em `itens`).
    pub novas: Vec<usize>,
    /// As pendências que fecham, com a resposta.
    pub corrigidas: Vec<RespostaPendencia>,
    /// As pendências que continuam, com a resposta (montada do item quando o RT não respondeu).
    pub continuam: Vec<RespostaPendencia>,
}

/// Texto aparado e cortado; vazio vira nada.
fn limpo(t: &Option<String>, max: usize) -> Option<String> {
    t.as_deref()
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(|x| x.chars().take(max).collect())
}

/// Só foto com o SHA-256 de verdade (protege o caminho no cofre) e extensão de imagem.
pub fn conferir_foto(f: &Foto) -> Resultado<()> {
    let sha = f.sha256.len() == 64
        && f.sha256
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if sha && matches!(f.extensao.as_str(), "jpg" | "jpeg" | "png" | "webp") {
        Ok(())
    } else {
        Err(Erro::validacao("fotos", "Foto inválida: mande de novo"))
    }
}

/// Confere todas as fotos.
fn conferir_fotos(fotos: &[Foto]) -> Resultado<()> {
    fotos.iter().try_for_each(conferir_foto)
}

/// Confere a inspeção: o `uuid`, a data (até amanhã, pelo fuso do celular), os itens (todos respondidos,
/// texto obrigatório, ids únicos; o item sem id ganha um) e as fotos.
pub fn conferir(mut n: NovaInspecao, hoje: NaiveDate) -> Resultado<NovaInspecao> {
    n.uuid = n.uuid.trim().to_string();
    if n.uuid.is_empty() || n.uuid.len() > 64 {
        return Err(Erro::validacao("uuid", "Inspeção sem identificador"));
    }
    if n.data > hoje.succ_opt().unwrap_or(hoje) {
        return Err(Erro::validacao("data", "A data da inspeção está no futuro"));
    }
    if n.itens.is_empty() {
        return Err(Erro::validacao("itens", "O checklist está vazio"));
    }
    let mut usados = HashSet::new();
    let mut livre = 1;
    for i in &mut n.itens {
        i.texto = i.texto.trim().chars().take(300).collect();
        if i.texto.is_empty() {
            return Err(Erro::validacao("itens", "Há um item sem texto"));
        }
        i.id = i.id.trim().chars().take(40).collect();
        while i.id.is_empty() || usados.contains(&i.id) {
            i.id = format!("c{livre}");
            livre += 1;
        }
        usados.insert(i.id.clone());
        i.observacao = limpo(&i.observacao, 2000);
        conferir_fotos(&i.fotos)?;
        conferir_resposta(i)?;
    }
    for a in &mut n.assinaturas {
        a.papel = a.papel.trim().chars().take(80).collect();
        a.nome = a.nome.trim().chars().take(120).collect();
        a.cargo = limpo(&a.cargo, 120);
        if a.papel.is_empty() || a.nome.is_empty() {
            return Err(Erro::validacao(
                "assinaturas",
                "A assinatura está sem o nome de quem assinou",
            ));
        }
        conferir_foto(&a.imagem)?;
    }
    for p in &mut n.pendencias {
        p.observacao = limpo(&p.observacao, 2000);
        conferir_fotos(&p.fotos)?;
    }
    // F14-R02: a pendência fora do checklist tem texto; a categoria vazia some
    for p in &mut n.fora_do_checklist {
        p.texto = p.texto.trim().chars().take(240).collect();
        if p.texto.is_empty() {
            return Err(Erro::validacao(
                "fora_do_checklist",
                "Há uma pendência fora do checklist sem texto",
            ));
        }
        p.categoria = limpo(&p.categoria, 60);
        p.observacao = limpo(&p.observacao, 2000);
        conferir_fotos(&p.fotos)?;
    }
    n.observacoes = limpo(&n.observacoes, 5000);
    Ok(n)
}

/// [F11-R01] A resposta pelo formato: o valor manda (a medição fora da faixa é não conforme, a resposta errada do
/// sim ou não também); "não se aplica" vale em qualquer formato; a foto obrigatória é pedida; "informado" só nos
/// formatos que informam.
fn conferir_resposta(i: &mut ItemRespondido) -> Resultado<()> {
    i.valor = limpo(&i.valor, 500);
    let d = &i.definicao;
    if i.resposta != Resposta::NaoSeAplica && d.formato != Formato::Conformidade {
        let valor = i.valor.as_deref().unwrap_or("");
        i.resposta = resposta_do_valor(d, valor).ok_or_else(|| {
            Erro::validacao(
                "itens",
                format!("A pergunta \"{}\" está sem resposta válida", i.texto),
            )
        })?;
    }
    if d.formato == Formato::Conformidade && i.resposta == Resposta::Informado {
        return Err(Erro::validacao(
            "itens",
            format!(
                "Responda \"{}\": conforme, não conforme ou não se aplica",
                i.texto
            ),
        ));
    }
    if d.foto_obrigatoria && i.resposta != Resposta::NaoSeAplica && i.fotos.is_empty() {
        return Err(Erro::validacao(
            "itens",
            format!("A pergunta \"{}\" pede foto", i.texto),
        ));
    }
    Ok(())
}

/// O checklist que fica no equipamento depois da inspeção: os itens na ordem, com o formato, sem as respostas.
pub fn checklist_de(itens: &[ItemRespondido]) -> Vec<ItemChecklist> {
    itens
        .iter()
        .map(|i| ItemChecklist {
            id: i.id.clone(),
            texto: i.texto.clone(),
            definicao: i.definicao.clone(),
        })
        .collect()
}

/// O plano das pendências (F8-R05), com as `abertas` do equipamento:
/// - "corrigido" fecha; "ainda pendente" continua; resposta a pendência que não está aberta é recusada;
/// - item não conforme sem pendência aberta do mesmo item abre uma nova;
/// - item não conforme com pendência aberta que não fechou agora continua (sem duplicar);
/// - pendência aberta sem resposta continua (com a observação e as fotos do item, se ele veio).
pub fn planejar(n: &NovaInspecao, abertas: &[Aberta]) -> Resultado<PlanoPendencias> {
    let mut plano = PlanoPendencias::default();
    let por_id: HashMap<i64, &Aberta> = abertas.iter().map(|a| (a.id, a)).collect();
    let mut respondidas = HashSet::new();
    for r in &n.pendencias {
        if !por_id.contains_key(&r.pendencia_id) || !respondidas.insert(r.pendencia_id) {
            return Err(Erro::validacao(
                "pendencias",
                "Uma pendência respondida não está aberta",
            ));
        }
        if r.corrigida {
            plano.corrigidas.push(r.clone());
        } else {
            plano.continuam.push(r.clone());
        }
    }
    let item = |id: &str| n.itens.iter().find(|i| i.id == id);
    for a in abertas.iter().filter(|a| !respondidas.contains(&a.id)) {
        let i = item(&a.item_id).filter(|i| i.resposta == Resposta::NaoConforme);
        plano.continuam.push(RespostaPendencia {
            pendencia_id: a.id,
            corrigida: false,
            observacao: i.and_then(|i| i.observacao.clone()),
            fotos: i.map(|i| i.fotos.clone()).unwrap_or_default(),
            responsavel: None,
        });
    }
    // os itens que já têm pendência aberta que continua não abrem outra
    let continua: HashSet<&str> = plano
        .continuam
        .iter()
        .filter_map(|r| por_id.get(&r.pendencia_id).map(|a| a.item_id.as_str()))
        .collect();
    plano.novas = n
        .itens
        .iter()
        .enumerate()
        .filter(|(_, i)| i.resposta == Resposta::NaoConforme && !continua.contains(i.id.as_str()))
        .map(|(k, _)| k)
        .collect();
    Ok(plano)
}

#[cfg(test)]
#[path = "inspecao_testes.rs"]
mod testes;
