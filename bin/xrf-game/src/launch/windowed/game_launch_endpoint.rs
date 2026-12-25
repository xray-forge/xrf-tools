/// The control endpoint a windowed run serves a bridge by, as `--mcp` or `--listen` asks; `--mcp` wins beside both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameLaunchEndpoint {
  /// The line protocol over standard input and output, as the MCP bridge starts the game (`--mcp`); input ending quits.
  Streams,
  /// A loopback port a bridge attaches to, written to `attach.json` (`--listen`); a bridge leaving quits nothing.
  Listen,
}
