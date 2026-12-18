//! Registro dos módulos do Eng: de quem é cada tabela e cada comando (ADR 0012) e em que
//! programa ficam as telas. Desde a 2.22 (ADR 0025) só o Comercial tem código; os módulos que saíram
//! ficam em [`DESCONTINUADOS`]: as tabelas e os dados continuam no banco, sem uso.
//!
//! Cada módulo tem a sua área (*schema*) no PostgreSQL e é o único dono das tabelas dela:
//! só ele grava; os outros leem. Os comandos de `App::chamar` são agrupados pelo prefixo
//! (`empresa_criar` → `empresa` → Base). As telas de cada programa ficam em `app/src/lib/programas.ts`.
//! Testes garantem que nenhuma tabela fica fora da área do dono e nenhum comando fica sem dono.

/// Um módulo do Eng: dono de tabelas e comandos (ADR 0022)
pub struct Modulo {
    /// Identificador no banco.
    pub id: &'static str,
    /// Nome para a tela.
    pub nome: &'static str,
    /// Programa da suíte onde ficam as telas deste módulo (ADR 0013); vazio = todos.
    pub programa: &'static str,
    /// Schema do PostgreSQL.
    pub schema: &'static str,
    /// Tabelas do módulo (só o dono grava nelas)
    pub tabelas: &'static [&'static str],
    /// Prefixos dos comandos (`prefixo_verbo`).
    pub comandos: &'static [&'static str],
}

/// Os módulos do Eng.
pub const MODULOS: &[Modulo] = &[
    Modulo {
        id: "base",
        nome: "Cadastros e agenda",
        programa: "comercial",
        schema: "base",
        tabelas: &[
            "empresa",
            "contato",
            "setor",
            "setor_cnae",
            "cnae",
            "municipio",
            "feriado",
            "escritorio",
            "tarefa",
            "modelo_tarefa",
        ],
        comandos: &[
            "empresa",
            "contato",
            "setor",
            "lista",
            "feriado",
            "agenda",
            "tarefa",
            "escritorio",
            "municipio",
            "cnae",
            "cnpj",
            "importar",
            "busca",
            "mensagem",
        ],
    },
    Modulo {
        id: "crm",
        nome: "CRM e prospecção",
        programa: "comercial",
        schema: "crm",
        tabelas: &[
            "oportunidade",
            "atividade",
            "proposta",
            "proposta_item",
            "modelo_proposta",
            "radar_fonte",
            "radar_noticia",
            "radar_sugestao",
            "servico_catalogo",
            "carteira_item",
            "entrada",
            "custo_canal",
            "qualificacao",
            "parceiro",
            "persona",
            "mensagem_correcao",
            "erp_aviso",
            // 2.44 (fase 5): os contratos ativos que o Eng ERP manda
            "contrato_erp",
            "edital",
            // 2.47 (fase 9): as obras do Cadastro Nacional de Obras das cidades escolhidas
            "obra_cno",
            "servico_pacote",
            "servico_relacionado",
            "servico_motivo",
            "exigencia_cnae",
            "motivo_compra",
            "segmento",
            "hipotese",
            "hipotese_motivo",
            "evidencia",
            "meta_comercial",
            // prospecção (ADR 0012: fica dentro do CRM)
            "campanha",
            "campanha_lead",
            "lead_contato",
            "lead_evento",
            "lead_fonte",
            "lead_mensagem",
            "nao_contatar",
            "raio_x",
            "cnes_estabelecimento",
            "base_publica",
            // F27-R05: a última importação que falhou, por base
            "base_publica_falha",
            "pgfn_divida",
            "sif_estabelecimento",
            "semad_licenca",
            "receita_cnae",
            "receita_empresa",
            "receita_estabelecimento",
            "receita_importacao",
            "receita_municipio",
            "receita_socio",
            "email_envio",
            "email_recebido",
            // o mapa dos clientes (2.41): o guardado das posições dos endereços
            "local_endereco",
            // 2.48 (fase 10): as bases públicas novas (CEIS/CNEP, RNTRC, Cadastur, equipamentos do CNES)
            "sancao",
            "rntrc_transportador",
            "cadastur_hospedagem",
            "cnes_equipamento",
            // 2.52 (fase 24): CTF do IBAMA, escolas do Censo Escolar, empregos (RAIS e Caged) e acidentes (CAT)
            "ibama_ctf",
            "inep_escola",
            "setor_emprego",
            "cat_acidente",
        ],
        comandos: &[
            "oportunidade",
            "atividade",
            "funil",
            "radar",
            "proposta",
            "carteira",
            "entrada",
            "qualificacao",
            "parceiro",
            "persona",
            "manual",
            "correcao",
            "edital",
            // 2.47 (fase 9): obra_cno_* (o dono é achado pela primeira palavra do comando)
            "obra",
            "servico",
            "motivo",
            "segmento",
            "hipotese",
            "evidencia",
            "meta",
            "piloto",
            "vendas",
            "revisao",
            "previsao",
            "campanha",
            "lead",
            "receita",
            "exigencia",
            // 2.44 (fase 5): a conferência do catálogo e o que vem do Eng ERP
            "catalogo",
            "erp",
            "bases",
            "redes",
            "raio",
            "mercado",
            "validacao",
            "fila",
            "email",
            "mapa",
        ],
    },
    Modulo {
        id: "painel",
        nome: "Painel",
        programa: "comercial",
        schema: "",
        tabelas: &[],
        comandos: &["painel"],
    },
    Modulo {
        id: "plataforma",
        nome: "Plataforma",
        programa: "",
        schema: "plataforma",
        // `arquivo`: o cofre (veio dos Documentos na 2.22 — migração 0013)
        tabelas: &[
            "auditoria",
            "sequencia",
            "parametro",
            "pesquisa_uso",
            "arquivo",
        ],
        comandos: &[
            "sistema",
            "atualizacao",
            "uso",
            "assistente",
            "ia",
            "integracao",
            // a primeira abertura (fase 7, F7-R05 e F7-R06): primeira_abertura_ver e _marcar (o prefixo
            // é a primeira palavra do nome do comando)
            "primeira",
        ],
    },
];

/// Módulos que saíram na 2.22 (ADR 0025): sem telas nem comandos, mas as tabelas (e os dados)
/// continuam no banco, cada uma na área de quem era dona.
pub const DESCONTINUADOS: &[Modulo] = &[
    Modulo {
        id: "projetos",
        nome: "Projetos e OS",
        programa: "",
        schema: "projetos",
        tabelas: &[
            "projeto",
            "os",
            "projeto_servico",
            "projeto_fase",
            "parcela_combinada",
            "aditivo",
            "apontamento",
        ],
        comandos: &[],
    },
    Modulo {
        id: "financeiro",
        nome: "Financeiro e contratos",
        programa: "",
        schema: "financeiro",
        tabelas: &[
            "titulo",
            "categoria_conta",
            "contrato",
            "contrato_ativo",
            "contrato_evento",
        ],
        comandos: &[],
    },
    Modulo {
        id: "prazos",
        nome: "Prazos do escritório",
        programa: "",
        schema: "prazos",
        tabelas: &["obrigacao", "obrigacao_ocorrencia"],
        comandos: &[],
    },
    Modulo {
        id: "documentos",
        nome: "Documentos (CDE)",
        programa: "",
        schema: "documentos",
        tabelas: &[
            "categoria_documento",
            "documento",
            "documento_revisao",
            "revisao_arquivo",
            "documento_vinculo",
            "modelo_documento",
            "grd",
            "grd_item",
        ],
        comandos: &[],
    },
    Modulo {
        id: "equipamentos",
        nome: "Equipamentos e inspeções",
        programa: "",
        schema: "equipamentos",
        tabelas: &["ativo", "tipo_equipamento", "inspecao_anterior"],
        comandos: &[],
    },
    Modulo {
        id: "campo",
        nome: "Eng Campo (celular)",
        programa: "",
        schema: "campo",
        tabelas: &["aparelho", "convite", "foto", "assinatura", "anotacao"],
        comandos: &[],
    },
    Modulo {
        id: "fluxos",
        nome: "Eng Fluxos (automações)",
        programa: "",
        schema: "automacao",
        tabelas: &["fluxo", "fluxo_execucao"],
        comandos: &[],
    },
];

/// Schemas dos módulos, na ordem do `search_path` (as consultas usam nomes sem schema).
pub fn schemas() -> Vec<&'static str> {
    // os descontinuados continuam no caminho: o histórico (atividade ligada a um projeto) ainda os lê
    MODULOS
        .iter()
        .chain(DESCONTINUADOS)
        .map(|m| m.schema)
        .filter(|s| !s.is_empty())
        .collect()
}

/// `SET search_path` usado em toda conexão: as áreas dos módulos e, por último, `public`
/// (funções comuns como `eng_norm` e a tabela de migrações).
pub fn sql_search_path() -> String {
    format!("SET search_path = {}, public", schemas().join(", "))
}

/// Módulo dono de uma tabela.
pub fn dono_da_tabela(tabela: &str) -> Option<&'static Modulo> {
    MODULOS
        .iter()
        .chain(DESCONTINUADOS)
        .find(|m| m.tabelas.contains(&tabela))
}

/// Módulo dono de um comando (`empresa_criar` → Base). Prefixos de várias palavras
/// (`raio_x_gerar`) são achados pela primeira palavra.
pub fn dono_do_comando(cmd: &str) -> Option<&'static Modulo> {
    let prefixo = cmd.split('_').next().unwrap_or(cmd);
    MODULOS.iter().find(|m| m.comandos.contains(&prefixo))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cada_tabela_tem_um_dono_so() {
        let mut vistas = std::collections::HashSet::new();
        for m in MODULOS.iter().chain(DESCONTINUADOS) {
            for t in m.tabelas {
                assert!(vistas.insert(*t), "tabela {t} em dois módulos");
            }
        }
        assert_eq!(
            vistas.len(),
            108,
            "o esquema tem 108 tabelas (2.41: + local_endereco; 2.44: + contrato_erp; 2.47: + obra_cno; 2.48: + 4 bases; \
             2.52: + 4 bases; 2.55: + base_publica_falha)"
        );
    }

    #[test]
    fn todo_modulo_tem_um_programa_da_suite() {
        for m in MODULOS {
            assert!(
                m.programa.is_empty() || eng_protocolo::programa(m.programa).is_some(),
                "módulo {} aponta para o programa {}",
                m.id,
                m.programa
            );
        }
    }

    #[test]
    fn search_path_tem_as_areas_e_public_no_fim() {
        assert_eq!(
            sql_search_path(),
            "SET search_path = base, crm, plataforma, projetos, financeiro, prazos, documentos, equipamentos, campo, automacao, public"
        );
        assert_eq!(dono_do_comando("empresa_criar").unwrap().id, "base");
        assert_eq!(dono_do_comando("raio_x_gerar").unwrap().id, "crm");
        assert_eq!(dono_da_tabela("os").unwrap().id, "projetos");
        assert_eq!(dono_da_tabela("arquivo").unwrap().id, "plataforma");
        // o que saiu não tem mais comando (ADR 0025)
        assert!(dono_do_comando("ativo_salvar").is_none());
        assert!(dono_do_comando("titulo_criar").is_none());
    }
}
