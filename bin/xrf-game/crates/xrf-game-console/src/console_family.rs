use crate::console_context::ConsoleContext;

/// Family of context types, where `Context<'a>` is the context borrowed for `'a`.
///
/// A program lends its state for one line (`execute(&mut context, line)`), and commands work for every borrow. A
/// context that owns its state uses `type Context<'a> = Self`.
pub trait ConsoleFamily: 'static {
  type Context<'a>: ConsoleContext;
}
