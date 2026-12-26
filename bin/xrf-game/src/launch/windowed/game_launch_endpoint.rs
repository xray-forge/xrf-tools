/// Control endpoint of a windowed run (`--mcp` or `--listen`); `--mcp` wins when both are given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameLaunchEndpoint {
  /// Line protocol over standard input and output, as the MCP bridge starts the game (`--mcp`). The end of input quits.
  Streams,
  /// Loopback port that a bridge attaches to, written to `attach.json` (`--listen`). A bridge that leaves quits
  /// nothing.
  Listen,
}
