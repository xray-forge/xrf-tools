use std::path::{Path, PathBuf};

use serde_json::json;
use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{GeneratedFile, GeneratedFiles};
use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_state::GameDefinitions;
use xrf_game_wire::GameDescription;
use xrf_testing::GeneratedTree;

use crate::description::game_describer::GameDescriber;
use crate::docs::game_docs::GameDocs;
use crate::docs::game_docs_schema::GameDocsSchema;

#[test]
fn the_guide_to_definitions_has_an_example_that_loads() {
  let files: Vec<GeneratedFile> = GameDocs::list(&GameDescriber::describe());
  let index: &str = files
    .iter()
    .find(|file| file.path == "definitions/index.md")
    .map(|file| file.text.as_str())
    .expect("a guide");
  let example: &str = index
    .split("```ltx\n")
    .nth(1)
    .and_then(|rest| rest.split("```").next())
    .expect("an example");
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    GameDefinitions::list_kinds(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("my_vest.ltx"),
        bytes: example.as_bytes().to_vec(),
      }],
    }],
  );

  GameDefinitions::read(&mut loader, None);

  assert_eq!(
    loader.finish().iter().map(ToString::to_string).collect::<Vec<String>>(),
    Vec::<String>::new()
  );
}

#[test]
fn the_documentation_site_has_the_pages_of_this_build() -> XrfResult {
  let directory: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/xrf-docs/generated/game");
  let drift: Vec<String> = GeneratedFiles::new(GameDocs::HEADER, GameDocs::list(&GameDescriber::describe()))
    .list_drift(&directory)?
    .iter()
    .map(ToString::to_string)
    .collect();

  assert!(
    drift.is_empty(),
    "the site's game pages are out of date, run `cargo make generate-docs`:\n{}",
    drift.join("\n")
  );

  Ok(())
}

#[test]
fn every_page_and_every_entry_on_it_has_its_own_address() {
  let mut paths: HashSet<String> = HashSet::default();

  for GeneratedFile { path, text } in GameDocs::list(&GameDescriber::describe()) {
    assert!(paths.insert(path.clone()), "two pages are written to {path}");

    let mut ids: HashSet<&str> = HashSet::default();

    for heading in text.lines().filter(|line| line.starts_with('#') && line.ends_with('}')) {
      let id: &str = heading
        .rsplit_once("{#")
        .map(|(_, id)| id.trim_end_matches('}'))
        .expect("an address");

      assert!(ids.insert(id), "{path} has two headings with the address #{id}");
    }
  }
}

#[test]
fn describes_every_verb_option_command_setting_read_and_function() {
  let description: GameDescription = GameDescriber::describe();
  let pages: Vec<GeneratedFile> = GameDocs::list(&description);
  let has = |path: &str, text: &str| {
    let page: &GeneratedFile = pages
      .iter()
      .find(|page| page.path == path)
      .unwrap_or_else(|| panic!("{path} is written"));

    assert!(page.text.contains(text), "{path} has {text}");
  };

  for verb in &description.launch.verbs {
    let path: String = format!("command-line/{}.md", verb.name);

    has(&path, &format!("\n# `xrf-game {}`\n", verb.name));

    for option in verb.options.iter().filter(|option| option.name != "help") {
      has(&path, &format!("#{}", option.name));
    }
  }

  for command in &description.console.commands {
    let entry: String = format!("\n## `{}` {{#", command.name);

    assert!(pages.iter().any(|page| page.text.contains(&entry)), "{entry}");
  }

  for setting in &description.settings.settings {
    let entry: String = format!("\n## `{0}` {{#{0}}}\n", setting.name);

    assert!(pages.iter().any(|page| page.text.contains(&entry)), "{entry}");
  }

  for read in &description.reads {
    has("bridge-reads.md", &format!("\n## `{0}` {{#{0}}}\n", read.name));
  }

  for function in &description.script.simulation.functions {
    has("script-functions.md", &format!("\n### `{0}` {{#{0}}}\n", function.name));
  }
}

#[test]
fn explains_once_an_option_that_verbs_share_and_apart_one_that_differs() {
  let pages: Vec<GeneratedFile> = GameDocs::list(&GameDescriber::describe());
  let list_pages = |entry: &str| -> Vec<&str> {
    pages
      .iter()
      .filter(|page| page.path.starts_with("command-line/") && page.text.contains(entry))
      .map(|page| page.path.as_str())
      .collect()
  };

  assert_eq!(
    list_pages("# `--root <ROOT>` {#root}\n"),
    ["command-line/shared-options.md"]
  );
  assert_eq!(
    list_pages("# `--paused` {#paused}\n"),
    [
      "command-line/start.md",
      "command-line/load.md",
      "command-line/replay.md"
    ]
  );
}

#[test]
fn writes_what_a_setting_takes_and_an_index_of_a_long_group() {
  let pages: Vec<GeneratedFile> = GameDocs::list(&GameDescriber::describe());
  let read = |path: &str| -> &str {
    pages
      .iter()
      .find(|page| page.path == path)
      .map(|page| page.text.as_str())
      .unwrap_or_else(|| panic!("{path} is written"))
  };

  for (path, text) in [
    (
      "settings/audio.md",
      "\nDefault: `1`. Takes: number from 0 to 1.\n\nA level's music tracks.\n",
    ),
    (
      "settings/window.md",
      "\nValues:\n\n- `windowed`: Framed, movable and resizable window at the configured size.\n",
    ),
    (
      "settings/view/shadows.md",
      "| [`view.shadows.resolution`](#view.shadows.resolution) | `2048` | whole number from 256 to 8192 |\n",
    ),
  ] {
    assert!(read(path).contains(text), "{path} has {text}");
  }

  assert!(!read("settings/audio.md").contains("| Setting |"));
}

#[test]
fn names_console_arguments_as_a_line_writes_them() {
  let pages: Vec<GeneratedFile> = GameDocs::list(&GameDescriber::describe());
  let list_names = |path: &str, command: &str| -> Vec<&str> {
    let page: &GeneratedFile = pages.iter().find(|page| page.path == path).expect("a page");

    page
      .text
      .split(&format!("\n## `{command}`"))
      .nth(1)
      .expect("a command")
      .lines()
      .take_while(|line| !line.starts_with("## "))
      .filter_map(|line| line.strip_prefix("### "))
      .collect()
  };

  assert_eq!(
    list_names("console/general.md", "bind"),
    [
      "`<action>` {#bind.action}",
      "`<key>` {#bind.key}",
      "`second` {#bind.second}"
    ]
  );
  assert_eq!(list_names("console/general.md", "pause"), ["`on|off` {#pause.switch}"]);
  assert_eq!(
    list_names("console/camera.md", "camera pose"),
    [
      "`<position>` {#camera-pose.position}",
      "`<target>` {#camera-pose.target}",
      "`free` {#camera-pose.free}",
      "`fade` {#camera-pose.fade}"
    ]
  );
}

#[test]
fn writes_beside_a_page_no_export_wrote_only_when_forced() {
  let directory: GeneratedTree = GeneratedTree::create("game_docs_foreign").expect("a directory");

  directory.write("definitions/notes.md", "# By hand\n").expect("a page");

  let refusal: XrfError =
    GameDocs::write(directory.get_root(), false, &mut Vec::new()).expect_err("a page written by hand");

  assert!(refusal.to_string().contains("(definitions/notes.md)"), "{refusal}");
  assert!(!directory.get_root().join("console/index.md").exists());

  let mut output: Vec<u8> = Vec::new();

  GameDocs::write(directory.get_root(), true, &mut output).expect("written");
  assert!(String::from_utf8_lossy(&output).starts_with("Left a page no export wrote: definitions/notes.md\n"));
  assert!(directory.get_root().join("console/index.md").exists());
}

#[test]
fn writes_the_values_of_a_schema_in_words() {
  for (schema, words) in [
    (json!({ "type": "boolean" }), "true or false"),
    (
      json!({ "enum": ["stop", "continue"], "type": "string" }),
      "`stop`, `continue`",
    ),
    (
      json!({ "type": "integer", "minimum": 0, "maximum": 200 }),
      "whole number from 0 to 200",
    ),
    (
      json!({ "type": "integer", "minimum": 0, "maximum": 9_007_199_254_740_991_u64 }),
      "whole number from 0",
    ),
    (json!({ "type": "number", "exclusiveMinimum": 0.5 }), "number above 0.5"),
    (json!({ "type": "number", "maximum": 2.0 }), "number up to 2"),
    (
      json!({ "anyOf": [{ "type": "number" }, { "type": "string", "enum": ["none"] }] }),
      "number, or `none`",
    ),
    (
      json!({ "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 }),
      "3 values, each a number",
    ),
  ] {
    assert_eq!(GameDocsSchema::describe(&schema), words);
  }
}
