//! Trait generico de instrumentacao com implementacao nula de custo zero.

/// Receptor de eventos emitidos por um algoritmo durante sua execucao.
///
/// E generico no tipo de evento `Ev` para permitir reutilizacao futura em
/// outros dominios (ordenacao, arvores, etc.).
pub trait Tracer<Ev> {
    /// Recebe um evento emitido pelo algoritmo.
    fn emit(&mut self, event: Ev);

    /// Indica se este tracer esta ativo.
    ///
    /// Algoritmos podem consultar `tracer.enabled()` antes de montar dados
    /// caros (como fatias ou textos formatados), evitando trabalho quando o
    /// tracer e [`NoTrace`].
    #[inline]
    fn enabled(&self) -> bool {
        true
    }
}

/// Tracer nulo que descarta todos os eventos.
///
/// Como `emit` e vazio e `enabled` retorna `false` com `#[inline(always)]`,
/// o compilador elimina completamente a instrumentacao na monomorfizacao.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct NoTrace;

impl<Ev> Tracer<Ev> for NoTrace {
    #[inline(always)]
    fn emit(&mut self, _event: Ev) {}

    #[inline(always)]
    fn enabled(&self) -> bool {
        false
    }
}

impl<Ev, F> Tracer<Ev> for F
where
    F: FnMut(Ev),
{
    #[inline]
    fn emit(&mut self, event: Ev) {
        self(event);
    }
}
