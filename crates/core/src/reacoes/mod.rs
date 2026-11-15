//! Quem reage a cada evento de domínio (`eng_plataforma::evento`, etapa 4 da ADR 0022).
//!
//! Esta é a camada de cima: conhece todos os módulos e liga o evento de um (o tipo mora em quem
//! avisa) à reação de outro (a função mora em quem reage). Assim nenhum módulo do núcleo precisa
//! conhecer quem depende dele, e as dependências andam num sentido só.
//!
//! | Evento (quem avisa)                        | Quem reage   | O que faz                                        |
//! |--------------------------------------------|--------------|--------------------------------------------------|
//! | `campanha::LeadConvertido`                 | `raio_x`     | o Raio-X do lead passa para a empresa            |
//! | `agenda::TarefaConcluida`                  | `crm`        | a tarefa vira atividade na história da empresa   |
//! | `cadastros::SetorMudou`                    | `vendas`     | hipóteses dos segmentos do setor medidas de novo |
//! | `campanha::PilotoCriado`                   | `vendas`     | a hipótese em ideia passa a "em piloto"          |
//! | `crm::OportunidadeGanha`                   | `carteira`   | os itens da venda entram na carteira             |
//! | `agenda::TarefaConcluida`                  | `entrada`    | "responder" concluída: o contato foi respondido  |
//!
//! Para um evento novo: o tipo (com `impl Evento`) no módulo que avisa, a reação
//! (`fn(&mut Tx, &E) -> Reacao`) no módulo que reage, uma linha em [`reacoes`] e uma linha na
//! tabela acima. As reações rodam na transação de quem avisa, na ordem em que estão aqui.

use crate::{agenda, cadastros, campanha, carteira, crm, entrada, raio_x, vendas};
use eng_plataforma::evento::{self, Reacoes};

/// Todas as reações do Eng.
pub fn reacoes() -> Reacoes {
    let mut r = Reacoes::novo();
    r.reagir::<campanha::LeadConvertido>("raio_x", raio_x::ao_converter_lead);
    r.reagir::<agenda::TarefaConcluida>("crm", crm::ao_concluir_tarefa);
    r.reagir::<agenda::TarefaConcluida>("entrada", entrada::ao_concluir_tarefa);
    r.reagir::<cadastros::SetorMudou>("vendas", vendas::ao_mudar_setor);
    r.reagir::<campanha::PilotoCriado>("vendas", vendas::ao_criar_piloto);
    r.reagir::<crm::OportunidadeGanha>("carteira", carteira::ao_ganhar_oportunidade);
    r
}

/// Instala as reações (uma vez por processo; chamadas seguintes não fazem nada). O `App::new`
/// chama; os testes que usam o banco sem o `App` também.
pub fn instalar() {
    evento::instalar(reacoes);
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cada_evento_tem_quem_reaja() {
        let r = reacoes();
        assert_eq!(r.quem_reage::<campanha::LeadConvertido>(), vec!["raio_x"]);
        assert_eq!(
            r.quem_reage::<agenda::TarefaConcluida>(),
            vec!["crm", "entrada"]
        );
        assert_eq!(r.quem_reage::<cadastros::SetorMudou>(), vec!["vendas"]);
        assert_eq!(r.quem_reage::<campanha::PilotoCriado>(), vec!["vendas"]);
        assert_eq!(r.quem_reage::<crm::OportunidadeGanha>(), vec!["carteira"]);
    }
}
