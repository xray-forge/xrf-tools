//! The border between the crates of X-Ray's files (`xray-*`) and ours: which workspace crates may use which.

mod border_exception;
mod border_rule;
mod crate_border;
mod crate_dependency;
mod crate_part;
mod crate_side;
mod workspace_border;
mod workspace_crate;
