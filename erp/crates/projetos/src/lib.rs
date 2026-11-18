//! # eng-erp-projetos
//!
//! O módulo **Projetos** do Eng ERP (ADR 0047, versão 1.2), pedido do Denys: "cliente → projeto /
//! serviço, e lá dentro ter tudo". O projeto é o trabalho para um cliente; dentro dele ficam o
//! cronograma e tudo o que já existe no ERP ligado a ele.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | cronograma | [`cronograma`] | etapas, dependências, marcos, grupos, caminho crítico, linha de base (só a conta) |
//! | modelo | [`modelo`] | a ficha do projeto, a situação e o que pode mudar de situação |
//! | repositório | [`repositorio`] | todo o SQL (`projeto.projeto`, `projeto.ligacao`, a vista `projeto.membro`) |
//! | serviço | [`servico`] | listar, ver (com o que pertence ao projeto), salvar, situação, cronograma, ligar e desligar |
//! | mapa | [`mapa`] | os projetos no mapa, no ponto do cliente de cada um (1.4) |
//! | comandos | [`comandos`] | a porta das telas (`projeto_*`) |
//!
//! O que pertence ao projeto: o orçamento, o contrato e a OS ligados à mão e o que vem deles (o
//! contrato e as OS do orçamento ligado, as OS do contrato ligado). Cada item fica em um projeto só.
//! Nada é apagado (arquivar; a ligação desfeita guarda a data); toda gravação é auditada.

pub mod comandos;
pub mod cronograma;
pub mod mapa;
pub mod modelo;
pub mod repositorio;
pub mod servico;
