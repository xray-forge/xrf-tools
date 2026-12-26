//! Worker pool of the application and the plan that sizes it.

mod execution_state;

#[cfg(test)]
mod tests;

pub use execution_state::ExecutionState;
