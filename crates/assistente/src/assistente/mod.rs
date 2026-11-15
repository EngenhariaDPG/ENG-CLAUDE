//! Prumo — o assistente do Eng (2.8, ADR 0016), também no Eng ERP desde a 0.8 (ADR 0044).
//!
//! O motor é um só; cada programa entrega o seu [`Perfil`]: o nome, do que cuida, as ferramentas, o
//! manual e a tradução da ação em comando. O do Eng CRM é [`PERFIL_CRM`]; o do ERP mora no núcleo
//! do ERP (o ERP não depende do CRM).
//!
//! Conversa em português, tira dúvidas sobre o programa (consultando o manual) e opera o Eng por
//! **ferramentas**: cada ferramenta é um comando conhecido de `App::chamar`, com campos descritos.
//! A IA é a local (`ia.rs`), e as respostas são presas a uma gramática: primeiro a IA escolhe a
//! ação (responder ou uma ferramenta) e escreve a mensagem; depois, se for ferramenta, preenche só
//! os campos dela. Assim até modelos pequenos devolvem algo que o Eng sabe executar.
//!
//! Quem executa é a tela, um passo por vez: consultas vão direto; o que grava ou arquiva volta
//! como um cartão para o engenheiro confirmar ([`Perigo`]). O resultado (resumido) entra na
//! conversa e a IA decide o próximo passo.

use eng_plataforma::erro::{Erro, Resultado};
pub use eng_plataforma::texto::normalizar;
use eng_sistema::config::ConfigIa;
use eng_sistema::ia::{self, Esquema, Ia};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

mod conversa;
mod ferramentas;
mod traducao;

pub use conversa::{
    esquema_decisao, esquema_decisao_em, esquema_ferramenta, ids_sem_origem, passo,
};
use ferramentas::*;
pub use ferramentas::{FERRAMENTAS, TELAS};
pub use traducao::{
    comando, conferir_obrigatorios, melhores_cnaes, mesclar, raiz, resumo, resumo_em, Comando,
};
use ts_rs::TS;
use Tipo::*;

/// Nome do assistente.
pub const NOME: &str = "Prumo";

/// Passos de ferramenta por pedido (a tela para aí e pede para o engenheiro continuar).
pub const MAX_PASSOS: usize = 6;

/// Quanto uma ferramenta mexe nos dados (decide se o Prumo pede confirmação)
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum Perigo {
    /// Só lê: executa sem perguntar.
    Consulta,
    /// Cria ou altera: pede confirmação.
    Grava,
    /// Arquiva ("apaga"): pede confirmação, em vermelho.
    Arquiva,
}

/// Tipo de um campo de ferramenta (como o Prumo confere o valor)
#[derive(Debug, Clone, Copy)]
pub enum Tipo {
    /// Texto livre.
    Texto,
    /// Id de um registro.
    Id,
    /// Número (aceita vírgula).
    Numero,
    /// Sim ou não.
    Booleano,
    /// Data (AAAA-MM-DD).
    Data,
    /// Um destes valores.
    Escolha(&'static [&'static str]),
}

/// Um argumento de ferramenta.
#[derive(Debug)]
pub struct Campo {
    /// Nome do argumento (o do comando)
    pub nome: &'static str,
    /// Rótulo para o cartão de confirmação.
    pub rotulo: &'static str,
    /// Tipo do valor.
    pub tipo: Tipo,
    /// Obrigatório.
    pub obrigatorio: bool,
    /// Dica para a IA (formato, exemplos)
    pub dica: &'static str,
}

/// Uma ferramenta do Prumo: uma ação do Eng que a IA pode pedir.
#[derive(Debug)]
pub struct Ferramenta {
    /// Nome da ferramenta (para a IA)
    pub nome: &'static str,
    /// Título para o cartão de confirmação.
    pub titulo: &'static str,
    /// O que a ferramenta faz (para a IA escolher)
    pub descricao: &'static str,
    /// Se pede confirmação, e em que cor.
    pub perigo: Perigo,
    /// Os argumentos.
    pub campos: &'static [Campo],
}

/// O que muda de um programa para outro no Prumo.
#[derive(Debug, Clone, Copy)]
pub struct Perfil {
    /// O nome do programa ("Eng CRM", "Eng ERP").
    pub programa: &'static str,
    /// Do que o programa cuida (entra no texto do sistema da IA).
    pub cuida_de: &'static str,
    /// As ferramentas.
    pub ferramentas: &'static [Ferramenta],
    /// O manual em Markdown (as dúvidas são respondidas com trechos dele).
    pub manual: &'static str,
    /// A ação → o comando do programa.
    pub traduzir: fn(&Acao) -> Resultado<Comando>,
}

impl Perfil {
    /// A ferramenta pelo nome.
    pub fn ferramenta(&self, nome: &str) -> Option<&'static Ferramenta> {
        self.ferramentas.iter().find(|f| f.nome == nome)
    }
}

/// O Prumo do Eng CRM.
pub const PERFIL_CRM: Perfil = Perfil {
    programa: "Eng CRM",
    cuida_de: "clientes, setores, funil de vendas, propostas e campanhas de prospecção",
    ferramentas: FERRAMENTAS,
    manual: MANUAL,
    traduzir: comando,
};

/// A ferramenta do Eng CRM pelo nome.
pub fn ferramenta(nome: &str) -> Option<&'static Ferramenta> {
    PERFIL_CRM.ferramenta(nome)
}

// ===================================================================== conversa

/// Uma mensagem da conversa com o Prumo.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(rename = "MensagemPrumo")]
pub struct Mensagem {
    /// `usuario`, `prumo` ou `resultado` (o que uma ferramenta devolveu, já resumido).
    pub papel: String,
    /// O texto da mensagem.
    pub texto: String,
}

/// Uma ação pedida pela IA: a ferramenta e os argumentos.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Acao {
    /// Nome da ferramenta.
    pub ferramenta: String,
    /// Argumentos.
    #[serde(default)]
    pub args: Map<String, Value>,
}

/// O que a tela faz em seguida.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(rename = "PassoPrumo")]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Passo {
    /// Fala com o engenheiro e espera.
    Resposta {
        /// O que o Prumo diz.
        texto: String,
    },
    /// Executa a ação (consulta) ou mostra o cartão de confirmação (grava/arquiva).
    Acao {
        /// O que o Prumo diz antes da ação.
        texto: String,
        /// A ferramenta e os argumentos.
        acao: Acao,
        /// Título do cartão de confirmação.
        titulo: String,
        /// Os argumentos em linguagem de gente (rótulo, valor).
        resumo: Vec<(String, String)>,
        /// Se pede confirmação, e em que cor.
        perigo: Perigo,
    },
}

// ===================================================================== manual

const MANUAL: &str = include_str!("../../../../docs/MANUAL.md");

fn palavras(t: &str) -> Vec<String> {
    const VAZIAS: &[&str] = &[
        "como", "para", "quero", "onde", "fazer", "faco", "posso", "qual", "quais", "esta", "isso",
        "uma", "com", "que", "dos", "das", "pelo", "pela", "mais", "meu", "minha", "eng",
    ];
    normalizar(t)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.len() >= 3 && !VAZIAS.contains(p))
        .map(|p| p.trim_end_matches('s').to_string())
        .collect()
}

/// Trechos do manual do Eng CRM mais parecidos com a pergunta (no máximo `max` caracteres).
pub fn trechos_do_manual(pergunta: &str, max: usize) -> String {
    trechos(MANUAL, pergunta, max)
}

/// Trechos de `manual` mais parecidos com a pergunta (no máximo `max` caracteres).
pub fn trechos(manual: &str, pergunta: &str, max: usize) -> String {
    let ps = palavras(pergunta);
    if ps.is_empty() {
        return String::new();
    }
    let mut blocos: Vec<(usize, &str)> = manual
        .split("\n\n")
        .map(str::trim)
        .filter(|b| b.len() > 40 && !b.starts_with('#'))
        .map(|b| {
            let n = normalizar(b);
            let pontos = ps.iter().filter(|p| n.contains(p.as_str())).count();
            (pontos, b)
        })
        .filter(|(p, _)| *p > 0)
        .collect();
    blocos.sort_by_key(|b| std::cmp::Reverse(b.0));
    let mut out = String::new();
    for (_, b) in blocos.into_iter().take(3) {
        if out.len() + b.len() > max {
            break;
        }
        out.push_str(b);
        out.push_str("\n\n");
    }
    out.trim().to_string()
}

// ===================================================================== resultados

const CHAVES: &[&str] = &[
    "id",
    "codigo",
    "razao_social",
    "nome_fantasia",
    "nome",
    "titulo",
    "empresa_nome",
    "cidade",
    "uf",
    "cnpj",
    "telefone",
    "email",
    "segmento",
    "status",
    "estagio",
    "situacao",
    "tipo",
    "valor",
    "valor_estimado",
    "preco_base",
    "data",
    "data_agendada",
    "vencimento",
    "descricao",
    "total",
    "leads",
    // do Eng ERP (0.8): cliente, prazos e situação de orçamento, contrato e OS
    "parceiro_nome",
    "documento",
    "inicio",
    "fim",
    "data_prevista",
    "valido_ate",
    "atrasada",
    "contrato_codigo",
    // do Eng ERP (1.1): documentos — a ficha, de quem é, a validade e o painel
    "dados",
    "numero",
    "validade",
    "alvo_nome",
    "arquivo",
    "vencidos",
    "vencendo",
    "lista",
    // do Eng ERP (1.2): projetos — situação, %, prazos, cronograma e o que está atrasado
    "resumo",
    "percentual",
    "atrasado",
    "entrega_prevista",
    "etapas_atrasadas",
    "calculo",
    "etapas",
    "itens",
    "critica",
    "etapa",
    "cliente",
    "responsavel",
    "atrasados",
    "em_andamento",
];

fn reduzir(v: &Value, nivel: usize) -> Value {
    match v {
        Value::Array(a) => {
            let mut l: Vec<Value> = a.iter().take(12).map(|x| reduzir(x, nivel + 1)).collect();
            if a.len() > 12 {
                l.push(json!(format!("… e mais {}", a.len() - 12)));
            }
            Value::Array(l)
        }
        Value::Object(o) => {
            let mut m = Map::new();
            for k in CHAVES {
                if let Some(x) = o.get(*k) {
                    if !x.is_null() && x != "" {
                        m.insert((*k).into(), reduzir(x, nivel + 1));
                    }
                }
            }
            // primeiro nível de uma ficha: listas viram contagem (e as 3 primeiras)
            if nivel == 0 {
                for (k, x) in o {
                    if let Value::Array(a) = x {
                        if !a.is_empty() && !m.contains_key(k) {
                            m.insert(
                                k.clone(),
                                json!({ "quantidade": a.len(), "primeiros": reduzir(&Value::Array(a.iter().take(3).cloned().collect()), nivel + 1) }),
                            );
                        }
                    } else if let Value::Object(_) = x {
                        if !m.contains_key(k) {
                            m.insert(k.clone(), reduzir(x, nivel + 1));
                        }
                    }
                }
            }
            Value::Object(m)
        }
        Value::String(s) if s.chars().count() > 160 => {
            Value::String(s.chars().take(160).collect::<String>() + "…")
        }
        x => x.clone(),
    }
}

/// Resultado de uma ferramenta em texto curto para a conversa (só os campos que importam).
/// Resultado de uma ação do Prumo para a conversa.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(rename = "ExecucaoPrumo")]
pub struct Execucao {
    /// o resultado em poucas palavras, para a conversa continuar
    pub texto: String,
    /// tela que a conversa abre, quando a ação é abrir uma tela
    pub tela: Option<String>,
    /// o que o comando devolveu (qualquer comando do Eng)
    pub valor: Option<Value>,
}

impl Execucao {
    /// A ação abriu uma tela.
    pub fn tela(rota: String) -> Self {
        Execucao {
            texto: format!("tela {rota} aberta"),
            tela: Some(rota),
            valor: None,
        }
    }

    /// A ação rodou um comando: o resumo e o valor completo.
    pub fn valor(v: Value) -> Self {
        Execucao {
            texto: compactar(&v),
            tela: None,
            valor: Some(v),
        }
    }
}

/// O JSON em uma linha, sem campos vazios (para o contexto da IA)
pub fn compactar(v: &Value) -> String {
    if v.as_array().is_some_and(|a| a.is_empty()) {
        return "nenhum registro encontrado (lista vazia)".into();
    }
    let mut t = reduzir(v, 0).to_string();
    if t.chars().count() > 2400 {
        t = t.chars().take(2400).collect::<String>() + "…";
    }
    t
}

// ===================================================================== ação → comando

/// Um campo de ferramenta (para os perfis montarem as listas deles como constantes).
pub const fn campo(
    nome: &'static str,
    rotulo: &'static str,
    tipo: Tipo,
    obrigatorio: bool,
    dica: &'static str,
) -> Campo {
    Campo {
        nome,
        rotulo,
        tipo,
        obrigatorio,
        dica,
    }
}

/// O texto do argumento `k` (sem espaços nas pontas; vazio = nenhum).
pub fn texto(args: &Map<String, Value>, k: &str) -> Option<String> {
    args.get(k)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
}

/// O id do argumento `k` (número ou texto com número).
pub fn id(args: &Map<String, Value>, k: &str) -> Option<i64> {
    args.get(k)
        .and_then(|v| v.as_i64().or_else(|| v.as_str()?.trim().parse().ok()))
}

/// O id do argumento `k`, que é obrigatório.
pub fn exigir_id(args: &Map<String, Value>, k: &str) -> Resultado<i64> {
    id(args, k).ok_or_else(|| Erro::validacao(k, "Falta saber qual registro (id)"))
}

fn lista(args: &Map<String, Value>, k: &str) -> Vec<String> {
    texto(args, k)
        .map(|t| {
            t.split([',', ';', '/', ' '])
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Copia os campos informados (não nulos) para `dados`.
pub fn sobrepor(dados: &mut Map<String, Value>, args: &Map<String, Value>, campos: &[&str]) {
    for k in campos {
        if let Some(v) = args.get(*k) {
            if !v.is_null() && v != "" {
                dados.insert((*k).into(), v.clone());
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn acao(f: &str, args: Value) -> Acao {
        Acao {
            ferramenta: f.into(),
            args: args.as_object().cloned().unwrap_or_default(),
        }
    }

    #[test]
    fn toda_ferramenta_vira_comando() {
        // com os obrigatórios preenchidos, toda ferramenta tem tradução
        for f in FERRAMENTAS {
            let mut args = Map::new();
            for c in f.campos.iter().filter(|c| c.obrigatorio) {
                let v = match c.tipo {
                    Texto => json!("x"),
                    Id | Numero => json!(1),
                    Booleano => json!(true),
                    Data => json!("2026-10-20"),
                    Escolha(o) => json!(o[0]),
                };
                args.insert(c.nome.into(), v);
            }
            let r = comando(&Acao {
                ferramenta: f.nome.into(),
                args,
            });
            assert!(r.is_ok(), "{}: {:?}", f.nome, r);
        }
        assert!(
            comando(&acao("cadastrar_setor", json!({}))).is_err(),
            "falta o nome"
        );
        assert!(comando(&acao("rm_rf", json!({}))).is_err());
    }

    #[test]
    fn traducoes() {
        let c = comando(&acao(
            "cadastrar_empresa",
            json!({ "razao_social": "Construtora Alfa", "cidade": "Juiz de Fora", "uf": "MG", "cnpj": null }),
        ))
        .unwrap();
        let Comando::Chamar(cmd, v) = c else { panic!() };
        assert_eq!(cmd, "empresa_criar");
        assert_eq!(v["dados"]["razao_social"], "Construtora Alfa");
        assert_eq!(v["dados"]["cliente"], true);
        assert!(v["dados"].get("cnpj").is_none());

        let Comando::Chamar(cmd, v) = comando(&acao(
            "criar_campanha",
            json!({ "nome": "Construtoras MG", "oferta": "Linha de vida", "setor_id": 3, "ufs": "mg, rj", "canais": "zap e-mail" }),
        ))
        .unwrap() else { panic!() };
        assert_eq!(cmd, "campanha_criar");
        assert_eq!(v["dados"]["filtros"]["ufs"], json!(["MG", "RJ"]));
        assert_eq!(v["dados"]["filtros"]["setores"], json!([3]));
        assert_eq!(v["dados"]["canais"], json!(["whatsapp", "email"]));

        let Comando::SetorComCnaes { termos, .. } = comando(&acao(
            "cadastrar_setor",
            json!({ "nome": "Construtoras", "palavras": "construtora, incorporadora" }),
        ))
        .unwrap() else {
            panic!()
        };
        assert_eq!(termos, vec!["constr", "incorp"]);
        let achados = vec![
            json!({ "codigo": 810099, "descricao": "EXTRAÇÃO E BRITAMENTO DE PEDRAS E OUTROS MATERIAIS PARA CONSTRUÇÃO" }),
            json!({ "codigo": 4120400, "descricao": "CONSTRUÇÃO DE EDIFÍCIOS" }),
            json!({ "codigo": 4744099, "descricao": "COMÉRCIO VAREJISTA DE MATERIAIS DE CONSTRUÇÃO EM GERAL" }),
        ];
        assert_eq!(melhores_cnaes(&achados, "constr", 1), vec![json!(4120400)]);
        assert_eq!(
            comando(&acao("abrir_tela", json!({ "tela": "empresa", "id": 7 }))).unwrap(),
            Comando::Tela("/empresas/7".into())
        );
        assert!(comando(&acao("abrir_tela", json!({ "tela": "empresa" }))).is_err());

        // edição parcial: só o que foi dito muda
        let atual = json!({ "razao_social": "Alfa", "cidade": "JF", "uf": "MG", "cliente": true, "fornecedor": false, "id": 9 });
        let d = mesclar(
            &atual,
            json!({ "id": 9, "cidade": "Ubá", "telefone": null })
                .as_object()
                .unwrap(),
            &["cidade", "telefone"],
            "empresa_editar",
        );
        assert_eq!(d["cidade"], "Ubá");
        assert_eq!(d["razao_social"], "Alfa");
        assert!(d.get("id").is_none());
    }

    #[test]
    fn id_chutado() {
        let f = ferramenta("arquivar_empresa").unwrap();
        let h = vec![
            Mensagem {
                papel: "usuario".into(),
                texto: "apague a Horizonte".into(),
            },
            Mensagem {
                papel: "resultado".into(),
                texto: "Buscar no Eng: [{\"id\":12,\"nome\":\"Horizonte\"}]".into(),
            },
        ];
        let a = |n: i64| json!({ "id": n }).as_object().cloned().unwrap();
        assert!(ids_sem_origem(f, &a(12), &h).is_empty());
        assert_eq!(ids_sem_origem(f, &a(2), &h), vec!["2"]);
        assert_eq!(
            ids_sem_origem(f, &a(1), &h),
            vec!["1"],
            "1 dentro de 12 não conta"
        );
    }

    #[test]
    fn resumo_e_compactacao() {
        let r = resumo(&acao(
            "cadastrar_empresa",
            json!({ "razao_social": "Alfa", "fornecedor": true, "cnpj": null }),
        ));
        assert_eq!(
            r,
            vec![
                ("Razão social".into(), "Alfa".into()),
                ("É fornecedor".into(), "sim".into())
            ]
        );
        let lista: Vec<Value> = (1..=20)
            .map(|i| json!({ "id": i, "razao_social": format!("Empresa {i}"), "criado_em": "x", "lixo": [1, 2] }))
            .collect();
        let t = compactar(&Value::Array(lista));
        assert!(t.contains("Empresa 12") && !t.contains("Empresa 13") && t.contains("mais 8"));
        assert!(!t.contains("criado_em"));
    }

    #[test]
    fn manual_e_gramaticas() {
        let t = trechos_do_manual("como cadastro os feriados da agenda?", 1400);
        assert!(normalizar(&t).contains("feriado"), "{t}");
        assert!(trechos_do_manual("", 100).is_empty());
        let g = esquema_decisao(&[]).gramatica();
        assert!(!esquema_decisao(&["listar_setores"])
            .gramatica()
            .contains("listar_setores"));
        assert!(g.contains("\"\\\"cadastrar_empresa\\\"\""));
        for f in FERRAMENTAS {
            let g = esquema_ferramenta(f).gramatica();
            assert!(g.starts_with("root ::="), "{}", f.nome);
        }
    }
}
