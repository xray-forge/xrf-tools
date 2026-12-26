/// Result of a command, with its error as the message the page shows.
pub type TauriResult<T = ()> = Result<T, String>;
