//! [F26-R02] O programa e o computador: versão, banco, disco, as peças do supervisor e as tarefas de fundo; e as
//! integrações configuradas (pesquisa, IA, e-mail, chaves e mapas), sem mostrar nenhuma chave.

use super::repositorio::Relatorios;
use super::{item, milhar, tamanho, ItemRelatorio};
use eng_plataforma::erro::Resultado;
use eng_plataforma::tarefa::SituacaoTarefa;
use eng_sistema::config::Config;
use eng_sistema::db::Db;

/// Abaixo disso, o disco da pasta de dados fica em atenção (5 GB); abaixo de 1 GB, falha.
const DISCO_ATENCAO: u64 = 5_000_000_000;
/// Abaixo disso, falha.
const DISCO_FALHA: u64 = 1_000_000_000;

/// O que o `App` sabe do programa e passa para o relatório.
#[derive(Debug, Clone, Default)]
pub struct DadosDoPrograma {
    /// Versão do Eng CRM.
    pub versao: String,
    /// O banco é o embutido (ou uma conexão a outro PostgreSQL).
    pub embutido: bool,
    /// Espaço livre no disco da pasta de dados.
    pub disco_livre: Option<u64>,
    /// As peças do supervisor: nome, funciona, situação.
    pub supervisor: Vec<(String, bool, String)>,
    /// As tarefas de fundo.
    pub tarefas: Vec<SituacaoTarefa>,
    /// O último erro do correio (envio e leitura de e-mails).
    pub correio_erro: Option<String>,
}

/// [F26-R02] Os itens do programa e do computador.
pub async fn itens_do_programa(db: &Db, d: &DadosDoPrograma) -> Resultado<Vec<ItemRelatorio>> {
    let mut v = vec![
        item("Versão do Eng CRM", "info", &d.versao, ""),
        item(
            "Sistema",
            "info",
            format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH),
            "",
        ),
    ];
    let (pg, bytes) = Relatorios::banco(db).await?;
    v.push(item(
        "Banco de dados",
        "ok",
        format!("PostgreSQL {pg}, {}", tamanho(bytes)),
        if d.embutido { "o banco embutido do Eng" } else { "conexão a outro PostgreSQL" },
    ));
    let maiores = Relatorios::maiores_tabelas(db, 6).await?;
    v.push(item(
        "Maiores tabelas",
        "info",
        maiores
            .iter()
            .map(|(t, b)| format!("{t} {}", tamanho(*b)))
            .collect::<Vec<_>>()
            .join("; "),
        "",
    ));
    v.push(item_disco(d.disco_livre));
    for (nome, ok, texto) in &d.supervisor {
        v.push(item(nome, if *ok { "ok" } else { "falha" }, texto, ""));
    }
    v.extend(d.tarefas.iter().map(item_tarefa));
    if let Some(e) = &d.correio_erro {
        v.push(item("Correio (e-mails)", "atencao", "o último envio ou leitura falhou", super::sem_identificacao(e)));
    }
    Ok(v)
}

/// O espaço livre no disco da pasta de dados.
fn item_disco(livre: Option<u64>) -> ItemRelatorio {
    match livre {
        Some(b) => item(
            "Espaço livre no disco dos dados",
            if b < DISCO_FALHA {
                "falha"
            } else if b < DISCO_ATENCAO {
                "atencao"
            } else {
                "ok"
            },
            tamanho(b as i64),
            if b < DISCO_ATENCAO { "as importações da Receita e das bases precisam de espaço" } else { "" },
        ),
        None => item("Espaço livre no disco dos dados", "info", "não deu para medir", ""),
    }
}

/// Uma tarefa de fundo: o último erro vira atenção.
fn item_tarefa(t: &SituacaoTarefa) -> ItemRelatorio {
    let valor = match t.ultima_volta {
        Some(u) => format!("{} volta(s), a última em {}", milhar(t.voltas as i64), u.format("%d/%m %H:%M")),
        None => "ainda não rodou desde que o servidor ligou".into(),
    };
    match &t.ultimo_erro {
        Some(e) => item(
            format!("Tarefa de fundo: {}", t.nome),
            "atencao",
            valor,
            super::sem_identificacao(e),
        ),
        None => item(format!("Tarefa de fundo: {}", t.nome), "ok", valor, ""),
    }
}

/// Configurada ou falta (a chave nunca aparece).
fn tem(chave: &str) -> bool {
    !chave.trim().is_empty()
}

/// [F26-R02] As integrações configuradas.
pub fn itens_das_integracoes(cfg: &Config) -> Vec<ItemRelatorio> {
    let c = &cfg.campanhas;
    let mut v = vec![item(
        "Pesquisa na internet (site, busca e fontes do Raio-X)",
        if c.pesquisar_web { "ok" } else { "atencao" },
        if c.pesquisar_web { "ligada" } else { "desligada" },
        if c.pesquisar_web {
            format!("buscador: {}; Google Maps pela página: {}", c.buscador, if c.ler_maps { "sim" } else { "não" })
        } else {
            "o Raio-X fica só com a base da Receita e as bases importadas".into()
        },
    )];
    let navegador = eng_sistema::navegador::localizar(c.navegador.as_deref());
    v.push(item(
        "Navegador da pesquisa",
        match (c.usar_navegador, &navegador) {
            (false, _) => "info",
            (true, Some(_)) => "ok",
            (true, None) => "falha",
        },
        match (c.usar_navegador, &navegador) {
            (false, _) => "desligado".to_string(),
            (true, Some(_)) => "achado no computador".to_string(),
            (true, None) => "não achado".to_string(),
        },
        if c.usar_navegador && navegador.is_none() {
            "sem Chrome ou Edge, o Google Maps e a busca pelo navegador não funcionam"
        } else {
            ""
        },
    ));
    let ia = eng_sistema::ia::instalacao(&cfg.ia);
    v.push(item(
        "IA local",
        if ia.problema.is_none() { "ok" } else { "atencao" },
        if ia.problema.is_none() { "instalada" } else { "não disponível" },
        ia.problema.clone().unwrap_or_default(),
    ));
    v.push(item(
        "E-mail (envio e leitura)",
        match (cfg.email.ativo, cfg.email.configurado()) {
            (true, true) => "ok",
            (true, false) => "falha",
            _ => "info",
        },
        if cfg.email.ativo { "ligado" } else { "desligado" },
        format!(
            "servidor {}:{}; endereço e senha {}",
            cfg.email.smtp_host,
            cfg.email.smtp_porta,
            if cfg.email.configurado() { "configurados" } else { "faltam" }
        ),
    ));
    v.extend(itens_das_chaves(cfg));
    v
}

/// As chaves das fontes pagas ou com cadastro, a dos mapas e a porta do ERP.
fn itens_das_chaves(cfg: &Config) -> Vec<ItemRelatorio> {
    let val = &cfg.validacao;
    let mapas = &cfg.mapas;
    let chave_do_mapa = match mapas.fornecedor.as_str() {
        "esri" => Some(tem(&mapas.esri_chave)),
        "mapbox" => Some(tem(&mapas.mapbox_chave)),
        "google" => Some(tem(&mapas.google_chave)),
        _ => None,
    };
    vec![
        item(
            "Chave do Google Maps (validação dos contatos)",
            if tem(&val.maps_chave) { "ok" } else { "info" },
            if tem(&val.maps_chave) { "configurada" } else { "falta" },
            format!("limite de {} consultas por mês", milhar(val.maps_limite_mes as i64)),
        ),
        item(
            "Chave do Portal da Transparência",
            if tem(&val.transparencia_chave) { "ok" } else { "atencao" },
            if tem(&val.transparencia_chave) { "configurada" } else { "falta" },
            if tem(&val.transparencia_chave) {
                ""
            } else {
                "sem a chave, o Raio-X pula os contratos federais (cadastro grátis no portal)"
            },
        ),
        item(
            "Mapa (fundo das telas)",
            if chave_do_mapa == Some(false) { "falha" } else { "ok" },
            if mapas.fornecedor.is_empty() { "padrão".to_string() } else { mapas.fornecedor.clone() },
            if chave_do_mapa == Some(false) { "o fornecedor escolhido pede uma chave que falta" } else { "" },
        ),
        item(
            "Integração com o Eng ERP",
            if cfg.integracao.ativo && !tem(&cfg.integracao.chave) { "falha" } else { "info" },
            if cfg.integracao.ativo {
                format!("ligada na porta {}", cfg.integracao.porta)
            } else {
                "desligada".into()
            },
            if cfg.integracao.ativo && !tem(&cfg.integracao.chave) { "falta a chave da integração" } else { "" },
        ),
        item(
            "Redes sociais com a conta do escritório",
            "info",
            if cfg.campanhas.redes_com_login { "ligadas" } else { "desligadas" },
            "",
        ),
    ]
}
