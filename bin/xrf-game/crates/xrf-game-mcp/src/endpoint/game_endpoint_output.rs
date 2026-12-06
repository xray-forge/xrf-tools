use std::io::Write;
use std::sync::{Arc, Mutex};

/// Answer stream of the current driver; `None` while nobody drives.
pub(crate) type GameEndpointOutput = Arc<Mutex<Option<Box<dyn Write + Send>>>>;
