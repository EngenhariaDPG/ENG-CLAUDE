//! Eng ERP — equipamentos em obra (fase 8 do acabamento, `docs/acabamento/fase-8.md`).
//!
//! O exemplo que define o módulo: o RT de uma locadora de elevadores cremalheira inspeciona cada
//! elevador na obra da construtora que alugou, na periodicidade combinada, a partir da liberação
//! inicial. O equipamento é do cliente (a locadora) e passa por uma obra de cada vez.
//!
//! | Módulo | O que tem |
//! | --- | --- |
//! | [`periodicidade`] | "A cada N dias, semanas ou meses", a próxima inspeção e a situação do prazo — do `eng-erp-inspecao-base` |
//! | [`inspecao`] | A inspeção que o celular manda e o plano das pendências — do `eng-erp-inspecao-base` |
//! | [`inspecoes`] | As inspeções: começar, registrar (uma vez por `uuid`), pendências, fotos, ver |
//! | [`inspecoes_correcao`] | A correção da inspeção que vem do celular (fase 15): pendências e PDF novo |
//! | [`inspecoes_repositorio`] | O SQL das inspeções e das pendências |
//! | [`modelo`] | As fichas (tipo, equipamento, obra, ida para a obra, ajustes) e as conferências (sem banco) |
//! | [`pdf`] | O gerador de PDF (Helvetica WinAnsi, fotos JPEG/PNG) e o relatório de inspeção — do `eng-erp-inspecao-base` |
//! | [`relatorio_da_obra`] | O relatório da obra (fase 18): completo ou só a parte dela, gerado na hora |
//! | [`relatorio_inspecao`] | O PDF de cada inspeção no cofre e nos documentos da locadora (na transação dela) |
//! | [`fotos_perdidas`] | A vistoria sem as fotos que ficaram no computador antigo (fase 32) |
//! | [`repositorio`] | Todo o SQL do schema `equipamento` |
//! | [`servico`] | O equipamento: lista, ficha, obras, checklist |
//! | [`obras`] | A obra: lista, ficha com os equipamentos |
//! | [`tipos`] | A personalização: os tipos e os ajustes |
//! | [`agenda`] | O calendário das inspeções e o painel do Hoje e do sininho |
//! | [`ics`] | O calendário das inspeções em iCalendar (para o Mitra e outros calendários assinarem) — do `eng-erp-inspecao-base` |
//! | [`campo`] | O pareamento com o Eng Campo: ligar o servidor de campo, a porta, a chave e o QR |
//! | [`campo_dados`] | O que o Eng Campo leva para a obra (equipamentos em obra, checklist, pendências, ajustes) |
//! | [`mudancas`] | O que o Eng Campo criou ou mudou na rua (F8-R11, F8-R12, F8-R14): o formato e as regras de dependência |
//! | [`mudancas_servico`] | A importação revisada (F8-R13): receber, a lista "Vindos do celular", aceitar, recusar, aceitar tudo |
//! | [`mudancas_aplicar`] | O que cada mudança aceita grava (pelas funções `*_na_transacao` das telas) |
//! | [`mudancas_modelos`] | O modelo, o tipo e o laudo que vêm do celular (fase 16) |
//! | [`mudancas_repositorio`] | O SQL das mudanças do celular (migração 0013) |
//! | [`cno`] | A situação das obras no Cadastro Nacional de Obras da Receita (fase 9, F9-R02) |
//! | [`cno_repositorio`] | O SQL da conferência no CNO (migração 0014) |
//! | [`comandos`] | Os comandos `equipamento_*` e `obra_*` que as telas chamam |
//! | [`comandos_mudancas`] | Os comandos `campo_mudanca*` da lista "Vindos do celular" |
//! | [`vistorias`] | A aba Vistorias (fase 31): as vistorias do período agrupadas por cliente, obra, equipamento ou mês |
//! | [`vistorias_repositorio`] | O SQL da aba Vistorias (só leitura) |
//! | [`relatorio_vistorias`] | O relatório de vistorias do período: o resumo e, se pedido, cada vistoria completa |
//! | [`comandos_vistorias`] | Os comandos `equipamento_vistorias*` |

pub mod agenda;
pub mod campo;
pub mod campo_dados;
pub mod campo_historico;
pub mod cno;
pub mod cno_repositorio;
pub mod comandos;
pub mod comandos_laudos;
pub mod comandos_lugar;
pub mod comandos_modelos;
pub mod comandos_mudancas;
pub mod comandos_vistorias;
pub mod imagens;
pub mod inspecoes;
pub mod inspecoes_correcao;
pub mod inspecoes_repositorio;
pub mod laudos;
pub mod laudos_repositorio;
/// O lugar da obra e o Raio-X da obra (fase 22).
pub mod lugar;
pub mod modelo;
pub mod modelos;
pub mod modelos_repositorio;
pub mod mudancas;
pub mod mudancas_aplicar;
pub mod mudancas_modelos;
pub mod mudancas_repositorio;
pub mod mudancas_servico;
pub mod obras;
pub mod relatorio_da_obra;
pub mod fotos_perdidas;
pub mod relatorio_inspecao;
pub mod relatorio_vistorias;
pub mod repositorio;
pub mod servico;
pub mod temas;
pub mod tipos;
pub mod vistorias;
pub mod vistorias_repositorio;

// o que roda também no celular mora no `eng-erp-inspecao-base` (fase 8, etapa E1); os caminhos de antes
// (`crate::inspecao`, `crate::pdf`…) continuam valendo por estas reexportações
pub use eng_erp_inspecao_base::{evento, ics, inspecao, pdf, periodicidade};
