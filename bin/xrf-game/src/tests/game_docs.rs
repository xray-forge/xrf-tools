use std::path::Path;

use serde_json::json;
use xrf_error::XrfError;
use xrf_fs::GeneratedFile;
use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_state::GameDefinitions;
use xrf_game_wire::GameDescription;
use xrf_testing::GeneratedTree;

use crate::description::game_describer::GameDescriber;
use crate::docs::game_docs::GameDocs;
use crate::docs::game_docs_schema::GameDocsSchema;

#[test]
fn writes_an_index_with_an_example_that_loads_and_the_files_it_links() {
  let directory: GeneratedTree = GeneratedTree::create("game_docs_definitions").expect("a directory");
  let mut output: Vec<u8> = Vec::new();

  GameDocs::write(directory.get_root(), false, &mut output).expect("written");
  GameDocs::write(directory.get_root(), false, &mut output).expect("written again over its own pages");

  let read = |path: &Path| -> String {
    xrf_fs::read_to_string(directory.get_root().join("definitions").join(path)).expect("a file")
  };
  let index: String = read(Path::new("index.md"));

  for kind in GameDefinitions::list_kinds().list() {
    for path in [format!("{}.md", kind.name), format!("templates/{}.ltx", kind.name)] {
      assert!(index.contains(&format!("]({path})")), "{path}");
      assert!(!read(Path::new(&path)).is_empty(), "{path}");
    }
  }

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
fn links_only_pages_and_templates_it_writes() {
  let files: Vec<GeneratedFile> = GameDocs::list(&GameDescriber::describe());

  for GeneratedFile { path, text } in &files {
    for link in text.split("](").skip(1).filter_map(|rest| rest.split(')').next()) {
      let target: &str = link.split('#').next().unwrap_or_default();

      if target.is_empty() || target.starts_with("http") {
        continue;
      }

      let mut parts: Vec<&str> = path.split('/').collect();

      parts.pop();

      for part in target.split('/') {
        if part == ".." {
          parts.pop();
        } else {
          parts.push(part);
        }
      }

      let linked: String = parts.join("/");

      assert!(files.iter().any(|file| file.path == linked), "{path} links {link}");
    }
  }
}

#[test]
fn names_every_verb_option_command_setting_read_and_function_on_pages_the_index_links() {
  let description: GameDescription = GameDescriber::describe();
  let files: Vec<GeneratedFile> = GameDocs::list(&description);
  let read = |path: &str| -> &str {
    files
      .iter()
      .find(|file| file.path == path)
      .map(|file| file.text.as_str())
      .unwrap_or_else(|| panic!("{path} is written"))
  };
  let index: &str = read("README.md");

  for path in [
    "command-line.md",
    "console.md",
    "settings.md",
    "reads.md",
    "scripts.md",
    "definitions/index.md",
  ] {
    assert!(index.contains(&format!("]({path})")), "{path}");
    assert!(read(path).starts_with(GameDocs::HEADER), "{path}");
  }

  let names = |path: &str, name: &str| assert!(read(path).contains(name), "{path} names {name}");

  for verb in &description.launch.verbs {
    names("command-line.md", &format!("\n## `xrf-game {}`\n", verb.name));

    for option in verb.options.iter().filter(|option| option.name != "help") {
      names("command-line.md", &format!("| `--{}", option.name));
    }
  }

  for command in &description.console.commands {
    names("console.md", &format!("\n## `{}`\n", command.name));
  }

  for setting in &description.settings.settings {
    names("settings.md", &format!("| `{}` |", setting.name));
  }

  names(
    "settings.md",
    "| `audio.volumes.music` | `1` | number from 0 to 1 | A level's music tracks. |",
  );
  names(
    "settings.md",
    "\nThe words of `window.mode`:\n\n- `windowed`: Framed, movable and resizable window at the configured size.\n",
  );

  for read in &description.reads {
    names("reads.md", &format!("\n## `{}`\n", read.name));
  }

  for function in &description.script.simulation.functions {
    names("scripts.md", &format!("\n## `{}`\n", function.name));
  }
}

#[test]
fn writes_beside_a_page_no_export_wrote_only_when_forced() {
  let directory: GeneratedTree = GeneratedTree::create("game_docs_foreign").expect("a directory");

  directory.write("definitions/notes.md", "# By hand\n").expect("a page");

  let refusal: XrfError =
    GameDocs::write(directory.get_root(), false, &mut Vec::new()).expect_err("a page written by hand");

  assert!(refusal.to_string().contains("(definitions/notes.md)"), "{refusal}");
  assert!(!directory.get_root().join("console.md").exists());

  let mut output: Vec<u8> = Vec::new();

  GameDocs::write(directory.get_root(), true, &mut output).expect("written");
  assert!(String::from_utf8_lossy(&output).starts_with("Left a page no export wrote: definitions/notes.md\n"));
  assert!(directory.get_root().join("console.md").exists());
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
