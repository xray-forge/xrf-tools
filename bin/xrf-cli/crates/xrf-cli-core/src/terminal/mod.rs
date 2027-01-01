//! Text that commands share: job progress, mounts, unreachable and duplicated source files, and quoted command lines.

mod cli_job;
mod mount_description;
mod shell_argument;
mod source_reachability;
mod terminal_progress_sink;

pub use cli_job::CliJob;
pub use mount_description::MountDescription;
pub use shell_argument::ShellArgument;
pub use source_reachability::SourceReachability;
pub(crate) use terminal_progress_sink::TerminalProgressSink;
