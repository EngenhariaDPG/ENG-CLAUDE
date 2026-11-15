//! Os comandos `fin_*` (os mesmos comandos tipados do Eng) e o atendimento dos pedidos do ERP
//! ([`atender`]). Aqui ficam os títulos, as baixas, os cadastros e a sincronia com o ERP; os do
//! Financeiro 1.1 ficam em [`fiscal`] (impostos e retenções), [`conciliacao`] (extrato OFX) e
//! [`relatorios`] (DRE, cobrança, notas anexadas e pacote do contador). Os tipos das telas do
//! complemento saem daqui (`app/src/complementos/financeiro/gerado/api.ts`, teste
//! `tipos_das_telas_em_dia`).

use crate::cadastros;
use crate::fluxo::MesFluxo;
use crate::modelo::{DadosCategoria, DadosConta, DadosRecorrencia, DadosTitulo, Motivo, NovaBaixa};
use crate::repositorio::cadastros::{Categoria, Conta, Recorrencia};
use crate::repositorio::titulos::{Filtro, Titulo};
use crate::servico::{self, Painel, TituloCompleto};
use crate::sincronia;
use chrono::NaiveDate;
use eng_erp_complemento::mensagem::{Pedido, Resposta};
use eng_erp_complemento::origem::{
    FinanceiroProjeto, ResultadoSincronizacao, Sincronizacao, SituacaoOrigem,
};
use eng_plataforma::banco::Db;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tempo::hoje;
use serde::Deserialize;
use std::sync::LazyLock;
use ts_rs::TS;

/// O complemento em execução: só o banco dele.
pub struct Financeiro {
    /// A conexão (schema `financeiro`).
    pub db: Db,
}

/// O módulo no registro de comandos.
pub struct ModuloFinanceiro;

/// Todos os comandos do complemento.
pub fn registro() -> &'static Registro<Financeiro> {
    static REGISTRO: LazyLock<Registro<Financeiro>> = LazyLock::new(|| {
        let mut r = Registro::novo();
        r.modulo::<ModuloFinanceiro>();
        r
    });
    &REGISTRO
}

/// Atende um pedido do ERP (depois do `iniciar`, que o `main` trata).
pub async fn atender(f: &Financeiro, p: Pedido) -> Resposta {
    let args = if p.args.is_null() {
        serde_json::json!({})
    } else {
        p.args
    };
    let r = match registro().chamar(f, &p.cmd, args) {
        Some(fut) => fut.await,
        None => Err(Erro::ComandoDesconhecido(p.cmd.clone())),
    };
    Resposta::de(p.id, r)
}

/// Declara um comando: a struct de entrada (com os campos e a documentação) e o que ele faz.
macro_rules! comando {
    ($(#[$m:meta])* $nome:ident, $cmd:literal, $saida:ty, { $($(#[$fm:meta])* $campo:ident: $tipo:ty),* $(,)? }, |$s:ident, $db:ident| $corpo:expr) => {
        $(#[$m])*
        #[derive(Debug, Deserialize, TS)]
        pub struct $nome {
            $($(#[$fm])* pub $campo: $tipo,)*
        }

        impl Comando<Financeiro> for $nome {
            const NOME: &'static str = $cmd;
            type Saida = $saida;
            async fn executar(self, app: &Financeiro) -> Resultado<Self::Saida> {
                let $s = self;
                let $db = &app.db;
                $corpo.await
            }
        }
    };
}

// os submódulos vêm depois da macro, para usá-la
pub mod conciliacao;
pub mod fiscal;
pub mod relatorios;

impl Modulo<Financeiro> for ModuloFinanceiro {
    const NOME: &'static str = "fin";
    fn comandos(r: &mut Registro<Financeiro>) {
        let n = "fin";
        r.registrar::<FinPainel>(n);
        r.registrar::<FinTitulos>(n);
        r.registrar::<FinTituloVer>(n);
        r.registrar::<FinTituloSalvar>(n);
        r.registrar::<FinBaixar>(n);
        r.registrar::<FinEstornar>(n);
        r.registrar::<FinCancelar>(n);
        r.registrar::<FinFluxo>(n);
        r.registrar::<FinContas>(n);
        r.registrar::<FinContaSalvar>(n);
        r.registrar::<FinContaArquivar>(n);
        r.registrar::<FinCategorias>(n);
        r.registrar::<FinCategoriaSalvar>(n);
        r.registrar::<FinCategoriaArquivar>(n);
        r.registrar::<FinRecorrencias>(n);
        r.registrar::<FinRecorrenciaSalvar>(n);
        r.registrar::<FinRecorrenciaArquivar>(n);
        r.registrar::<FinSincronizar>(n);
        r.registrar::<FinSituacaoOrigens>(n);
        r.registrar::<FinProjeto>(n);
        fiscal::registrar(r);
        conciliacao::registrar(r);
        relatorios::registrar(r);
    }
}

comando!(
    /// O resumo: saldo das contas, a receber e a pagar (vencidos e próximos 30 dias).
    FinPainel, "fin_painel", Painel, {}, |_s, db| servico::painel(db, hoje())
);
comando!(
    /// Os títulos, pelos filtros.
    FinTitulos, "fin_titulos", Vec<Titulo>, {
        /// `receber` ou `pagar`.
        #[ts(optional = nullable)] tipo: Option<String>,
        /// Um status, `abertos` ou `vencidos`.
        #[ts(optional = nullable)] status: Option<String>,
        /// Parte do código, da pessoa, da descrição ou da referência.
        #[ts(optional = nullable)] busca: Option<String>,
        /// Vencimento a partir de.
        #[ts(optional = nullable)] de: Option<NaiveDate>,
        /// Vencimento até.
        #[ts(optional = nullable)] ate: Option<NaiveDate>,
    },
    |s, db| async move {
        let f = Filtro {
            tipo: s.tipo.as_deref().filter(|x| !x.is_empty()),
            status: s.status.as_deref().filter(|x| !x.is_empty()),
            busca: s.busca.as_deref(),
            de: s.de,
            ate: s.ate,
            hoje: Some(hoje()),
        };
        servico::listar(db, &f).await
    }
);
comando!(
    /// Um título com as baixas.
    FinTituloVer, "fin_titulo_ver", TituloCompleto, {
        /// Id.
        id: i64,
    }, |s, db| servico::ver(db, s.id, hoje())
);
comando!(
    /// Lança (sem `id`) ou edita um título.
    FinTituloSalvar, "fin_titulo_salvar", TituloCompleto, {
        /// Id; vazio = novo.
        #[ts(optional = nullable)] id: Option<i64>,
        /// Os dados.
        dados: DadosTitulo,
    }, |s, db| servico::salvar(db, s.id, s.dados, hoje())
);
comando!(
    /// Dá baixa (total ou parcial).
    FinBaixar, "fin_baixar", TituloCompleto, {
        /// Id do título.
        id: i64,
        /// A baixa.
        baixa: NovaBaixa,
    }, |s, db| servico::baixar(db, s.id, s.baixa, hoje())
);
comando!(
    /// Estorna uma baixa.
    FinEstornar, "fin_estornar", TituloCompleto, {
        /// Id da baixa.
        baixa_id: i64,
        /// Por quê.
        motivo: Motivo,
    }, |s, db| servico::estornar(db, s.baixa_id, s.motivo, hoje())
);
comando!(
    /// Cancela um título.
    FinCancelar, "fin_cancelar", TituloCompleto, {
        /// Id do título.
        id: i64,
        /// Por quê.
        motivo: Motivo,
    }, |s, db| servico::cancelar(db, s.id, s.motivo, hoje())
);
comando!(
    /// O fluxo de caixa mês a mês.
    FinFluxo, "fin_fluxo", Vec<MesFluxo>, {
        /// O primeiro mês (vazio = dois meses atrás).
        #[ts(optional = nullable)] de: Option<NaiveDate>,
        /// Quantos meses (vazio = 6).
        #[ts(optional = nullable)] meses: Option<u32>,
    },
    |s, db| async move {
        let h = hoje();
        let de = s.de.unwrap_or_else(|| crate::fluxo::somar_meses(crate::modelo::mes(h), 0) - chrono::Months::new(2));
        servico::fluxo(db, de, s.meses.unwrap_or(6), h).await
    }
);
comando!(
    /// As contas bancárias e o caixa, com o saldo.
    FinContas, "fin_contas", Vec<Conta>, {}, |_s, db| cadastros::contas(db)
);
comando!(
    /// Cria ou grava uma conta.
    FinContaSalvar, "fin_conta_salvar", Vec<Conta>, {
        /// Id; vazio = nova.
        #[ts(optional = nullable)] id: Option<i64>,
        /// Os dados.
        dados: DadosConta,
    }, |s, db| cadastros::salvar_conta(db, s.id, s.dados, hoje())
);
comando!(
    /// Arquiva uma conta.
    FinContaArquivar, "fin_conta_arquivar", (), {
        /// Id.
        id: i64,
    }, |s, db| cadastros::arquivar(db, "conta", s.id)
);
comando!(
    /// O plano de contas.
    FinCategorias, "fin_categorias", Vec<Categoria>, {}, |_s, db| cadastros::categorias(db)
);
comando!(
    /// Cria ou grava uma categoria.
    FinCategoriaSalvar, "fin_categoria_salvar", Vec<Categoria>, {
        /// Id; vazio = nova.
        #[ts(optional = nullable)] id: Option<i64>,
        /// Os dados.
        dados: DadosCategoria,
    }, |s, db| cadastros::salvar_categoria(db, s.id, s.dados)
);
comando!(
    /// Arquiva uma categoria.
    FinCategoriaArquivar, "fin_categoria_arquivar", (), {
        /// Id.
        id: i64,
    }, |s, db| cadastros::arquivar(db, "categoria", s.id)
);
comando!(
    /// As despesas fixas.
    FinRecorrencias, "fin_recorrencias", Vec<Recorrencia>, {}, |_s, db| cadastros::recorrencias(db)
);
comando!(
    /// Cria ou grava uma despesa fixa (e gera os títulos que já vencem).
    FinRecorrenciaSalvar, "fin_recorrencia_salvar", Vec<Recorrencia>, {
        /// Id; vazio = nova.
        #[ts(optional = nullable)] id: Option<i64>,
        /// Os dados.
        dados: DadosRecorrencia,
    }, |s, db| cadastros::salvar_recorrencia(db, s.id, s.dados, hoje())
);
comando!(
    /// Arquiva uma despesa fixa (os títulos já gerados ficam).
    FinRecorrenciaArquivar, "fin_recorrencia_arquivar", (), {
        /// Id.
        id: i64,
    }, |s, db| cadastros::arquivar(db, "recorrencia", s.id)
);
comando!(
    /// O ERP manda o que cobrar (as origens) e o que deixou de valer.
    FinSincronizar, "fin_sincronizar", ResultadoSincronizacao, {
        /// As origens.
        sincronizacao: Sincronizacao,
    }, |s, db| sincronia::sincronizar(db, s.sincronizacao, hoje())
);
comando!(
    /// A situação das origens (o que já foi recebido).
    FinSituacaoOrigens, "fin_situacao_origens", Vec<SituacaoOrigem>, {
        /// As chaves.
        chaves: Vec<String>,
    }, |s, db| async move { sincronia::situacao_origens(db, &s.chaves).await }
);
comando!(
    /// O financeiro de um projeto do ERP (1.3): os títulos lançados nele e os das origens dele.
    FinProjeto, "fin_projeto", FinanceiroProjeto, {
        /// O projeto.
        projeto_id: i64,
        /// As chaves das origens do projeto (parcelas dos contratos e OS).
        #[ts(optional = nullable)]
        chaves: Option<Vec<String>>,
    }, |s, db| async move { sincronia::do_projeto(db, s.projeto_id, &s.chaves.unwrap_or_default()).await }
);

#[cfg(test)]
mod testes {
    use super::*;

    /// O arquivo de tipos das telas do complemento tem de bater com os comandos. Para regravar:
    /// `ENG_GERAR_TIPOS=1 cargo test -p eng-erp-financeiro tipos_das_telas_em_dia`.
    #[test]
    fn tipos_das_telas_em_dia() {
        let caminho = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../app/src/complementos/financeiro/gerado/api.ts"
        );
        let novo = registro()
            .gerar_typescript()
            .replacen("eng-core", "eng-erp-financeiro", 2);
        if std::env::var("ENG_GERAR_TIPOS").is_ok() {
            std::fs::create_dir_all(std::path::Path::new(caminho).parent().unwrap()).unwrap();
            std::fs::write(caminho, &novo).unwrap();
            return;
        }
        let atual = std::fs::read_to_string(caminho).unwrap_or_default();
        assert!(atual == novo, "gerado/api.ts do Financeiro desatualizado: rode ENG_GERAR_TIPOS=1 cargo test -p eng-erp-financeiro tipos_das_telas_em_dia");
    }

    #[test]
    fn todo_comando_comeca_com_fin() {
        assert!(registro().nomes().all(|n| n.starts_with("fin_")));
    }
}
