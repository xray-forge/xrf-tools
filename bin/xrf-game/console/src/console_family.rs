use crate::console_context::ConsoleContext;

/// Context type family independent of borrows: `Context<'a>` is the context borrowed for `'a`. Programs lend their
/// state for one line (`execute(&mut context, line)`) instead of sharing it, and commands work for every borrow. A
/// self-owning context uses `type Context<'a> = Self`.
pub trait ConsoleFamily: 'static {
  type Context<'a>: ConsoleContext;
}
