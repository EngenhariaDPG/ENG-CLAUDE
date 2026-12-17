//! # eng-obras
//!
//! O **JF Obras**: as obras novas do Cadastro Nacional de Obras (CNO) da Receita num programa avulso, sem
//! instalador e sem banco de dados para instalar. Veio do "Obras do CNO" do Eng CRM (fase 9), sem a pesquisa na
//! internet e sem o funil: só a base, o mapa, as rotas e as visitas.
//!
//! | Módulo | O que faz |
//! | --- | --- |
//! | [`modelo`] | A configuração, a obra com as marcações, a rota |
//! | [`repositorio`] | O SQL (um arquivo SQLite na pasta de dados, ao lado do programa) |
//! | [`atualizar`] | Baixa o `cno.zip`, lê as cidades escolhidas e põe as obras no mapa |
//! | [`rotas`] | A ordem da visita e os endereços do Google Maps |
//! | [`comandos`] | O que a tela chama (o `Registro` tipado do Eng) |
//! | [`validade`] | O prazo da cópia (90 dias desde a compilação): vencida, o programa fecha sem mensagem |
//!
//! O download e a leitura do CNO são os do crate `eng-cno` (os mesmos do Eng CRM e do Eng ERP); o centro da cidade e
//! a busca do endereço no OpenStreetMap são os do `eng-geo`.

pub mod atualizar;
pub mod comandos;
pub mod modelo;
pub mod repositorio;
pub mod rotas;
pub mod validade;

#[cfg(test)]
mod testes;
