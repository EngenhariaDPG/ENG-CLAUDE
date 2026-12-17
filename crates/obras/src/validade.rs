//! A validade do programa (pedido do Denys em 17/12): cada cópia funciona por um prazo contado da compilação (90 dias,
//! a não ser que a build diga outro). Vencida, o programa fecha na abertura, sem mensagem e sem mexer nos dados.
//!
//! As datas são segundos desde 1970 (UTC). Para atrasar o relógio do computador não adiantar, o programa guarda o
//! maior horário em que já abriu ([`CHAVE_VISTO`]): se ele já passou do fim, ou se o relógio está antes da
//! compilação (com um dia de folga para fuso e relógio errado), vale como vencido.

/// Onde fica o maior horário em que o programa já abriu (tabela `parametro` do banco).
pub const CHAVE_VISTO: &str = "visto_em";

/// Folga para o relógio um pouco atrasado (fuso, relógio do Windows sem acerto): um dia.
const FOLGA: u64 = 86_400;

/// Os segundos de um texto de algarismos, em tempo de compilação (o `env!` da build); texto estranho vira 0.
pub const fn segundos(texto: &str) -> u64 {
    let b = texto.as_bytes();
    let mut i = 0;
    let mut n: u64 = 0;
    while i < b.len() {
        if !b[i].is_ascii_digit() {
            return 0;
        }
        n = n * 10 + (b[i] - b'0') as u64;
        i += 1;
    }
    n
}

/// A cópia venceu? `agora` é o relógio do computador; `compilado` e `ate`, as datas gravadas na build; `visto`, o
/// maior horário em que o programa já abriu neste computador. Sem datas gravadas (`ate` 0), nunca vence.
pub fn vencido(agora: u64, compilado: u64, ate: u64, visto: Option<u64>) -> bool {
    if ate == 0 {
        return false;
    }
    let relogio_para_tras = agora + FOLGA < compilado;
    agora > ate || visto.is_some_and(|v| v > ate) || relogio_para_tras
}

#[cfg(test)]
mod testes {
    use super::*;

    /// 17/12/2026 00:00 UTC e 90 dias depois.
    const COMPILADO: u64 = 1_797_465_600;
    const ATE: u64 = COMPILADO + 90 * 86_400;

    #[test]
    fn dentro_do_prazo_funciona() {
        assert!(!vencido(COMPILADO + 10 * 86_400, COMPILADO, ATE, None));
        assert!(!vencido(ATE, COMPILADO, ATE, Some(ATE - 5)));
        // o relógio um pouco atrás da compilação (fuso) ainda vale
        assert!(!vencido(COMPILADO - 3_600, COMPILADO, ATE, None));
    }

    #[test]
    fn depois_do_prazo_para() {
        assert!(vencido(ATE + 1, COMPILADO, ATE, None));
    }

    #[test]
    fn voltar_o_relogio_nao_adianta() {
        // já abriu depois do fim e o relógio voltou para dentro do prazo
        assert!(vencido(COMPILADO + 86_400, COMPILADO, ATE, Some(ATE + 60)));
        // o relógio antes da compilação
        assert!(vencido(COMPILADO - 10 * 86_400, COMPILADO, ATE, None));
    }

    #[test]
    fn sem_datas_nunca_vence_e_o_texto_da_build() {
        assert!(!vencido(u64::MAX / 2, 0, 0, None));
        assert_eq!(segundos("1797465600"), 1_797_465_600);
        assert_eq!(segundos("17x"), 0);
    }
}
