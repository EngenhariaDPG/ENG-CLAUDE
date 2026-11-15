//! O que está ligado (2.35): cada função do Eng que depende de algo de fora (IA, e-mail, bases,
//! Maps, navegador, PNCP, backup), se está funcionando, o que se perde sem ela e onde ligar. As
//! regras de cada item são funções puras (testadas); `App::funcoes_ligadas` só junta as situações.

use super::App;
use crate::erro::Resultado;
use serde::Serialize;
use ts_rs::TS;

/// Situação de uma função.
#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EstadoFuncao {
    /// funcionando
    Ligado,
    /// funciona com limitação ou precisa de atenção
    Atencao,
    /// desligada
    Desligado,
}

/// Uma função do Eng e a situação dela.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct FuncaoLigada {
    /// identificador
    pub id: &'static str,
    /// área (Base, Prospecção, Contato, Licitações)
    pub area: &'static str,
    /// nome para a tela
    pub nome: &'static str,
    /// situação
    pub estado: EstadoFuncao,
    /// a situação em uma frase
    pub texto: String,
    /// o que fica faltando sem ela (vazio quando ligada)
    pub sem_isso: Option<&'static str>,
    /// seção das Configurações onde se liga (âncora); vazio = sem ajuste
    pub secao: Option<&'static str>,
}

fn f(
    id: &'static str,
    area: &'static str,
    nome: &'static str,
    estado: EstadoFuncao,
    texto: impl Into<String>,
    sem_isso: &'static str,
    secao: Option<&'static str>,
) -> FuncaoLigada {
    FuncaoLigada {
        id,
        area,
        nome,
        estado,
        texto: texto.into(),
        sem_isso: (estado != EstadoFuncao::Ligado).then_some(sem_isso),
        secao,
    }
}

use EstadoFuncao::{Atencao, Desligado, Ligado};

/// IA local: instalada (ou externa) e o problema, se houver.
pub fn funcao_ia(instalada: bool, problema: Option<&str>, externa: bool) -> FuncaoLigada {
    let (estado, texto) = match (instalada || externa, problema) {
        (true, None) if externa => (Ligado, "Usando a IA externa configurada".to_string()),
        (true, None) => (Ligado, "Instalada; liga sozinha quando precisa".to_string()),
        (true, Some(p)) => (Atencao, p.to_string()),
        (false, _) => (Desligado, "Nenhum modelo instalado".to_string()),
    };
    f(
        "ia",
        "Prospecção",
        "IA local",
        estado,
        texto,
        "Mensagens saem dos modelos fixos; o Raio-X fica sem resumo e sem sugestões.",
        Some("ia"),
    )
}

/// Base da Receita: as UFs importadas e o mês.
pub fn funcao_receita(ufs: &[(String, String, i64)]) -> FuncaoLigada {
    let texto = if ufs.is_empty() {
        "Nenhuma UF importada".to_string()
    } else {
        let total: i64 = ufs.iter().map(|u| u.2).sum();
        format!(
            "{} · {} estabelecimentos",
            ufs.iter()
                .map(|(uf, mes, _)| format!("{uf} ({mes})"))
                .collect::<Vec<_>>()
                .join(", "),
            eng_plataforma::dinheiro::milhar(total.max(0) as u64)
        )
    };
    f(
        "receita",
        "Prospecção",
        "Base da Receita",
        if ufs.is_empty() { Desligado } else { Ligado },
        texto,
        "Sem empresas para montar campanhas nem para conferir CNPJ.",
        Some("receita"),
    )
}

/// Bases públicas (SIF, licenças, ANTT…): quantas importadas de quantas.
pub fn funcao_bases(importadas: usize, total: usize) -> FuncaoLigada {
    let estado = match importadas {
        0 => Desligado,
        n if n < total => Atencao,
        _ => Ligado,
    };
    f(
        "bases",
        "Prospecção",
        "Bases públicas",
        estado,
        format!("{importadas} de {total} importadas"),
        "O Raio-X perde as evidências dessas bases (SIF, licença ambiental, frota…).",
        Some("bases"),
    )
}

/// Google Maps: lido da página na pesquisa (sem chave) e/ou pela chave na validação.
pub fn funcao_maps(pela_pagina: bool, chave: bool, uso: i64, limite: i64) -> FuncaoLigada {
    let estado = match (pela_pagina, chave) {
        (false, false) => Desligado,
        (_, true) if limite > 0 && uso >= limite && !pela_pagina => Atencao,
        _ => Ligado,
    };
    let texto = match (pela_pagina, chave) {
        (true, true) => {
            format!("Lido da página na pesquisa; chave também ({uso} de {limite} no mês)")
        }
        (true, false) => "Lido da página na pesquisa (sem chave)".to_string(),
        (false, true) => format!("Só pela chave: {uso} de {limite} consultas no mês"),
        (false, false) => "Desligado (sem leitura da página e sem chave)".to_string(),
    };
    f(
        "maps",
        "Prospecção",
        "Google Maps",
        estado,
        texto,
        "Sem telefone, endereço e site confirmados pelo Maps; a validação usa só o site e a Receita.",
        Some("campanhas"),
    )
}

/// Busca na web: o buscador em uso, a janela e a última verificação pedida.
pub fn funcao_busca(
    pesquisar: bool,
    buscador: &str,
    visivel: bool,
    verificacao_ha_min: Option<i64>,
) -> FuncaoLigada {
    let janela = if visivel {
        "janela visível"
    } else {
        "sem janela"
    };
    let (estado, texto) = match (pesquisar, verificacao_ha_min) {
        (false, _) => (Desligado, "Pesquisa na internet desligada".to_string()),
        (true, Some(m)) if m < 60 => (
            Atencao,
            format!(
                "{buscador} · {janela} · pediu \"não sou um robô\" há {m} min{}",
                if visivel {
                    " (resolva na janela)"
                } else {
                    " (ligue a janela visível para resolver)"
                }
            ),
        ),
        (true, _) => (Ligado, format!("{buscador} · {janela}")),
    };
    f(
        "busca",
        "Prospecção",
        "Busca na web",
        estado,
        texto,
        "O Raio-X fica só com os dados da Receita: sem site, sem redes e sem contatos achados.",
        Some("campanhas"),
    )
}

/// Fila de pesquisa das campanhas e o navegador que ela usa.
pub fn funcao_fila(pausada: bool, situacao: &str, navegador: bool) -> FuncaoLigada {
    let (estado, texto) = if pausada {
        (
            Atencao,
            "Pausada: nenhuma campanha é pesquisada".to_string(),
        )
    } else {
        let nav = if navegador {
            ""
        } else {
            " · pesquisa sem o navegador"
        };
        let st = match situacao {
            "trabalhando" => "Pesquisando agora",
            "aguardando" => "Em dia",
            "sem_ia" => "Sem IA: pesquisa sem mensagens",
            "sem_banco" => "Sem banco",
            _ => "Parada (roda com o Eng aberto)",
        };
        let e = if matches!(situacao, "sem_banco") {
            Desligado
        } else if matches!(situacao, "sem_ia" | "parada") || !navegador {
            Atencao
        } else {
            Ligado
        };
        (e, format!("{st}{nav}"))
    };
    f(
        "fila",
        "Prospecção",
        "Fila de pesquisa",
        estado,
        texto,
        "Os leads novos não são pesquisados nem ganham mensagem sozinhos.",
        Some("campanhas"),
    )
}

/// Envio de e-mail: senha de app, ligado e o último erro.
pub fn funcao_email(tem_senha: bool, ativo: bool, erro: Option<&str>) -> FuncaoLigada {
    let (estado, texto) = match (tem_senha && ativo, erro) {
        (false, _) if tem_senha => (Desligado, "Configurado, mas desligado".to_string()),
        (false, _) => (Desligado, "Sem a senha de app do Gmail".to_string()),
        (true, Some(e)) => (Atencao, format!("Último erro: {e}")),
        (true, None) => (Ligado, "Enviando no ritmo seguro".to_string()),
    };
    f(
        "email",
        "Contato",
        "Envio de e-mail",
        estado,
        texto,
        "Os e-mails das campanhas não saem; copie e mande pelo seu e-mail.",
        Some("email"),
    )
}

/// Leitura das respostas e do formulário do site.
pub fn funcao_leitura(tem_senha: bool, ler: bool, remetentes_formulario: usize) -> FuncaoLigada {
    let (estado, texto) = match (tem_senha && ler, remetentes_formulario) {
        (false, _) => (Desligado, "Não lê a caixa de entrada".to_string()),
        (true, 0) => (
            Atencao,
            "Lê as respostas; o formulário do site não está configurado".to_string(),
        ),
        (true, n) => (
            Ligado,
            format!("Lê as respostas e o formulário do site ({n} remetente(s))"),
        ),
    };
    f(
        "leitura",
        "Contato",
        "Respostas e formulário do site",
        estado,
        texto,
        "Respostas de clientes e contatos do site não entram sozinhos (registre à mão em Entradas).",
        Some("email"),
    )
}

/// Integração com o Eng ERP: porta aberta, último contato do ERP e avisos com erro.
pub fn funcao_erp(
    ativo: bool,
    erro_porta: Option<&str>,
    contato_ha_horas: Option<i64>,
    pendentes: i64,
    com_erro: i64,
) -> FuncaoLigada {
    let (estado, texto) = match (ativo, erro_porta, contato_ha_horas) {
        (false, _, _) => (
            Desligado,
            "Desligada (ligue quando tiver o Eng ERP)".to_string(),
        ),
        (true, Some(e), _) => (Atencao, e.to_string()),
        (true, None, None) => (
            Atencao,
            "Porta aberta; o ERP ainda não conversou".to_string(),
        ),
        (true, None, Some(h)) if com_erro > 0 => (
            Atencao,
            format!("{com_erro} aviso(s) do ERP com erro · último contato há {h} h"),
        ),
        (true, None, Some(h)) if h > 24 && pendentes > 0 => (
            Atencao,
            format!("O ERP não busca há {h} h ({pendentes} mudança(s) esperando)"),
        ),
        (true, None, Some(h)) => (
            Ligado,
            format!("Conversando · último contato há {h} h · {pendentes} mudança(s) para buscar"),
        ),
    };
    f(
        "erp",
        "Integração",
        "Eng ERP",
        estado,
        texto,
        "Vendas, clientes e serviços não chegam ao ERP; contratos, OS e faturas não voltam para a carteira.",
        Some("integracao"),
    )
}

/// WhatsApp: só links, por decisão (sem automação).
pub fn funcao_whatsapp() -> FuncaoLigada {
    f(
        "whatsapp",
        "Contato",
        "WhatsApp",
        Ligado,
        "Abre o WhatsApp com a mensagem pronta (sem envio automático, por decisão)",
        "",
        None,
    )
}

/// Licitações: dias desde a última busca no PNCP.
pub fn funcao_licitacoes(dias_desde_busca: Option<i64>) -> FuncaoLigada {
    let (estado, texto) = match dias_desde_busca {
        None => (Desligado, "Nunca buscou no PNCP".to_string()),
        Some(d) if d > 7 => (Atencao, format!("Última busca há {d} dias")),
        Some(0) => (Ligado, "Buscou hoje".to_string()),
        Some(d) => (Ligado, format!("Última busca há {d} dia(s)")),
    };
    f(
        "licitacoes",
        "Licitações",
        "Editais do PNCP",
        estado,
        texto,
        "Editais novos não aparecem em Licitações (clique \"Buscar agora\" lá).",
        None,
    )
}

/// Backup diário.
pub fn funcao_backup(ok: bool, automatico: bool, texto: &str) -> FuncaoLigada {
    let estado = match (ok, automatico) {
        (false, _) => Atencao,
        (true, false) => Desligado,
        (true, true) => Ligado,
    };
    f(
        "backup",
        "Base",
        "Backup diário",
        estado,
        texto,
        "Um defeito no disco leva os dados; faça um backup à mão e ligue o automático.",
        Some("sistema"),
    )
}

/// Atualização do Eng.
pub fn funcao_atualizacao(nova: Option<&str>) -> FuncaoLigada {
    let (estado, texto) = match nova {
        Some(v) => (Atencao, format!("Versão {v} disponível")),
        None => (Ligado, "Em dia".to_string()),
    };
    f(
        "atualizacao",
        "Base",
        "Atualização",
        estado,
        texto,
        "Correções novas ficam de fora até atualizar.",
        Some("sistema"),
    )
}

impl App {
    /// O que está ligado (Configurações → O que está ligado).
    pub(crate) async fn funcoes_ligadas(&self) -> Resultado<Vec<FuncaoLigada>> {
        let cfg = self.config.read().await.clone();
        let sup = self.supervisor_status().await?;
        let item = |id: &str| sup.itens.iter().find(|i| i.id == id).cloned();
        let mut l = Vec::new();
        if let Some(b) = item("banco") {
            l.push(f(
                "banco",
                "Base",
                "Banco de dados",
                if b.ok { Ligado } else { Desligado },
                b.texto,
                "Nada funciona sem o banco.",
                Some("sistema"),
            ));
        }
        if let Some(b) = item("backup") {
            l.push(funcao_backup(b.ok, cfg.backup.automatico, &b.texto));
        }
        let atualizacao = self.atualizacao_status();
        l.push(funcao_atualizacao(
            atualizacao.disponivel.as_ref().map(|m| m.versao.as_str()),
        ));
        let inst = crate::ia::instalacao(&cfg.ia);
        l.push(funcao_ia(
            inst.instalado,
            inst.problema.as_deref(),
            inst.externo,
        ));
        if self.db().await.is_err() {
            return Ok(l);
        }
        self.ligadas_prospeccao(&cfg, &mut l).await?;
        self.ligadas_contato(&mut l).await?;
        Ok(l)
    }

    /// Receita, bases, busca na web, Google Maps e a fila.
    async fn ligadas_prospeccao(
        &self,
        cfg: &crate::config::Config,
        l: &mut Vec<FuncaoLigada>,
    ) -> Resultado<()> {
        let receita = self.receita_status().await?;
        let ufs: Vec<(String, String, i64)> = receita
            .importadas
            .iter()
            .map(|u| (u.uf.clone(), u.mes.clone(), i64::from(u.estabelecimentos)))
            .collect();
        l.push(funcao_receita(&ufs));
        let bases = self.bases_status().await?;
        l.push(funcao_bases(
            bases
                .bases
                .iter()
                .filter(|b| b.importado_em.is_some())
                .count(),
            bases.bases.len(),
        ));
        let fila = self.fila_status().await?;
        let c = &cfg.campanhas;
        let nome_buscador = fila.estado.buscador.clone().unwrap_or_else(|| {
            match c.buscador.as_str() {
                "google" => "Google",
                "bing" => "Bing",
                _ => "DuckDuckGo",
            }
            .to_string()
        });
        let verificacao = fila
            .estado
            .verificacao_em
            .map(|t| (crate::db::agora() - t).num_minutes().max(0));
        l.push(funcao_busca(
            c.pesquisar_web,
            &nome_buscador,
            c.mostrar_navegador,
            verificacao,
        ));
        let v = self.validacao_status().await?;
        l.push(funcao_maps(
            c.pesquisar_web && c.usar_navegador && c.ler_maps,
            v.maps.maps_configurado,
            v.maps.maps_uso_mes,
            i64::from(v.maps.maps_limite_mes),
        ));
        l.push(funcao_fila(
            cfg.campanhas.fila_pausada,
            &fila.estado.situacao,
            cfg.campanhas.usar_navegador,
        ));
        Ok(())
    }

    /// E-mail, leitura das respostas, WhatsApp e licitações.
    async fn ligadas_contato(&self, l: &mut Vec<FuncaoLigada>) -> Resultado<()> {
        let em = self.email_status().await?;
        l.push(funcao_email(
            em.config.tem_senha,
            em.config.config.ativo,
            em.correio.ultimo_erro.as_deref(),
        ));
        l.push(funcao_leitura(
            em.config.tem_senha,
            em.config.config.ler_respostas,
            em.config.config.formulario_remetentes.len(),
        ));
        l.push(funcao_whatsapp());
        let db = self.db().await?;
        let buscado = crate::editais::dias_desde_a_busca(&db).await?;
        l.push(funcao_licitacoes(buscado));
        let tela = self.integracao_tela().await?;
        let sit = tela.situacao.as_ref();
        l.push(funcao_erp(
            tela.config.ativo,
            tela.porta.erro.as_deref(),
            sit.and_then(|s| s.ultimo_contato)
                .map(|t| (crate::db::agora() - t).num_hours().max(0)),
            sit.map(|s| s.pendentes).unwrap_or(0),
            sit.map(|s| s.avisos_com_erro).unwrap_or(0),
        ));
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn situacao_de_cada_funcao() {
        assert_eq!(funcao_ia(false, None, false).estado, Desligado);
        assert!(funcao_ia(false, None, false).sem_isso.is_some());
        assert_eq!(funcao_ia(true, None, false).sem_isso, None);
        assert_eq!(
            funcao_ia(true, Some("Memória curta"), false).estado,
            Atencao
        );
        assert_eq!(funcao_ia(false, None, true).estado, Ligado);
        assert_eq!(funcao_receita(&[]).estado, Desligado);
        let r = funcao_receita(&[("MG".into(), "2026-10".into(), 1_234_567)]);
        assert_eq!(
            (r.estado, r.texto.as_str()),
            (Ligado, "MG (2026-10) · 1.234.567 estabelecimentos")
        );
        assert_eq!(funcao_bases(0, 6).estado, Desligado);
        assert_eq!(funcao_bases(3, 6).estado, Atencao);
        assert_eq!(funcao_bases(6, 6).estado, Ligado);
        assert_eq!(funcao_maps(false, false, 0, 0).estado, Desligado);
        assert_eq!(funcao_maps(false, true, 500, 500).estado, Atencao);
        assert_eq!(funcao_maps(true, false, 0, 0).estado, Ligado);
        assert_eq!(
            funcao_busca(true, "Google", false, None).texto,
            "Google · sem janela"
        );
        assert_eq!(funcao_busca(true, "Google", false, Some(5)).estado, Atencao);
        assert_eq!(funcao_busca(true, "Google", true, Some(500)).estado, Ligado);
        assert_eq!(funcao_busca(false, "Google", true, None).estado, Desligado);
        assert_eq!(funcao_fila(true, "aguardando", true).estado, Atencao);
        assert_eq!(funcao_fila(false, "aguardando", true).estado, Ligado);
        assert_eq!(funcao_fila(false, "sem_ia", true).estado, Atencao);
        assert_eq!(
            funcao_email(false, false, None).texto,
            "Sem a senha de app do Gmail"
        );
        assert_eq!(funcao_email(true, true, Some("auth")).estado, Atencao);
        assert_eq!(funcao_leitura(true, true, 0).estado, Atencao);
        assert_eq!(funcao_leitura(true, true, 1).estado, Ligado);
        assert_eq!(funcao_licitacoes(None).estado, Desligado);
        assert_eq!(funcao_licitacoes(Some(10)).estado, Atencao);
        assert_eq!(funcao_licitacoes(Some(0)).texto, "Buscou hoje");
        assert_eq!(funcao_backup(true, false, "x").estado, Desligado);
        assert_eq!(funcao_atualizacao(Some("2.36.0")).estado, Atencao);
        assert_eq!(funcao_whatsapp().estado, Ligado);
        assert_eq!(funcao_erp(false, None, None, 0, 0).estado, Desligado);
        assert_eq!(
            funcao_erp(true, Some("porta em uso"), None, 0, 0).estado,
            Atencao
        );
        assert_eq!(funcao_erp(true, None, None, 3, 0).estado, Atencao);
        assert_eq!(funcao_erp(true, None, Some(2), 0, 0).estado, Ligado);
        assert_eq!(funcao_erp(true, None, Some(30), 5, 0).estado, Atencao);
        assert!(funcao_erp(true, None, Some(1), 0, 2)
            .texto
            .starts_with("2 aviso(s)"));
    }
}
