use std::io::{BufRead, Write};

use serde_json::{Map, Value, json};
use xrf_error::XrfResult;
use xrf_game_wire::GameDescriptionDigest;

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_failure::GameFailure;
use crate::server::mcp_tool_result::McpToolResult;
use crate::server::mcp_tools::McpTools;

/// MCP server over newline-delimited JSON-RPC 2.0 on standard streams.
///
/// It answers `initialize`, `ping`, `tools/list` and `tools/call`, and ignores notifications. Calls run one at a time,
/// and a start blocks until the game is ready. When a call changes the bridge's description or run level, the server
/// lists its tools again and sends `notifications/tools/list_changed` after the answer.
pub struct McpServer {
  bridge: GameBridge,
  /// Listed tools, from the bridge's description.
  tools: McpTools,
  /// Whether the tools changed since the client was last notified.
  is_relisted: bool,
}

impl McpServer {
  /// Supported protocol versions, latest first; a client requesting another gets the latest.
  pub const PROTOCOL_VERSIONS: [&'static str; 5] =
    ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05", "2024-10-07"];

  /// Server name in registration and `initialize`.
  pub const NAME: &'static str = "xrf-game";

  const PARSE_ERROR: i64 = -32_700;
  const INVALID_REQUEST: i64 = -32_600;
  const METHOD_NOT_FOUND: i64 = -32_601;
  const INVALID_PARAMS: i64 = -32_602;

  /// Agent instructions shown with the tools.
  const INSTRUCTIONS: &'static str = "Tools for the native XRF game (xrf-tools' xrf-game), a separate program from \
    the C++ game of the xrf-engine-game server. Every tool refuses unlisted arguments and values past their \
    bounds.\n\nStart: build with `cargo make build-game` in xrf-tools, then call game_start with a tree's root and a \
    spawn, such as `all`. Without a spawn the game opens its menu; start a game later with game_console `start \
    <spawn>` and game_wait `flow` `playing`. `stop` returns to the menu, and `menu` opens it over the paused game. \
    The answers of game_start and game_attach name the run's level and report a newer build of this bridge, which \
    runs once the server is reconnected.\n\nDevelopment runs: `step`, `draw`, `view debug`, `find`, the `camera` \
    commands, game_pose, and game_start `mode` and `paused` need a development run, the default of a dev build. A \
    release run refuses them and lists no game_pose. game_start `development` false tests a true release \
    run.\n\nWindow input: pass game_start `window_input` `off` for tests, checks, measurements and captures, so input \
    reaching the focused window cannot move the player. Leave it on when the user plays or will test the game, or \
    return it with game_console `window_input on` once the scene is set. A person can take it back with \
    Ctrl+Shift+F10, after which the pose may change; `windowInput` in game_read `status` shows its state.\n\nChecks: \
    call game_errors after each step, with its last mark as `after`, and read game_log after a failure. Both read the \
    log from disk. Wait with game_wait, not by sleeping, for a tick, game time, a log line or the game's flow, and \
    pass the console line that causes it as `console`. game_console `pause` holds the game and `step` steps \
    it.\n\nFailures: `The bridge refused:` means an argument, a bound or no game. `The game refused:` is the game's \
    own answer. `The game refused its start:` means options it cannot combine. Other failures say that a replay \
    parted from its recording, or that the game is gone or did not answer. After a game dies, the next tool reports \
    its exit and last errors, and game_start starts a new one. Ending the session quits a started game, and detaches \
    from an attached one, which plays on.\n\nDrawing: a started game is drawn even while its window is covered, or \
    minimised on macOS, so loads settle and captures work (`drawHidden` in game_read `status`). An attached game does \
    so only if started with `--draw-hidden`. game_start `offscreen` true opens no window.\n\nMovement: to walk, hold \
    the key with game_input: `down` `W`, `wait`, `up` `W`. A `press` moves the actor only a few centimetres. Steer \
    with `turn`; `move` turns the view in one frame, which bends the path. game_pose moves the actor at once and \
    stops it, and answers its place and the tick that took the pose (`taken`).\n\nViews: to frame a view without \
    moving the actor, call game_pose with `free` true, also while paused or in a replay, then game_capture. \
    game_console `camera goto <object>` places the free camera near an object, named by its id (`find <text>` gives \
    it), its placement key or its story id, and `camera free off` returns to the actor, which a cyan post marks \
    meanwhile. `draw` lists what can be drawn of A-Life and the level, and `draw <kind> on|off` switches one. `view \
    debug` lists the debug views, `view debug <view>` shows one, and `view debug off` ends it. `hud off` hides the \
    HUD, hands and weapon. game_read `status` reports these (`drawn`, `debugView`, `hudHidden`). game_capture answers \
    once its PNG is written: `tools` (the default) is the window's frame with panels, `clean` the world alone.";

  /// Notification that the tool list changed.
  const LIST_CHANGED: &'static str = "notifications/tools/list_changed";

  /// Creates a server over `bridge`, with tools listed from its description.
  pub fn new(bridge: GameBridge) -> Self {
    Self {
      tools: McpTools::new(bridge.get_described(), bridge.is_development()),
      bridge,
      is_relisted: false,
    }
  }

  /// Answers each `input` line on `output` until input ends, then detaches: attached games keep running and started
  /// ones quit.
  ///
  /// # Errors
  ///
  /// Returns an error when the client's streams fail.
  pub fn serve(&mut self, input: impl BufRead, mut output: impl Write) -> XrfResult<()> {
    for line in input.lines() {
      let line: String = line?;

      if line.trim().is_empty() {
        continue;
      }

      if let Some(response) = self.handle_line(&line) {
        writeln!(output, "{response}")?;
      }

      if let Some(notification) = self.take_notification() {
        writeln!(output, "{notification}")?;
      }

      output.flush()?;
    }

    if let Err(failure) = self.bridge.detach() {
      log::warn!("The game driven was not let go as the session ended: {failure}");
    }

    Ok(())
  }

  /// Takes the notification that the tool list changed; `None` when it has not since the last one.
  pub fn take_notification(&mut self) -> Option<Value> {
    std::mem::take(&mut self.is_relisted).then(|| json!({ "jsonrpc": "2.0", "method": Self::LIST_CHANGED }))
  }

  /// Returns the response to one message; `None` for notifications.
  pub fn handle_line(&mut self, line: &str) -> Option<Value> {
    let Ok(message) = serde_json::from_str::<Value>(line) else {
      return Some(Self::fail(&Value::Null, Self::PARSE_ERROR, "Parse error."));
    };
    let Some(message) = message.as_object() else {
      return Some(Self::fail(
        &Value::Null,
        Self::INVALID_REQUEST,
        "Expected a JSON-RPC message object.",
      ));
    };
    let id: &Value = message.get("id")?;
    let Some(method) = message.get("method").and_then(Value::as_str) else {
      return Some(Self::fail(id, Self::INVALID_REQUEST, "Expected a method name."));
    };
    let parameters: Value = message
      .get("params")
      .cloned()
      .unwrap_or_else(|| Value::Object(Map::new()));

    Some(match method {
      "initialize" => {
        let asked: Option<&str> = parameters.get("protocolVersion").and_then(Value::as_str);
        let version: &str = asked
          .filter(|version| Self::PROTOCOL_VERSIONS.contains(version))
          .unwrap_or(Self::PROTOCOL_VERSIONS[0]);

        Self::succeed(
          id,
          json!({
            "protocolVersion": version,
            "capabilities": { "tools": { "listChanged": true } },
            "serverInfo": { "name": Self::NAME, "version": env!("CARGO_PKG_VERSION") },
            "instructions": Self::INSTRUCTIONS,
          }),
        )
      }
      "ping" => Self::succeed(id, json!({})),
      "tools/list" => Self::succeed(id, json!({ "tools": self.tools.list() })),
      "tools/call" => self.call_tool(id, &parameters),
      _ => Self::fail(id, Self::METHOD_NOT_FOUND, &format!("Method '{method}' not found.")),
    })
  }

  fn call_tool(&mut self, id: &Value, parameters: &Value) -> Value {
    let name: &str = parameters.get("name").and_then(Value::as_str).unwrap_or_default();
    let arguments: Value = parameters.get("arguments").cloned().unwrap_or_else(|| json!({}));

    let called: Option<Result<McpToolResult, GameFailure>> = self.tools.call(&mut self.bridge, name, &arguments);

    self.relist();

    match called {
      None => Self::fail(id, Self::INVALID_PARAMS, &format!("Unknown tool '{name}'.")),
      Some(result) => Self::succeed(
        id,
        match result {
          Ok(result) => result.create_result(),
          Err(failure) => json!({ "content": [{ "type": "text", "text": failure.to_string() }], "isError": true }),
        },
      ),
    }
  }

  /// Lists the tools again when the bridge's description or run level changed, and marks the client to be notified.
  fn relist(&mut self) {
    let digest: Option<GameDescriptionDigest> = self.bridge.get_described().map(|described| described.digest);
    let is_development: bool = self.bridge.is_development();

    if digest != self.tools.get_digest() || is_development != self.tools.is_development() {
      self.tools = McpTools::new(self.bridge.get_described(), is_development);
      self.is_relisted = true;
    }
  }

  fn succeed(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
  }

  fn fail(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
  }
}
