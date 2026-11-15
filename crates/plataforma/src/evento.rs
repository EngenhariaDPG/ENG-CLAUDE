//! Eventos de domínio: um módulo avisa o que aconteceu ("título cancelado", "lead convertido") e os
//! módulos interessados reagem, **na mesma transação**, sem que quem avisa saiba quem reage.
//!
//! Assim as dependências entre módulos andam num sentido só: quem reage conhece o evento (que é um
//! tipo do módulo que avisa); quem avisa não conhece ninguém. Se uma reação falha, o erro volta para
//! quem avisou e a transação inteira é desfeita, como se tudo fosse uma operação só.
//!
//! As reações são registradas uma vez, na partida ([`instalar`]), pela camada de cima (no Eng,
//! `crates/core/src/reacoes`), que conhece todos os módulos.
//!
//! ```
//! use eng_plataforma::evento::{Evento, Reacoes};
//!
//! #[derive(Debug)]
//! struct PedidoPago { id: i64 }
//! impl Evento for PedidoPago { const NOME: &'static str = "pedido pago"; }
//!
//! fn avisar_estoque<'a, 'c>(_tx: &'a mut eng_plataforma::Tx<'c>, e: &'a PedidoPago) -> eng_plataforma::evento::Reacao<'a> {
//!     Box::pin(async move { assert_eq!(e.id, 7); Ok(()) })
//! }
//!
//! let mut r = Reacoes::novo();
//! r.reagir::<PedidoPago>("estoque", avisar_estoque);
//! assert_eq!(r.quem_reage::<PedidoPago>(), vec!["estoque"]);
//! ```

use crate::banco::Tx;
use crate::erro::{Erro, Resultado};
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt::Debug;
use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;

/// Algo que aconteceu num módulo e que outros podem querer saber. O tipo pertence ao módulo que avisa.
pub trait Evento: Any + Debug + Send + Sync {
    /// Nome para o log ("título cancelado").
    const NOME: &'static str;
}

/// O que uma reação devolve (em caixa, para guardar reações de módulos diferentes juntas).
pub type Reacao<'a> = Pin<Box<dyn Future<Output = Resultado<()>> + Send + 'a>>;

/// Uma reação a um evento do tipo `E`: recebe a transação de quem avisou e o evento.
pub type FnReacao<E> = for<'a, 'c> fn(&'a mut Tx<'c>, &'a E) -> Reacao<'a>;

/// Reação guardada sem o tipo do evento (o tipo volta na hora de chamar).
type ReacaoGuardada = Box<
    dyn for<'a, 'c> Fn(&'a mut Tx<'c>, &'a (dyn Any + Send + Sync)) -> Reacao<'a> + Send + Sync,
>;

/// Quem reage a cada evento.
#[derive(Default)]
pub struct Reacoes {
    por_evento: HashMap<TypeId, Vec<(&'static str, ReacaoGuardada)>>,
}

impl Reacoes {
    /// Nenhuma reação.
    pub fn novo() -> Self {
        Self::default()
    }

    /// `quem` reage ao evento `E` chamando `f` (na ordem em que foram registradas).
    pub fn reagir<E: Evento>(&mut self, quem: &'static str, f: FnReacao<E>) {
        let guardada: ReacaoGuardada = Box::new(move |tx, ev| {
            match (ev as &dyn Any).downcast_ref::<E>() {
                Some(e) => f(tx, e),
                // não acontece: a reação só é chamada com o tipo com que foi registrada
                None => Box::pin(async { Ok(()) }),
            }
        });
        self.por_evento
            .entry(TypeId::of::<E>())
            .or_default()
            .push((quem, guardada));
    }

    /// Nomes de quem reage a `E` (para testes e diagnóstico).
    pub fn quem_reage<E: Evento>(&self) -> Vec<&'static str> {
        self.por_evento
            .get(&TypeId::of::<E>())
            .map(|v| v.iter().map(|(q, _)| *q).collect())
            .unwrap_or_default()
    }

    /// Roda as reações a `evento`, uma a uma, na transação. Para no primeiro erro.
    pub async fn avisar<E: Evento>(&self, tx: &mut Tx<'_>, evento: &E) -> Resultado<()> {
        let Some(lista) = self.por_evento.get(&TypeId::of::<E>()) else {
            return Ok(());
        };
        for (quem, f) in lista {
            tracing::debug!("{} → {quem}", E::NOME);
            f(tx, evento).await?;
        }
        Ok(())
    }
}

static REACOES: OnceLock<Reacoes> = OnceLock::new();

/// Instala as reações do programa (uma vez; chamadas seguintes não mudam nada).
pub fn instalar(f: impl FnOnce() -> Reacoes) {
    REACOES.get_or_init(f);
}

/// Avisa o evento: as reações instaladas rodam na transação de quem avisa. Sem reações instaladas é
/// erro de programação (o evento se perderia em silêncio), e a transação é desfeita.
pub async fn avisar<E: Evento>(tx: &mut Tx<'_>, evento: &E) -> Resultado<()> {
    match REACOES.get() {
        Some(r) => r.avisar(tx, evento).await,
        None => Err(Erro::Regra(format!(
            "o evento \"{}\" não tem quem o receba: as reações não foram instaladas",
            E::NOME
        ))),
    }
}

/// As reações instaladas (para diagnóstico e testes).
pub fn instaladas() -> Option<&'static Reacoes> {
    REACOES.get()
}
