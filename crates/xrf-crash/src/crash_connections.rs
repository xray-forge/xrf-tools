use std::sync::atomic::{AtomicUsize, Ordering};

use minidumper::Client;

/// Connections of a process's dumps, each of which uses one up: its server closes it.
pub(crate) struct CrashConnections {
  clients: Vec<Client>,
  used: AtomicUsize,
}

impl CrashConnections {
  /// Dumps of a process at most, the last of which is kept for a crash.
  pub(crate) const COUNT: usize = 5;

  /// Opens the connections with `open`, and the one of the messages, which lasts.
  ///
  /// # Errors
  ///
  /// Returns the error of a connection that does not open.
  pub(crate) fn open<E>(open: impl Fn() -> Result<Client, E>) -> Result<(Self, Client), E> {
    // On macOS a dump closes the process's first connection, whichever asked for it, and the server puts its last one
    // in that place. The messages' connection is the second, so it stays, and the dumps use the first and then the
    // others from the last.
    let first: Client = open()?;
    let messages: Client = open()?;
    let mut clients: Vec<Client> = (1..Self::COUNT).map(|_| open()).collect::<Result<_, E>>()?;

    clients.push(first);

    Ok((
      Self {
        clients,
        used: AtomicUsize::new(0),
      },
      messages,
    ))
  }

  /// Returns the connection of the next dump, if one is left. It takes no lock and allocates nothing, as a crash asks
  /// for it.
  pub(crate) fn take(&self) -> Option<&Client> {
    self.clients.iter().nth_back(self.used.fetch_add(1, Ordering::Relaxed))
  }
}
