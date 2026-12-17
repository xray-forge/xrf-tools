use std::io::{BufRead, Write};

use serde_json::{Map, Value, json};
use xrf_error::XrfResult;
use xrf_game_wire::GameDescriptionDigest;

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_failure::GameFailure;
use crate::server::mcp_tool_result::McpToolResult;
use crate::server::mcp_tools::McpTools;

/// MCP server over standard streams speaking newline-delimited JSON-RPC 2.0 like the engine's
/// (`xrf-engine/cli/mcp/McpStdioServer.ts`): `initialize`, `ping`, `tools/list` and `tools/call`, ignoring
/// notifications. Calls run one at a time; a start waits for the game to stand ready. Its tools are listed from the
/// description the bridge holds, for the level of the run it drives; a call after which the bridge holds another
/// description or level (a game started or attached to describing itself otherwise, or running at another level) lists
/// them anew and tells the client, `notifications/tools/list_changed` after its answer.
pub struct McpServer {
  bridge: GameBridge,
  /// The tools listed, from the bridge's description.
  tools: McpTools,
  /// Whether the tools were listed anew since the client was last told.
  is_relisted: bool,
}

impl McpServer {
  /// Supported protocol versions, latest first; other requests get the latest.
  pub const PROTOCOL_VERSIONS: [&'static str; 5] =
    ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05", "2024-10-07"];

  /// Registration and introduction name.
  pub const NAME: &'static str = "xrf-game";

  const PARSE_ERROR: i64 = -32_700;
  const INVALID_REQUEST: i64 = -32_600;
  const METHOD_NOT_FOUND: i64 = -32_601;
  const INVALID_PARAMS: i64 = -32_602;

  /// Agent instructions shown with the tools.
  const INSTRUCTIONS: &'static str = "Tools for the native XRF game (xrf-tools' xrf-game), a separate program from the \
    C++ game the xrf-engine-game server drives. Build it with `cargo make build-game` in xrf-tools, then call \
    game_start with a tree's root and a spawn, as `all`, or with no spawn to open the game's menu and start one \
    later with game_console `start <spawn>` (`stop` goes back to the menu), waiting for it with game_wait `flow` \
    `playing`; `menu` opens the menu over a game, holding it paused. Its answer says where a newer build of this \
    bridge stands, which runs once the server is reconnected, and names the run's level, as game_attach's does: \
    the developer advice below (`step`, `draw`, `view debug`, `find`, the `camera` commands, game_pose, game_start \
    `mode` and `paused`) needs a development run, which a dev build's game runs by default; a release run refuses \
    it and lists no game_pose. game_start `development` `false` checks a true release run. For testing, checking, \
    measuring and captures pass game_start `window_input` `off`, so input reaching the focused window cannot move \
    the player; leave it on when the user asked for help in a game they play or will test after your setup, and hand the \
    keyboard and mouse back with game_console `window_input on` once a scene is set. A person at the machine can take \
    them back with Ctrl+Shift+F10, so a pose may move after that: game_read `status` tells whether window input \
    plays (`windowInput`). A game this bridge starts is drawn while its window is covered, or minimised on macOS, \
    so loads settle and captures answer wherever the window is (`drawHidden` in game_read `status`); one attached \
    to draws so only when started with `--draw-hidden`. game_start `offscreen` true opens no window at all, drawn and \
    captured alike, so a check takes no place on the desktop. Call game_errors after each step \
    of a check, passing its mark as `after`, and read game_log after a failure: both read the log from disk. Wait for \
    a tick, game time, a log line or the game's flow with game_wait rather than sleeping, passing the console line \
    that should meet it as its `console`; `pause` and `step` in game_console hold the game still and step it. To walk, hold the key \
    through game_input (`down` `W`, `wait`, `up` `W`): a `press` is a tap of a few centimetres. Steer with `turn`, \
    which spreads its counts over its time as a hand does, before walking or while the key is held; a `move` turns \
    its whole count in one frame, a jump of the view that bends the path, so keep it for one jump of the look or for \
    placing the pointer. A game_pose on a walking actor moves it at once and stops it, a key still held walking it \
    on from standing; game_pose is the console's `camera pose`, answered with its lines and, as structured \
    content, where it stood and the tick that took the actor's pose (`taken`), at that tick. To frame a view \
    without moving the actor, call game_pose with `free` true (taken while paused and in a replay) and capture; \
    game_console `camera goto <id>` stands the free camera a few metres off an object, \
    `find <text>` giving its id, and `camera free off` puts the view back on the actor; while the view is elsewhere \
    a cyan post marks where the actor stands. \
    game_console `draw` lists what can be drawn into the view of A-Life and the level (squads, smart terrains, the \
    switch distances, the game graph, volumes) with its colours, `draw <kind> on|off` switches one for a capture, and \
    game_read `status` names those drawn (`drawn`). `view debug` lists the renderer's debug views (the AI map's \
    missing links and covers, albedo, normals, light, overdraw and more) with how their colours read, \
    `view debug <view>` shows one in place of the normal picture and `view debug off` goes back; game_read `status` \
    names it (`debugView`). `hud off` hides the player's HUD, hands and weapon for a capture and `hud on` shows them, \
    `hud` listing the parts each can name; game_read `status` names those hidden (`hudHidden`). game_capture \
    answers once its PNG is written, so read the file next: `mode` `tools` \
    (the default) is the frame the window shows, panels and overlays included; `clean` the world alone, a debug view \
    still shown; its answer carries the metadata the PNG holds. A game that dies is said so \
    by the next tool, with its exit and its last errors; game_start then starts a new one. A failed call starts with \
    `The bridge refused:` (an argument, a bound, no game), `The game refused:` (the game's own answer) or `The game \
    refused its start:` (options its command line cannot take together, in its own words), says how a \
    check did not pass (game_verify_replay's `The replay parted`), or says the game is gone or did not answer. Every tool refuses an argument it does not list and a value past its bound. \
    Ending this session detaches from a game attached to, which plays on, and quits one game_start started.";

  /// The notification telling the client the tools were listed anew.
  const LIST_CHANGED: &'static str = "notifications/tools/list_changed";

  /// Creates a server whose tools drive the game through `bridge`, listed from the description it holds.
  pub fn new(bridge: GameBridge) -> Self {
    Self {
      tools: McpTools::new(bridge.get_described(), bridge.is_development()),
      bridge,
      is_relisted: false,
    }
  }

  /// Answers each `input` line on `output` until input ends, then releases the driven game as `game_detach` does:
  /// attached games keep running, so reconnecting never quits a hand-started game, and bridge-started games quit.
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

  /// Returns the notification telling the client its tools were listed anew, once after they were; `None` otherwise.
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

  /// Lists the tools anew where the bridge holds a description other than the one they were listed from, or lists for
  /// a run of another level, marking the client to be told.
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
