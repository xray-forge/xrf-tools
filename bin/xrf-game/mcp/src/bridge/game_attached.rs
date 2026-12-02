use std::io::Write;
use std::net::{Ipv4Addr, Shutdown, TcpStream};
use std::time::Duration;

use xrf_error::XrfResult;

use crate::bridge::game_channel::GameChannel;
use crate::wire::game_attach::GameAttach;

/// Hand-started game the bridge attached to, using the line protocol over the loopback connection its `--listen`
/// opened. Leaving shuts the connection, which the game reads as the bridge leaving; it quits nothing, so the next
/// bridge can attach.
pub(crate) struct GameAttached {
  /// Attach details: port, token, process and level.
  pub(crate) attach: GameAttach,
  /// Line protocol over the connection.
  pub(crate) channel: GameChannel,
  /// Connection, shut down on leaving; the channel's reader holds a clone, so dropping the writer alone would leave it
  /// open.
  stream: TcpStream,
}

impl GameAttached {
  /// Connection timeout.
  const CONNECT_WAIT: Duration = Duration::from_secs(5);

  /// Connects to the game `attach` describes and sends its token.
  ///
  /// # Errors
  ///
  /// Returns an error when the game is gone or its port refuses.
  pub(crate) fn connect(attach: GameAttach) -> XrfResult<Self> {
    let mut stream: TcpStream =
      TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, attach.port).into(), Self::CONNECT_WAIT)?;

    writeln!(stream, "{}", attach.token).and_then(|()| stream.flush())?;

    let channel: GameChannel = GameChannel::new(
      Box::new(stream.try_clone()?),
      stream.try_clone()?,
      "xrf-game-mcp-attached",
    )?;

    Ok(Self {
      attach,
      channel,
      stream,
    })
  }

  /// Shuts the connection down, so the game accepts the next bridge.
  pub(crate) fn leave(&mut self) {
    self.channel.close_input();

    if let Err(error) = self.stream.shutdown(Shutdown::Both) {
      log::debug!("The connection to the game was closed already: {error}");
    }
  }
}

impl Drop for GameAttached {
  fn drop(&mut self) {
    self.leave();
  }
}
