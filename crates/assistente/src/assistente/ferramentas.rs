//! As ferramentas do Prumo: cada uma com os campos (tipo, se é obrigatório, dica para a IA) e as telas
//! que ele sabe abrir.

use super::*;

const fn c(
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

use Tipo::*;

/// Telas que o Prumo sabe abrir (e a rota de cada uma; `{id}` quando pede um registro).
pub const TELAS: &[(&str, &str)] = &[
    ("painel", "/"),
    ("agenda", "/agenda"),
    ("empresas", "/empresas"),
    ("empresa", "/empresas/{id}"),
    ("funil", "/funil"),
    ("oportunidade", "/oportunidades/{id}"),
    ("propostas", "/propostas"),
    ("campanhas", "/campanhas"),
    ("campanha", "/campanhas/{id}"),
    ("setores", "/cadastros?aba=setores"),
    ("servicos", "/config/servicos"),
    ("vendas", "/vendas"),
    ("configuracoes", "/config"),
];

pub(super) const NOMES_TELAS: &[&str] = &[
    "painel",
    "agenda",
    "empresas",
    "empresa",
    "funil",
    "oportunidade",
    "propostas",
    "campanhas",
    "campanha",
    "setores",
    "servicos",
    "vendas",
    "configuracoes",
];

pub(super) const ORIGENS: &[&str] = &[
    "procura",
    "indicacao",
    "parceiro",
    "campanha",
    "cliente_antigo",
    "renovacao",
    "recorrente",
    "outro",
];

pub(super) const CAMPOS_EMPRESA: &[Campo] = &[
    c(
        "razao_social",
        "Razão social",
        Texto,
        true,
        "nome da empresa (oficial, se souber)",
    ),
    c("nome_fantasia", "Nome fantasia", Texto, false, ""),
    c("cnpj", "CNPJ", Texto, false, "só se o usuário informar"),
    c("cidade", "Cidade", Texto, false, ""),
    c("uf", "UF", Texto, false, "sigla do estado, ex.: MG"),
    c("telefone", "Telefone", Texto, false, ""),
    c("email", "E-mail", Texto, false, ""),
    c(
        "setor_id",
        "Setor (ramo)",
        Id,
        false,
        "id de um setor visto em listar_setores",
    ),
    c(
        "fornecedor",
        "É fornecedor",
        Booleano,
        false,
        "true se for fornecedor",
    ),
    c("observacoes", "Observações", Texto, false, ""),
];

pub(super) const CAMPOS_EDITAR_EMPRESA: &[Campo] = &[
    c("id", "Empresa (id)", Id, true, "id visto numa consulta"),
    c("razao_social", "Razão social", Texto, false, ""),
    c("nome_fantasia", "Nome fantasia", Texto, false, ""),
    c("cnpj", "CNPJ", Texto, false, ""),
    c("cidade", "Cidade", Texto, false, ""),
    c("uf", "UF", Texto, false, ""),
    c("telefone", "Telefone", Texto, false, ""),
    c("email", "E-mail", Texto, false, ""),
    c("setor_id", "Setor (ramo)", Id, false, "id de um setor"),
    c("observacoes", "Observações", Texto, false, ""),
];

pub(super) const CAMPOS_SETOR: &[Campo] = &[
    c("nome", "Nome do setor", Texto, true, "ex.: Construtoras, Hospitais, Indústria de alimentos"),
    c("palavras", "Palavras no nome", Texto, false, "separadas por vírgula, ex.: construtora, incorporadora"),
    c("cnaes", "CNAEs", Texto, false, "códigos CNAE de 7 dígitos separados por vírgula (vistos em buscar_cnae); vazio = o Eng escolhe pelas palavras"),
    c("observacao", "Observação", Texto, false, ""),
];

/// As ferramentas do Prumo.
pub const FERRAMENTAS: &[Ferramenta] = &[
    // ------------------------------------------------------------ consultas
    Ferramenta {
        nome: "buscar",
        titulo: "Buscar no Eng",
        descricao: "procura qualquer coisa pelo nome ou código: empresas, contatos, oportunidades, propostas",
        perigo: Perigo::Consulta,
        campos: &[c("texto", "Texto", Texto, true, "o que procurar")],
    },
    Ferramenta {
        nome: "listar_empresas",
        titulo: "Listar empresas",
        descricao: "lista clientes e fornecedores (filtra por texto ou cidade)",
        perigo: Perigo::Consulta,
        campos: &[
            c("texto", "Texto", Texto, false, "parte do nome ou CNPJ"),
            c("cidade", "Cidade", Texto, false, ""),
            c("papel", "Papel", Escolha(&["cliente", "fornecedor"]), false, ""),
        ],
    },
    Ferramenta {
        nome: "ver_empresa",
        titulo: "Ver empresa",
        descricao: "ficha de uma empresa: contatos, oportunidades, propostas e histórico",
        perigo: Perigo::Consulta,
        campos: &[c("id", "Empresa (id)", Id, true, "")],
    },
    Ferramenta {
        nome: "listar_setores",
        titulo: "Listar setores",
        descricao: "lista os setores (ramos de atuação) cadastrados, usados para classificar clientes e montar campanhas",
        perigo: Perigo::Consulta,
        campos: &[],
    },
    Ferramenta {
        nome: "buscar_cnae",
        titulo: "Buscar CNAE",
        descricao: "procura códigos CNAE (atividade econômica oficial) por uma palavra da atividade, ex.: construção, hospital",
        perigo: Perigo::Consulta,
        campos: &[c("texto", "Atividade", Texto, true, "uma palavra da atividade")],
    },
    Ferramenta {
        nome: "listar_servicos",
        titulo: "Listar serviços",
        descricao: "lista o catálogo de serviços do escritório (com id e preço)",
        perigo: Perigo::Consulta,
        campos: &[],
    },
    Ferramenta {
        nome: "listar_campanhas",
        titulo: "Listar campanhas",
        descricao: "lista as campanhas de prospecção e a situação de cada uma",
        perigo: Perigo::Consulta,
        campos: &[],
    },
    Ferramenta {
        nome: "listar_oportunidades",
        titulo: "Listar oportunidades",
        descricao: "oportunidades abertas do funil de vendas",
        perigo: Perigo::Consulta,
        campos: &[c("texto", "Texto", Texto, false, "")],
    },
    Ferramenta {
        nome: "agenda_hoje",
        titulo: "Agenda de hoje",
        descricao: "o que fazer hoje: tarefas, follow-ups, retornos",
        perigo: Perigo::Consulta,
        campos: &[],
    },
    Ferramenta {
        nome: "abrir_tela",
        titulo: "Abrir tela",
        descricao: "abre uma tela do Eng para o usuário (com id quando é um registro: empresa, campanha, oportunidade)",
        perigo: Perigo::Consulta,
        campos: &[
            c("tela", "Tela", Escolha(NOMES_TELAS), true, ""),
            c("id", "Registro (id)", Id, false, "só para empresa, oportunidade, campanha"),
        ],
    },
    // ------------------------------------------------------------ cadastros
    Ferramenta {
        nome: "cadastrar_empresa",
        titulo: "Cadastrar empresa",
        descricao: "cadastra um cliente ou fornecedor novo",
        perigo: Perigo::Grava,
        campos: CAMPOS_EMPRESA,
    },
    Ferramenta {
        nome: "editar_empresa",
        titulo: "Editar empresa",
        descricao: "altera dados de uma empresa já cadastrada (só os campos informados mudam)",
        perigo: Perigo::Grava,
        campos: CAMPOS_EDITAR_EMPRESA,
    },
    Ferramenta {
        nome: "arquivar_empresa",
        titulo: "Arquivar empresa",
        descricao: "apaga (arquiva) uma empresa; dá para desarquivar depois",
        perigo: Perigo::Arquiva,
        campos: &[c("id", "Empresa (id)", Id, true, "")],
    },
    Ferramenta {
        nome: "cadastrar_contato",
        titulo: "Cadastrar contato",
        descricao: "cadastra uma pessoa de contato numa empresa",
        perigo: Perigo::Grava,
        campos: &[
            c("empresa_id", "Empresa (id)", Id, true, ""),
            c("nome", "Nome", Texto, true, ""),
            c("cargo", "Cargo", Texto, false, ""),
            c("telefone", "Telefone", Texto, false, ""),
            c("whatsapp", "WhatsApp", Texto, false, ""),
            c("email", "E-mail", Texto, false, ""),
        ],
    },
    Ferramenta {
        nome: "cadastrar_setor",
        titulo: "Cadastrar setor",
        descricao: "cadastra um setor (ramo de atuação) de clientes",
        perigo: Perigo::Grava,
        campos: CAMPOS_SETOR,
    },
    Ferramenta {
        nome: "editar_setor",
        titulo: "Editar setor",
        descricao: "altera um setor (ramo de atuação) já cadastrado",
        perigo: Perigo::Grava,
        campos: &[
            c("id", "Setor (id)", Id, true, ""),
            c("nome", "Nome do setor", Texto, false, ""),
            c("palavras", "Palavras no nome", Texto, false, ""),
            c("cnaes", "CNAEs", Texto, false, ""),
            c("observacao", "Observação", Texto, false, ""),
        ],
    },
    Ferramenta {
        nome: "arquivar_setor",
        titulo: "Arquivar setor",
        descricao: "apaga (arquiva) um setor",
        perigo: Perigo::Arquiva,
        campos: &[c("id", "Setor (id)", Id, true, "")],
    },
    // ------------------------------------------------------------ vendas
    Ferramenta {
        nome: "criar_campanha",
        titulo: "Criar campanha",
        descricao: "cria uma campanha de prospecção na base da Receita, por setor e estado",
        perigo: Perigo::Grava,
        campos: &[
            c("nome", "Nome da campanha", Texto, true, ""),
            c("oferta", "O que oferecer", Texto, true, "ex.: projeto de linha de vida com ART"),
            c("servico_id", "Serviço do catálogo (id)", Id, false, "id visto em listar_servicos"),
            c("setor_id", "Setor (id)", Id, false, "id visto em listar_setores"),
            c("ufs", "Estados", Texto, false, "siglas separadas por vírgula, ex.: MG,RJ"),
            c("canais", "Canais", Texto, false, "whatsapp, email, ligacao ou visita, separados por vírgula"),
        ],
    },
    Ferramenta {
        nome: "mudar_campanha",
        titulo: "Pausar ou retomar campanha",
        descricao: "pausa, retoma (ativa) ou conclui uma campanha",
        perigo: Perigo::Grava,
        campos: &[
            c("id", "Campanha (id)", Id, true, ""),
            c("status", "Situação", Escolha(&["ativa", "pausada", "concluida"]), true, ""),
        ],
    },
    Ferramenta {
        nome: "arquivar_campanha",
        titulo: "Arquivar campanha",
        descricao: "apaga (arquiva) uma campanha",
        perigo: Perigo::Arquiva,
        campos: &[c("id", "Campanha (id)", Id, true, "")],
    },
    Ferramenta {
        nome: "criar_oportunidade",
        titulo: "Criar oportunidade",
        descricao: "abre uma oportunidade de venda no funil para uma empresa",
        perigo: Perigo::Grava,
        campos: &[
            c("empresa_id", "Empresa (id)", Id, true, ""),
            c("titulo", "Título", Texto, true, "ex.: Laudo NR-13 de 2 vasos"),
            c("origem", "Origem", Escolha(ORIGENS), true, "procura = o cliente procurou"),
            c("servico_id", "Serviço (id)", Id, false, ""),
            c("valor_estimado", "Valor estimado (R$)", Numero, false, ""),
        ],
    },
    Ferramenta {
        nome: "criar_tarefa",
        titulo: "Criar tarefa",
        descricao: "põe uma tarefa ou lembrete na agenda",
        perigo: Perigo::Grava,
        campos: &[
            c("titulo", "Título", Texto, true, ""),
            c("data", "Data", Data, false, "AAAA-MM-DD; vazio = hoje"),
            c("descricao", "Descrição", Texto, false, ""),
            c("empresa_id", "Empresa (id)", Id, false, ""),
            c("prioridade", "Prioridade", Escolha(&["urgente", "normal", "baixa"]), false, ""),
        ],
    },
];
