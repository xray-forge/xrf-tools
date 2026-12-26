//! Application windows as plugins see them: the invoking window, native handles, close approvals, and windows still
//! hidden.

mod held_window;
mod invoking_window;
mod window_close_approvals;
mod window_handles;
mod window_reveals;
mod window_transitions;

#[cfg(test)]
mod tests;

pub use invoking_window::InvokingWindow;
pub use window_close_approvals::WindowCloseApprovals;
pub use window_handles::WindowHandles;
pub use window_reveals::WindowReveals;
