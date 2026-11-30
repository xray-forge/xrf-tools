use std::io::Write;
use std::sync::{Arc, Mutex};

/// Where the endpoint's answers go: the stream of whoever drives the game, none while nobody does.
pub(crate) type GameEndpointOutput = Arc<Mutex<Option<Box<dyn Write + Send>>>>;
