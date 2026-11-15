//! Os comandos dos relatórios do Financeiro 1.1: o DRE, a cobrança dos atrasados, as notas
//! anexadas aos títulos e o pacote do contador.

use super::Financeiro;
use crate::anexos::{self, ConteudoAnexo};
use crate::contador::{self, Pacote};
use crate::modelo::mes;
use crate::relatorios::cobranca::Devedor;
use crate::relatorios::dre::Dre;
use crate::relatorios::servico::{self, NovoContato};
use crate::repositorio::anexos::Anexo;
use crate::repositorio::relatorios::ContatoCobranca;
use chrono::NaiveDate;
use eng_plataforma::comando::{Comando, Registro};
use eng_plataforma::erro::Resultado;
use eng_plataforma::tempo::hoje;
use serde::Deserialize;
use ts_rs::TS;

/// Registra os comandos dos relatórios.
pub fn registrar(r: &mut Registro<Financeiro>) {
    let n = "fin";
    r.registrar::<FinDre>(n);
    r.registrar::<FinCobranca>(n);
    r.registrar::<FinCobrancaRegistrar>(n);
    r.registrar::<FinCobrancaContatos>(n);
    r.registrar::<FinAnexar>(n);
    r.registrar::<FinAnexoAbrir>(n);
    r.registrar::<FinAnexoArquivar>(n);
    r.registrar::<FinPacoteContador>(n);
}

comando!(
    /// O DRE gerencial do mês (com o acumulado do ano).
    FinDre, "fin_dre", Dre, {
        /// O mês (vazio = este).
        #[ts(optional = nullable)] mes: Option<NaiveDate>,
        /// `competencia` (padrão) ou `caixa`.
        #[ts(optional = nullable)] base: Option<String>,
    }, |s, db| async move { servico::dre(db, s.mes.unwrap_or_else(|| mes(hoje())), s.base.as_deref().unwrap_or("competencia")).await }
);
comando!(
    /// Os clientes com títulos atrasados, com a mensagem pronta.
    FinCobranca, "fin_cobranca", Vec<Devedor>, {}, |_s, db| servico::cobranca(db, hoje())
);
comando!(
    /// Registra um contato de cobrança (e o próximo combinado).
    FinCobrancaRegistrar, "fin_cobranca_registrar", Vec<Devedor>, {
        /// O contato.
        contato: NovoContato,
    }, |s, db| servico::registrar(db, s.contato, hoje())
);
comando!(
    /// Os contatos de cobrança de um título.
    FinCobrancaContatos, "fin_cobranca_contatos", Vec<ContatoCobranca>, {
        /// O título.
        titulo_id: i64,
    }, |s, db| servico::contatos(db, s.titulo_id)
);
comando!(
    /// Anexa um arquivo (nota fiscal em PDF ou XML, boleto) ao título.
    FinAnexar, "fin_anexar", Vec<Anexo>, {
        /// O título.
        titulo_id: i64,
        /// O nome do arquivo.
        nome: String,
        /// O tipo (`application/pdf`); vazio = pela extensão.
        #[ts(optional = nullable)] tipo: Option<String>,
        /// O arquivo em base64.
        conteudo: String,
    }, |s, db| async move { anexos::anexar(db, s.titulo_id, &s.nome, s.tipo.as_deref().unwrap_or(""), &s.conteudo).await }
);
comando!(
    /// O conteúdo de um anexo, para abrir.
    FinAnexoAbrir, "fin_anexo_abrir", ConteudoAnexo, {
        /// Id.
        id: i64,
    }, |s, db| anexos::abrir(db, s.id)
);
comando!(
    /// Arquiva um anexo.
    FinAnexoArquivar, "fin_anexo_arquivar", (), {
        /// Id.
        id: i64,
    }, |s, db| anexos::arquivar(db, s.id)
);
comando!(
    /// Gera o pacote do contador do mês (pasta e .zip em Documentos\Eng ERP\Pacote do contador).
    FinPacoteContador, "fin_pacote_contador", Pacote, {
        /// O mês.
        mes: NaiveDate,
    }, |s, db| contador::gerar(db, s.mes)
);
