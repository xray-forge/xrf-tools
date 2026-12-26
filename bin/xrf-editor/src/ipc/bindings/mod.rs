//! TypeScript mirrors of this application's commands, and the check that the committed ones are current.
//!
//! The `xrf-ipc-typescript` crate generates them and knows nothing of this application. This module chooses the command
//! surfaces and the output directory.

pub(crate) mod command_surfaces;
mod generator;
