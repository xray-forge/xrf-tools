//! Window control by its page: showing it, approving its close, and logging the page's decisions about leaving.

pub(crate) mod commands;
mod request;

pub(crate) use request::LeaveDecision;
