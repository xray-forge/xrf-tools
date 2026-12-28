//! Walk from a thread's registers through its callers, by the unwind information of the modules.

mod stack_unwinder;
mod thread_walker;
mod unwind_registers;
mod walked_stack;

pub(crate) use thread_walker::ThreadWalker;
pub(crate) use walked_stack::WalkedStack;
