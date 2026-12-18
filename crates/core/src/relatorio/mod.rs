//! O relatório de funcionamento (fase 26, `docs/acabamento/fase-26.md`): o Eng CRM instalado confere o que funciona
//! e o que não funciona e grava tudo num arquivo de texto (Markdown) que o Denys manda para o Claude.
//!
//! | Seção | Arquivo | Requisito |
//! | --- | --- | --- |
//! | Programa e computador; integrações configuradas | [`programa`] | F26-R02 |
//! | Bases locais; cruzamentos entre as bases | [`bases`] | F26-R03, F26-R04 |
//! | Uso das fontes no Raio-X | [`uso`] | F26-R05 |
//! | Teste ao vivo das fontes | [`ao_vivo`] | F26-R06 |
//! | O SQL (só leitura) | [`repositorio`] | — |
//!
//! Regras: o relatório não leva dado de cliente (só contagens, datas e mensagens de erro, sem números de CNPJ e de
//! telefone) nem senha ou chave (só "configurada" ou "falta"). Cada item tem um estado: ok, atenção, falha ou
//! informação; a falha diz o motivo. Quem monta o relatório é o `App` (`api/relatorio.rs`), que tem o banco, a
//! configuração e o supervisor.

pub mod ao_vivo;
pub mod bases;
pub mod programa;
pub mod repositorio;
pub mod uso;

use chrono::NaiveDateTime;
use eng_plataforma::erro::Resultado;
use eng_plataforma::tarefa::Progresso;
use serde::Serialize;
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// Um item do relatório.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ItemRelatorio {
    /// O que foi conferido ("Base da Receita — MG").
    pub nome: String,
    /// ok, atencao, falha ou info.
    pub estado: String,
    /// O número ou a situação em poucas palavras ("4.512.330 estabelecimentos").
    pub valor: String,
    /// O porquê do estado, o erro ou o que fazer (pode ser vazio).
    pub detalhe: String,
}

/// Uma seção do relatório.
#[derive(Debug, Clone, Serialize, TS)]
pub struct SecaoRelatorio {
    /// Título da seção.
    pub titulo: String,
    /// O que a seção confere, em uma frase.
    pub explicacao: String,
    /// Os itens, na ordem.
    pub itens: Vec<ItemRelatorio>,
}

/// [F26-R01] O relatório de funcionamento inteiro.
#[derive(Debug, Clone, Serialize, TS)]
pub struct RelatorioFuncionamento {
    /// Versão do Eng CRM.
    pub versao: String,
    /// Quando foi gerado.
    pub gerado_em: NaiveDateTime,
    /// O teste ao vivo das fontes foi feito.
    pub ao_vivo: bool,
    /// Quanto tempo levou.
    pub segundos: f64,
    /// Itens com falha.
    pub falhas: u32,
    /// Itens com atenção.
    pub atencoes: u32,
    /// As seções.
    pub secoes: Vec<SecaoRelatorio>,
    /// O arquivo gravado.
    pub arquivo: Option<String>,
}

/// [F26-R01] O último relatório e a geração em andamento (a tela pergunta de tempos em tempos).
#[derive(Debug, Clone, Serialize, TS)]
pub struct SituacaoRelatorio {
    /// O último relatório gerado desde que o servidor ligou.
    pub relatorio: Option<RelatorioFuncionamento>,
    /// A geração em andamento (ou a última).
    pub tarefa: Progresso,
}

/// Um item com estado.
pub fn item(nome: impl Into<String>, estado: &str, valor: impl Into<String>, detalhe: impl Into<String>) -> ItemRelatorio {
    ItemRelatorio {
        nome: nome.into(),
        estado: estado.into(),
        valor: valor.into(),
        detalhe: detalhe.into(),
    }
}

/// Uma seção.
pub fn secao(titulo: &str, explicacao: &str, itens: Vec<ItemRelatorio>) -> SecaoRelatorio {
    SecaoRelatorio {
        titulo: titulo.into(),
        explicacao: explicacao.into(),
        itens,
    }
}

/// A seção que não deu para montar (o banco caiu no meio, por exemplo): uma falha com o erro, sem derrubar o resto.
pub fn secao_ou_falha(titulo: &str, explicacao: &str, r: Resultado<Vec<ItemRelatorio>>) -> SecaoRelatorio {
    match r {
        Ok(itens) => secao(titulo, explicacao, itens),
        Err(e) => secao(
            titulo,
            explicacao,
            vec![item("Montar a seção", "falha", "não deu", sem_identificacao(&e.to_string()))],
        ),
    }
}

/// Junta as seções e conta as falhas e as atenções.
pub fn juntar(versao: &str, ao_vivo: bool, segundos: f64, secoes: Vec<SecaoRelatorio>) -> RelatorioFuncionamento {
    let contar = |e: &str| {
        secoes
            .iter()
            .flat_map(|s| &s.itens)
            .filter(|i| i.estado == e)
            .count() as u32
    };
    RelatorioFuncionamento {
        versao: versao.into(),
        gerado_em: eng_plataforma::tempo::agora(),
        ao_vivo,
        segundos,
        falhas: contar("falha"),
        atencoes: contar("atencao"),
        secoes,
        arquivo: None,
    }
}

/// [F26-R01] Monta as seções, uma depois da outra. Uma seção que falha vira um item de falha e não derruba as outras.
pub async fn montar(
    db: &eng_sistema::db::Db,
    cfg: &eng_sistema::config::Config,
    ia: &eng_sistema::ia::Ia,
    dados: &programa::DadosDoPrograma,
    ao_vivo: bool,
    cnpj: Option<&str>,
    t: &eng_plataforma::tarefa::Trabalho,
) -> Vec<SecaoRelatorio> {
    t.texto("O programa e o computador");
    let mut v = vec![
        secao_ou_falha(
            "Programa e computador",
            "Versão, banco, disco, as peças do supervisor e as tarefas de fundo.",
            programa::itens_do_programa(db, dados).await,
        ),
        secao(
            "Integrações configuradas",
            "Pesquisa, navegador, IA, e-mail, chaves e mapas (as chaves nunca aparecem).",
            programa::itens_das_integracoes(cfg),
        ),
    ];
    t.texto("As bases guardadas no computador");
    let bases = bases::itens_das_bases(db).await;
    let contagens = bases.as_ref().map(|b| b.1.clone()).unwrap_or_default();
    v.push(secao_ou_falha(
        "Bases locais",
        "Cada base guardada no computador: registros, data e idade.",
        bases.map(|b| b.0),
    ));
    t.texto("Os cruzamentos entre as bases");
    v.push(secao_ou_falha(
        "Cruzamentos entre as bases",
        "Se as bases se ligam pelo CNPJ, pelo CNAE e pelo município (zero com as duas bases cheias é falha).",
        bases::itens_dos_cruzamentos(db, &contagens).await,
    ));
    t.texto("O uso das fontes no Raio-X");
    v.push(secao_ou_falha(
        "Uso das fontes no Raio-X (90 dias)",
        "Como cada consulta terminou nos Raio-X gravados e os erros da fila de pesquisa.",
        uso::itens_do_uso(db, contagens.raio_x_90_dias).await,
    ));
    v.push(if ao_vivo {
        secao(
            "Teste ao vivo das fontes",
            "Cada fonte da internet consultada agora, para a empresa de teste, sem gravar Raio-X nem lead.",
            ao_vivo::itens_ao_vivo(db, cfg, ia, cnpj, t).await,
        )
    } else {
        secao(
            "Teste ao vivo das fontes",
            "Não feito nesta vez.",
            vec![item("Teste ao vivo", "info", "não feito", "marque \"Testar as fontes na internet agora\" e gere de novo")],
        )
    });
    v
}

/// Número com o ponto do milhar ("4.512.330").
pub fn milhar(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut saida = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            saida.push('.');
        }
        saida.push(c);
    }
    if n < 0 {
        format!("-{saida}")
    } else {
        saida
    }
}

/// A porcentagem de `parte` em `todo`, com uma casa ("87,5%"); "—" sem base.
pub fn porcento(parte: i64, todo: i64) -> String {
    if todo <= 0 {
        return "—".into();
    }
    format!("{:.1}%", parte as f64 * 100.0 / todo as f64).replace('.', ",")
}

/// Bytes em MB ou GB ("1,8 GB").
pub fn tamanho(bytes: i64) -> String {
    let b = bytes.max(0) as f64;
    if b >= 1e9 {
        format!("{:.1} GB", b / 1e9).replace('.', ",")
    } else {
        format!("{:.0} MB", b / 1e6)
    }
}

/// A data e a idade em dias ("12/12/2026, há 5 dias"); "nunca" sem data.
pub fn quando(d: Option<NaiveDateTime>) -> String {
    match d {
        Some(d) => format!("{}, há {} dia(s)", d.format("%d/%m/%Y"), dias_desde(d)),
        None => "nunca".into(),
    }
}

/// Dias desde a data.
pub fn dias_desde(d: NaiveDateTime) -> i64 {
    (eng_plataforma::tempo::agora() - d).num_days().max(0)
}

/// [F26-R05] A mensagem sem o que identifica alguém: sequências de 8 algarismos ou mais (CNPJ, CPF, telefone, com ou
/// sem pontuação) viram "#", a parte depois do "?" dos endereços sai, e o texto fica com no máximo 220 letras.
pub fn sem_identificacao(texto: &str) -> String {
    let c: Vec<char> = texto.chars().collect();
    let sep = |x: char| matches!(x, '.' | '-' | '/' | ' ' | '(' | ')');
    // um algarismo logo adiante, pulando até dois sinais de pontuação ("(32) 9", "0001-90")
    let digito_adiante = |k: usize| {
        c[k..].iter().take(3).take_while(|x| !x.is_ascii_digit()).all(|x| sep(*x))
            && c[k..].iter().take(3).any(|x| x.is_ascii_digit())
    };
    let mut saida = String::new();
    let mut k = 0;
    while k < c.len() {
        let comeca = c[k].is_ascii_digit() || (c[k] == '(' && digito_adiante(k + 1));
        if !comeca {
            saida.push(c[k]);
            k += 1;
            continue;
        }
        // o número com a pontuação de dentro: anda enquanto há algarismo ou pontuação seguida de algarismo
        let inicio = k;
        while k < c.len() && (c[k].is_ascii_digit() || (sep(c[k]) && digito_adiante(k + 1))) {
            k += 1;
        }
        let pedaco: String = c[inicio..k].iter().collect();
        if pedaco.chars().filter(char::is_ascii_digit).count() >= 8 {
            saida.push('#');
        } else {
            saida.push_str(&pedaco);
        }
    }
    // a consulta dos endereços (https://…?q=nome da empresa) sai inteira, até o espaço; o "?" do texto fica
    let mut limpo = String::new();
    let mut palavra = String::new();
    let mut na_consulta = false;
    for c in saida.chars() {
        if c.is_whitespace() {
            na_consulta = false;
            palavra.clear();
            limpo.push(c);
            continue;
        }
        if c == '?' && !na_consulta && palavra.contains("://") {
            na_consulta = true;
            limpo.push_str("?…");
            continue;
        }
        palavra.push(c);
        if !na_consulta {
            limpo.push(c);
        }
    }
    let limpo = limpo.trim();
    if limpo.chars().count() > 220 {
        format!("{}…", limpo.chars().take(220).collect::<String>())
    } else {
        limpo.to_string()
    }
}

/// O símbolo do estado no arquivo de texto.
fn simbolo(estado: &str) -> &'static str {
    match estado {
        "ok" => "OK",
        "atencao" => "ATENÇÃO",
        "falha" => "FALHA",
        _ => "info",
    }
}

/// Uma célula da tabela Markdown (sem a barra e sem quebra de linha).
fn celula(t: &str) -> String {
    t.replace('|', "/").replace(['\n', '\r'], " ")
}

/// [F26-R01] O relatório em Markdown: o resumo no topo, as falhas e atenções juntas, depois cada seção numa tabela.
pub fn markdown(r: &RelatorioFuncionamento) -> String {
    let mut s = format!(
        "# Relatório de funcionamento do Eng CRM\n\n\
         - Versão: {}\n- Gerado em: {}\n- Teste ao vivo das fontes: {}\n- Tempo: {:.0} s\n\
         - Resultado: **{} falha(s)** e **{} atenção(ões)**\n\n\
         Este arquivo não tem dado de cliente, senha nem chave: só contagens, datas e mensagens de erro.\n",
        r.versao,
        r.gerado_em.format("%d/%m/%Y %H:%M"),
        if r.ao_vivo { "sim" } else { "não (marque a opção para testar a internet)" },
        r.segundos,
        r.falhas,
        r.atencoes
    );
    let problemas: Vec<(&SecaoRelatorio, &ItemRelatorio)> = r
        .secoes
        .iter()
        .flat_map(|sc| sc.itens.iter().map(move |i| (sc, i)))
        .filter(|(_, i)| i.estado == "falha" || i.estado == "atencao")
        .collect();
    if !problemas.is_empty() {
        s.push_str("\n## O que precisa de atenção\n\n");
        for (sc, i) in problemas {
            s.push_str(&format!(
                "- **{}** — {} › {}: {}{}\n",
                simbolo(&i.estado),
                sc.titulo,
                celula(&i.nome),
                celula(&i.valor),
                if i.detalhe.is_empty() { String::new() } else { format!(" ({})", celula(&i.detalhe)) }
            ));
        }
    }
    for sc in &r.secoes {
        s.push_str(&format!("\n## {}\n\n{}\n\n| Estado | Item | Valor | Detalhe |\n| --- | --- | --- | --- |\n", sc.titulo, sc.explicacao));
        for i in &sc.itens {
            s.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                simbolo(&i.estado),
                celula(&i.nome),
                celula(&i.valor),
                celula(&i.detalhe)
            ));
        }
    }
    s
}

/// [F26-R01] Grava o relatório na pasta de diagnóstico: `relatorio-funcionamento-AAAAMMDD-HHMM.md`.
pub fn gravar(pasta: &Path, r: &RelatorioFuncionamento) -> Resultado<PathBuf> {
    std::fs::create_dir_all(pasta)?;
    let arquivo = pasta.join(format!(
        "relatorio-funcionamento-{}.md",
        r.gerado_em.format("%Y%m%d-%H%M")
    ));
    std::fs::write(&arquivo, markdown(r))?;
    Ok(arquivo)
}

#[cfg(test)]
mod testes;
