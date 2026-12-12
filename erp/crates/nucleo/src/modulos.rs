//! Quem é dono de quê no Eng ERP: cada módulo tem a sua área (schema) no banco, as suas tabelas
//! (só ele grava nelas) e os prefixos dos seus comandos. Os testes conferem que nenhuma tabela das
//! migrações fica sem dono e que todo comando registrado tem o prefixo do seu módulo.
//!
//! Módulo novo: uma linha aqui, a área na migração e o registro em [`crate::comandos::registro`].

/// Um módulo do Eng ERP.
pub struct Modulo {
    /// Identificador (o mesmo `NOME` do módulo no registro de comandos).
    pub id: &'static str,
    /// Nome para a tela.
    pub nome: &'static str,
    /// Área (schema) no PostgreSQL.
    pub schema: &'static str,
    /// Tabelas do módulo (só ele grava nelas).
    pub tabelas: &'static [&'static str],
    /// Prefixos dos comandos (`prefixo_verbo`).
    pub comandos: &'static [&'static str],
}

/// Os módulos do Eng ERP (1.2: Plataforma, Cadastro, Catálogo, Orçamento, Contrato, Ordens de serviço,
/// Integração com o Eng CRM, Documentos, Projetos; a fase 8 do acabamento traz os Equipamentos em obra).
pub const MODULOS: &[Modulo] = &[
    Modulo {
        id: "plataforma",
        nome: "Plataforma",
        schema: "plataforma",
        tabelas: &["auditoria", "parametro", "sequencia"],
        comandos: &[
            "sistema",
            "ia",
            "backup",
            "complemento",
            "financeiro",
            "crm",
            "assistente",
            "sugestao",
            "resultado",
            "auditoria",
            // a primeira abertura (fase 7, F7-R05): primeira_abertura_ver e _marcar, de `eng-sistema`
            "primeira",
        ],
    },
    Modulo {
        id: "cadastro",
        nome: "Cadastro",
        schema: "cadastro",
        tabelas: &["empresa", "parceiro", "contato", "custo_hora", "local"],
        comandos: &["empresa", "parceiro", "custo_hora", "mapa"],
    },
    Modulo {
        id: "catalogo",
        nome: "Catálogo",
        schema: "catalogo",
        // fase 10 (F10-R07): os preços de referência do SINAPI
        tabelas: &["servico", "sinapi_item", "sinapi_importacao"],
        comandos: &["servico", "sinapi"],
    },
    Modulo {
        id: "orcamento",
        nome: "Orçamento",
        schema: "orcamento",
        tabelas: &["orcamento"],
        comandos: &["orcamento"],
    },
    Modulo {
        id: "contrato",
        nome: "Contrato",
        schema: "contrato",
        tabelas: &["contrato", "alteracao", "parcela"],
        comandos: &["contrato"],
    },
    Modulo {
        id: "os",
        nome: "Ordens de serviço",
        schema: "os",
        tabelas: &["ordem"],
        comandos: &["os"],
    },
    Modulo {
        id: "integracao",
        nome: "Integração com o Eng CRM",
        schema: "integracao",
        tabelas: &["conexao", "vinculo", "entrada", "saida"],
        comandos: &["integracao"],
    },
    Modulo {
        id: "documento",
        nome: "Documentos",
        schema: "documento",
        tabelas: &["documento", "revisao"],
        comandos: &["documento"],
    },
    Modulo {
        id: "projeto",
        nome: "Projetos",
        schema: "projeto",
        tabelas: &["projeto", "ligacao"],
        comandos: &["projeto"],
    },
    // fase 8 do acabamento: equipamentos em obra e inspeções (F8-R01 a F8-R09) e o que veio do celular (F8-R13)
    Modulo {
        id: "equipamento",
        nome: "Equipamentos em obra",
        schema: "equipamento",
        tabelas: &[
            "tipo", "equipamento", "obra", "estadia", "ajuste", "inspecao", "pendencia", "mudanca_campo",
            // fase 11: os modelos de checklist, a biblioteca de imagens e o logo do cliente (F11-R02 a F11-R04)
            "modelo_checklist", "imagem_relatorio", "logo_cliente", "tema_relatorio",
            // fase 12: o laudo técnico (F12-R01)
            "laudo",
            // fase 22: o lugar da obra (F22-R02 a F22-R05) e o Raio-X da obra (F22-R06)
            "lugar_obra", "raio_x_obra",
        ],
        comandos: &["equipamento", "obra", "inspecao", "campo"],
    },
];

/// As áreas dos módulos, na ordem do `search_path` (o `public` entra sozinho no fim).
pub fn areas() -> Vec<&'static str> {
    MODULOS.iter().map(|m| m.schema).collect()
}

/// O módulo dono de um comando (`empresa_salvar` → Cadastro), pelo prefixo mais longo.
pub fn dono_do_comando(cmd: &str) -> Option<&'static Modulo> {
    MODULOS
        .iter()
        .flat_map(|m| m.comandos.iter().map(move |p| (m, *p)))
        .filter(|(_, p)| cmd.starts_with(&format!("{p}_")))
        .max_by_key(|(_, p)| p.len())
        .map(|(m, _)| m)
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Todas as tabelas criadas nas migrações do ERP têm um dono aqui, na área certa.
    #[test]
    fn toda_tabela_das_migracoes_tem_dono() {
        let pasta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../migrations");
        let mut achadas = 0;
        for arq in std::fs::read_dir(pasta).unwrap().flatten() {
            let sql = std::fs::read_to_string(arq.path()).unwrap();
            for linha in sql.lines() {
                let Some(resto) = linha.trim().strip_prefix("CREATE TABLE ") else {
                    continue;
                };
                let nome = resto.split_whitespace().next().unwrap();
                let (schema, tabela) = nome.split_once('.').unwrap_or_else(|| {
                    panic!("{nome}: tabela nova sempre com a área do dono (schema.tabela)")
                });
                let dono = MODULOS
                    .iter()
                    .find(|m| m.tabelas.contains(&tabela))
                    .unwrap_or_else(|| panic!("{nome}: tabela sem dono em modulos.rs"));
                assert_eq!(dono.schema, schema, "{nome}: fora da área do dono");
                achadas += 1;
            }
        }
        let registradas: usize = MODULOS.iter().map(|m| m.tabelas.len()).sum();
        assert_eq!(
            achadas, registradas,
            "tabela registrada que não existe nas migrações"
        );
    }

    #[test]
    fn dono_pelo_prefixo() {
        assert_eq!(dono_do_comando("empresa_salvar").unwrap().id, "cadastro");
        assert_eq!(dono_do_comando("ia_status").unwrap().id, "plataforma");
        assert_eq!(dono_do_comando("contrato_ativar").unwrap().id, "contrato");
        assert_eq!(dono_do_comando("os_concluir").unwrap().id, "os");
        assert!(
            dono_do_comando("fatura_criar").is_none(),
            "o Financeiro chega na 0.6"
        );
    }
}
