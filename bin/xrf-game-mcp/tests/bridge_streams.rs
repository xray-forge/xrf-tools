//! The bridge's standard output carries the MCP protocol alone. Run from a directory of its own, with no game beside
//! it, it answers `initialize` and `tools/list` there, and says it lists its own tools alone, and why, on standard
//! error and in its own log file.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Output, Stdio};

use serde_json::Value;
use xrf_game_mcp::GameBridgeLogSetup;

/// What the client sends: an `initialize`, then a `tools/list`.
const REQUESTS: &str = concat!(
  r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
  "\n",
  r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
  "\n",
);

/// Runs the bridge at `bridge` over [`REQUESTS`], its input then closed, which ends it.
fn serve(bridge: &Path) -> Output {
  let mut child: Child = Command::new(bridge)
    .env_remove("RUST_LOG")
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("started");
  let mut input: ChildStdin = child.stdin.take().expect("piped");

  input.write_all(REQUESTS.as_bytes()).expect("sent");
  drop(input);

  child.wait_with_output().expect("ended")
}

#[test]
fn writes_the_protocol_alone_on_standard_output_and_its_warning_on_standard_error_and_its_own_log() {
  let built: &Path = Path::new(env!("CARGO_BIN_EXE_xrf-game-mcp"));
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-game-mcp-streams-{}", std::process::id()));
  let bridge: PathBuf = directory.join(built.file_name().expect("named"));

  let _ = xrf_fs::remove_dir_all(&directory);
  xrf_fs::create_dir_all(&directory).expect("the directory");
  xrf_fs::copy(built, &bridge).expect("copied");

  let output: Output = serve(&bridge);
  let answers: Vec<Value> = String::from_utf8(output.stdout)
    .expect("text")
    .lines()
    .map(|line| serde_json::from_str(line).unwrap_or_else(|error| panic!("{error}: no JSON-RPC line: {line}")))
    .collect();

  assert!(output.status.success(), "{:?}", output.status);
  assert_eq!(answers.len(), 2, "{answers:?}");

  for (answer, id) in answers.iter().zip(1..) {
    assert_eq!(answer["jsonrpc"], "2.0");
    assert_eq!(answer["id"], id);
  }

  let game: String = directory
    .join(format!("xrf-game{}", std::env::consts::EXE_SUFFIX))
    .display()
    .to_string();
  let warning: String = format!("The bridge lists its own tools alone, as the game '{game}' does not describe itself");
  let errors: String = String::from_utf8(output.stderr).expect("text");

  assert!(errors.contains(&warning), "{errors}");
  assert!(errors.contains("cargo make build-game"), "{errors}");

  let logs: Vec<PathBuf> = xrf_fs::read_dir(directory.join("appdata").join("logs"))
    .expect("the logs")
    .map(|entry| entry.expect("an entry").path())
    .collect();

  assert_eq!(logs.len(), 1, "{logs:?}");

  let name: String = logs[0].file_name().expect("named").to_string_lossy().into_owned();

  assert!(
    name.starts_with(&format!("{}.", GameBridgeLogSetup::LOG_NAME))
      && logs[0].extension().is_some_and(|extension| extension == "log"),
    "{name}"
  );
  assert!(xrf_fs::read_to_string(&logs[0]).expect("read").contains(&warning));

  let _ = xrf_fs::remove_dir_all(&directory);
}
