//! As ferramentas do Prumo no Eng ERP (0.8, ADR 0044): o que a IA pode pedir, com os campos de cada
//! uma. Cada ferramenta vira um comando do ERP em [`super::traducao`], com as mesmas regras,
//! validações e auditoria das telas. Consultas rodam direto; o que grava ou arquiva pede confirmação.

use eng_assistente::assistente::{campo as c, Ferramenta, Perigo, Tipo::*};

/// Telas do ERP que o Prumo sabe abrir (e a rota; `{id}` quando é um registro).
pub const TELAS: &[(&str, &str)] = &[
    ("inicio", "/"),
    ("clientes", "/clientes"),
    ("cliente", "/clientes/{id}"),
    ("orcamentos", "/orcamentos"),
    ("orcamento", "/orcamentos/{id}"),
    ("contratos", "/contratos"),
    ("contrato", "/contratos/{id}"),
    ("ordens_de_servico", "/os"),
    ("ordem_de_servico", "/os/{id}"),
    ("catalogo", "/catalogo"),
    ("servico", "/catalogo/{id}"),
    ("financeiro", "/financeiro"),
    ("eng_crm", "/crm"),
    ("empresa", "/empresa"),
    ("configuracoes", "/config"),
    ("documentos", "/documentos"),
    ("documento", "/documentos/{id}"),
    ("projetos", "/projetos"),
    ("projeto", "/projetos/{id}"),
];

const NOMES_TELAS: &[&str] = &[
    "inicio",
    "clientes",
    "cliente",
    "orcamentos",
    "orcamento",
    "contratos",
    "contrato",
    "ordens_de_servico",
    "ordem_de_servico",
    "catalogo",
    "servico",
    "financeiro",
    "eng_crm",
    "empresa",
    "configuracoes",
    "documentos",
    "documento",
    "projetos",
    "projeto",
];

const ST_ORCAMENTO: &[&str] = &["rascunho", "enviado", "aceito", "recusado"];
const ST_CONTRATO: &[&str] = &["rascunho", "ativo", "encerrado", "cancelado"];
const ST_OS: &[&str] = &["aberta", "em_execucao", "concluida", "cancelada"];
/// Os tipos de documento (os mesmos de `eng_erp_documentos::modelo::TipoDeDocumento`).
const TIPOS_DOC: &[&str] = &[
    "art",
    "laudo",
    "projeto",
    "memorial",
    "relatorio",
    "plano",
    "contrato_assinado",
    "certificado",
    "licenca",
    "nota",
    "foto",
    "outro",
];
const ST_DOC: &[&str] = &["vencido", "vencendo", "valido", "sem_validade"];
/// As situações do projeto (as mesmas de `eng_erp_projetos::modelo::StatusProjeto`).
const ST_PROJETO: &[&str] = &[
    "planejado",
    "em_andamento",
    "pausado",
    "concluido",
    "cancelado",
];
const BUSCA: &str = "parte do nome, do código ou do CNPJ; vazio = todos";

/// As ferramentas do ERP.
pub const FERRAMENTAS: &[Ferramenta] = &[
    Ferramenta {
        nome: "buscar_clientes",
        titulo: "Clientes e fornecedores",
        descricao: "procura clientes e fornecedores pelo nome, CNPJ ou cidade (devolve o id de cada um)",
        perigo: Perigo::Consulta,
        campos: &[
            c("busca", "Busca", Texto, false, BUSCA),
            c("papel", "Papel", Escolha(&["cliente", "fornecedor"]), false, "só clientes ou só fornecedores"),
        ],
    },
    Ferramenta {
        nome: "ver_cliente",
        titulo: "Ficha do cliente",
        descricao: "a ficha completa de um cliente ou fornecedor (contatos, endereço, documento)",
        perigo: Perigo::Consulta,
        campos: &[c("id", "Cliente", Id, true, "id visto em buscar_clientes")],
    },
    Ferramenta {
        nome: "listar_orcamentos",
        titulo: "Orçamentos",
        descricao: "lista os orçamentos (código, cliente, valor, situação, validade)",
        perigo: Perigo::Consulta,
        campos: &[
            c("busca", "Busca", Texto, false, BUSCA),
            c("status", "Situação", Escolha(ST_ORCAMENTO), false, ""),
        ],
    },
    Ferramenta {
        nome: "ver_orcamento",
        titulo: "Orçamento",
        descricao: "um orçamento com as opções, os itens e os totais",
        perigo: Perigo::Consulta,
        campos: &[c("id", "Orçamento", Id, true, "id visto em listar_orcamentos")],
    },
    Ferramenta {
        nome: "listar_contratos",
        titulo: "Contratos",
        descricao: "lista os contratos (código, cliente, valor, início, fim, situação)",
        perigo: Perigo::Consulta,
        campos: &[
            c("busca", "Busca", Texto, false, BUSCA),
            c("status", "Situação", Escolha(ST_CONTRATO), false, ""),
        ],
    },
    Ferramenta {
        nome: "ver_contrato",
        titulo: "Contrato",
        descricao: "um contrato com os serviços, as parcelas, os aditivos e os reajustes",
        perigo: Perigo::Consulta,
        campos: &[c("id", "Contrato", Id, true, "id visto em listar_contratos")],
    },
    Ferramenta {
        nome: "resumo_contratos",
        titulo: "Resumo dos contratos",
        descricao: "quantos contratos ativos, a renovar e a reajustar; parcelas vencidas e dos próximos 30 dias",
        perigo: Perigo::Consulta,
        campos: &[],
    },
    Ferramenta {
        nome: "listar_os",
        titulo: "Ordens de serviço",
        descricao: "lista as ordens de serviço (código, cliente, data prevista, situação, se está atrasada)",
        perigo: Perigo::Consulta,
        campos: &[
            c("busca", "Busca", Texto, false, BUSCA),
            c("status", "Situação", Escolha(ST_OS), false, ""),
        ],
    },
    Ferramenta {
        nome: "ver_os",
        titulo: "Ordem de serviço",
        descricao: "uma OS com o checklist, as horas, os materiais e o que foi feito",
        perigo: Perigo::Consulta,
        campos: &[c("id", "OS", Id, true, "id visto em listar_os")],
    },
    Ferramenta {
        nome: "resumo_os",
        titulo: "Resumo das OS",
        descricao: "OS de hoje, dos próximos 7 dias, atrasadas e concluídas a faturar",
        perigo: Perigo::Consulta,
        campos: &[],
    },
    Ferramenta {
        nome: "listar_projetos",
        titulo: "Projetos",
        descricao: "lista os projetos (o trabalho para cada cliente): código, cliente, situação, % feito, fim pelo cronograma, entrega combinada e se está atrasado",
        perigo: Perigo::Consulta,
        campos: &[
            c("busca", "Busca", Texto, false, "parte do título, do código, do cliente ou do local; vazio = todos"),
            c("status", "Situação", Escolha(ST_PROJETO), false, ""),
        ],
    },
    Ferramenta {
        nome: "ver_projeto",
        titulo: "Projeto",
        descricao: "um projeto com o cronograma (etapas, datas, atrasadas, caminho crítico) e os orçamentos, contratos e OS dele",
        perigo: Perigo::Consulta,
        campos: &[c("id", "Projeto", Id, true, "id visto em listar_projetos")],
    },
    Ferramenta {
        nome: "projetos_atrasados",
        titulo: "Projetos e etapas atrasados",
        descricao: "os projetos atrasados e as etapas atrasadas ou que terminam nos próximos 7 dias",
        perigo: Perigo::Consulta,
        campos: &[],
    },
    Ferramenta {
        nome: "listar_documentos",
        titulo: "Documentos",
        descricao: "lista os documentos (ART, laudos, projetos, certidões…): tipo, título, número, de quem é, validade e situação (vencido, vencendo em 30 dias, válido)",
        perigo: Perigo::Consulta,
        campos: &[
            c("busca", "Busca", Texto, false, "parte do título, do número, do cliente ou do arquivo; vazio = todos"),
            c("tipo", "Tipo", Escolha(TIPOS_DOC), false, ""),
            c("situacao", "Validade", Escolha(ST_DOC), false, "vencendo = vence nos próximos 30 dias"),
        ],
    },
    Ferramenta {
        nome: "documentos_vencendo",
        titulo: "Documentos a vencer",
        descricao: "os documentos vencidos e os que vencem nos próximos 30 dias",
        perigo: Perigo::Consulta,
        campos: &[],
    },
    Ferramenta {
        nome: "listar_servicos",
        titulo: "Catálogo de serviços",
        descricao: "os serviços do catálogo (nome, preço base, se é recorrente)",
        perigo: Perigo::Consulta,
        campos: &[c("busca", "Busca", Texto, false, "parte do nome; vazio = todos")],
    },
    Ferramenta {
        nome: "pedidos_do_crm",
        titulo: "Do Eng CRM",
        descricao: "as vendas e os pedidos de orçamento que vieram do Eng CRM e ainda esperam",
        perigo: Perigo::Consulta,
        campos: &[],
    },
    Ferramenta {
        nome: "abrir_tela",
        titulo: "Abrir tela",
        descricao: "abre uma tela do Eng ERP (com id quando é um registro: cliente, orcamento, contrato, ordem_de_servico, servico, documento, projeto)",
        perigo: Perigo::Consulta,
        campos: &[
            c("tela", "Tela", Escolha(NOMES_TELAS), true, ""),
            c("id", "Registro", Id, false, "só para cliente, orcamento, contrato, ordem_de_servico, servico, documento e projeto"),
        ],
    },
    Ferramenta {
        nome: "cadastrar_cliente",
        titulo: "Cadastrar cliente",
        descricao: "cadastra um cliente (ou fornecedor) novo",
        perigo: Perigo::Grava,
        campos: &[
            c("nome", "Nome ou razão social", Texto, true, ""),
            c("documento", "CNPJ ou CPF", Texto, false, "só se o usuário disse"),
            c("fornecedor", "É fornecedor", Booleano, false, "true só se o usuário disse que é fornecedor"),
            c("so_fornecedor", "Só fornecedor (não é cliente)", Booleano, false, ""),
            c("telefone", "Telefone", Texto, false, ""),
            c("email", "E-mail", Texto, false, ""),
            c("cidade", "Cidade", Texto, false, ""),
            c("uf", "UF", Texto, false, "sigla do estado, ex.: MG"),
        ],
    },
    Ferramenta {
        nome: "editar_cliente",
        titulo: "Editar cliente",
        descricao: "muda só os campos informados de um cliente ou fornecedor",
        perigo: Perigo::Grava,
        campos: &[
            c("id", "Cliente", Id, true, "id visto em buscar_clientes"),
            c("nome", "Nome ou razão social", Texto, false, ""),
            c("telefone", "Telefone", Texto, false, ""),
            c("email", "E-mail", Texto, false, ""),
            c("endereco", "Endereço", Texto, false, ""),
            c("cidade", "Cidade", Texto, false, ""),
            c("uf", "UF", Texto, false, ""),
            c("observacoes", "Observações", Texto, false, ""),
        ],
    },
    Ferramenta {
        nome: "arquivar_cliente",
        titulo: "Arquivar cliente",
        descricao: "arquiva um cliente ou fornecedor (\"apagar\"; dá para desfazer)",
        perigo: Perigo::Arquiva,
        campos: &[c("id", "Cliente", Id, true, "id visto em buscar_clientes")],
    },
    Ferramenta {
        nome: "gerar_os_do_periodo",
        titulo: "Gerar as OS do período",
        descricao: "gera as ordens de serviço dos contratos recorrentes para os próximos 30 dias (o que já existe não repete)",
        perigo: Perigo::Grava,
        campos: &[],
    },
    Ferramenta {
        nome: "iniciar_os",
        titulo: "Iniciar OS",
        descricao: "marca uma OS aberta como em execução",
        perigo: Perigo::Grava,
        campos: &[c("id", "OS", Id, true, "id visto em listar_os")],
    },
];
