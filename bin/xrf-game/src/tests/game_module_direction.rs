//! The direction the crate's modules depend in, read from its own sources. The root (arguments and the launch plan, the
//! description, directories, crash reports, logging, the run's assembly, `main` and the library's root) names
//! everything; the developer tools in `src/tools/` name all but the root; every other module is presentation, which
//! names neither, nor the tools' crates, nor the control endpoint's wire. A path is caught wherever it is named: a `use`
//! at any depth, grouped or `pub`, and a qualified path in an expression or a type, `super::` resolved by file. It
//! takes no exceptions.

use std::fs;
use std::path::{Path, PathBuf};

/// One part of the crate that presentation never depends on: its own `sources`, whose module paths it is named by, and
/// the `crates` it owns, which no file outside its sources, its `homes` and the root's names.
struct Layer {
  name: &'static str,
  /// The layer's sources, which name it freely: a directory below the sources, ending in `/`, or one file. Each but the
  /// crate's root files is the module path the layer is named by (`tools/` is `crate::tools`, `run/game_run.rs`
  /// `crate::run::game_run`).
  sources: &'static [&'static str],
  crates: &'static [&'static str],
  /// The files besides its own and the root's that may name the layer, written as `sources` are.
  homes: &'static [&'static str],
  /// What a file naming the layer from outside does instead, said with its refusals.
  fixes: &'static str,
}

/// The root's sources: what the game's root crate keeps, which names every layer.
const ROOT_SOURCES: &[&str] = &[
  "arguments/",
  "crash/",
  "description/",
  "directories/",
  "launch/",
  "logging/",
  "run/game_app.rs",
  "run/game_run.rs",
  "run/game_run_headless.rs",
  "run/game_tools.rs",
  "lib.rs",
  "main.rs",
];

/// The root, named by the tools until they leave the crate.
const ROOT: Layer = Layer {
  name: "root",
  sources: ROOT_SOURCES,
  crates: &[],
  homes: &["tools/"],
  fixes: "have the run's assembly pass the value in, as it passes the build, or map the root's type to presentation's \
          beside the assembly, as `--window-input` becomes `GameWindowInput`",
};

/// The developer tools: their own module and the crates only they use.
const TOOLS: Layer = Layer {
  name: "developer tools",
  sources: &["tools/"],
  crates: &["xrf_game_devtools", "xrf_game_endpoint"],
  homes: &[],
  fixes: "move the file into `src/tools/`; take the tool's state through `GameExtensions`, which `GameTools` fills; \
          keep the data in presentation and its formatting in the tools, as `GameMainTimes` and `GameMainTimesText`; \
          or have the tool answer through a deferred console effect",
};

/// The control endpoint's wire, which the tools and the root map the game's own facts to.
const WIRE: Layer = Layer {
  name: "wire",
  sources: &[],
  crates: &["xrf_game_wire"],
  homes: &["tools/"],
  fixes: "keep the game's own constant or type, held equal to the wire's in `src/tests/game_wire_facts.rs`, and map it \
          in `src/tools/control/` or the root",
};

/// The layers, each a row; a new layer is one more.
const LAYERS: &[Layer] = &[ROOT, TOOLS, WIRE];

/// The crate's test modules, which compose every layer and are checked by none.
const SKIPPED: &str = "tests";

/// One token of a source with comments, strings and characters left out, and the line it starts on.
#[derive(Clone, Debug, PartialEq)]
enum TokenKind {
  Ident(String),
  PathSeparator,
  OpenBrace,
  CloseBrace,
  Comma,
  Star,
  Other(char),
}

#[derive(Clone, Debug)]
struct Token {
  kind: TokenKind,
  line: usize,
}

/// A path a source names, from its root, with the line it is named on.
struct NamedPath {
  segments: Vec<String>,
  line: usize,
}

/// A path a layer may not name, where it is named and the edge it makes.
struct Violation {
  file: String,
  line: usize,
  edge: String,
}

/// Reads a source into tokens: comments, string and character literals and lifetimes are left out, so a path is only
/// what the code names.
struct Lexer;

impl Lexer {
  fn read(source: &str) -> Vec<Token> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens: Vec<Token> = Vec::new();
    let mut line: usize = 1;
    let mut at: usize = 0;

    while at < chars.len() {
      let current: char = chars[at];
      let next: Option<char> = chars.get(at + 1).copied();

      match current {
        '\n' => {
          line += 1;
          at += 1;
        }
        _ if current.is_whitespace() => at += 1,
        '/' if next == Some('/') => {
          while at < chars.len() && chars[at] != '\n' {
            at += 1;
          }
        }
        '/' if next == Some('*') => {
          let mut depth: usize = 0;

          while at < chars.len() {
            if chars[at] == '/' && chars.get(at + 1) == Some(&'*') {
              depth += 1;
              at += 2;
            } else if chars[at] == '*' && chars.get(at + 1) == Some(&'/') {
              depth -= 1;
              at += 2;

              if depth == 0 {
                break;
              }
            } else {
              if chars[at] == '\n' {
                line += 1;
              }

              at += 1;
            }
          }
        }
        '"' => at = Self::skip_string(&chars, at + 1, &mut line),
        'r' | 'b' if Self::is_raw_string(&chars, at) => at = Self::skip_raw_string(&chars, at, &mut line),
        'b' if next == Some('"') => at = Self::skip_string(&chars, at + 2, &mut line),
        'b' if next == Some('\'') => at = Self::skip_quote(&chars, at + 1),
        '\'' => at = Self::skip_quote(&chars, at),
        ':' if next == Some(':') => {
          tokens.push(Token {
            kind: TokenKind::PathSeparator,
            line,
          });
          at += 2;
        }
        _ if current.is_alphabetic() || current == '_' => {
          let start: usize = at;

          while at < chars.len() && (chars[at].is_alphanumeric() || chars[at] == '_') {
            at += 1;
          }

          tokens.push(Token {
            kind: TokenKind::Ident(chars[start..at].iter().collect()),
            line,
          });
        }
        _ => {
          tokens.push(Token {
            kind: match current {
              '{' => TokenKind::OpenBrace,
              '}' => TokenKind::CloseBrace,
              ',' => TokenKind::Comma,
              '*' => TokenKind::Star,
              other => TokenKind::Other(other),
            },
            line,
          });
          at += 1;
        }
      }
    }

    tokens
  }

  /// Skips a string whose body starts at `at`, escapes included, returning where it ends.
  fn skip_string(chars: &[char], mut at: usize, line: &mut usize) -> usize {
    while at < chars.len() {
      match chars[at] {
        '\\' => at += 2,
        '"' => return at + 1,
        '\n' => {
          *line += 1;
          at += 1;
        }
        _ => at += 1,
      }
    }

    at
  }

  fn is_raw_string(chars: &[char], at: usize) -> bool {
    let mut next: usize = at;

    if chars.get(next) == Some(&'b') {
      next += 1;
    }

    if chars.get(next) != Some(&'r') {
      return false;
    }

    next += 1;

    while chars.get(next) == Some(&'#') {
      next += 1;
    }

    chars.get(next) == Some(&'"') && (at == 0 || !(chars[at - 1].is_alphanumeric() || chars[at - 1] == '_'))
  }

  /// Skips a raw string starting at `at` (`r"…"`, `br#"…"#`), returning where it ends.
  fn skip_raw_string(chars: &[char], mut at: usize, line: &mut usize) -> usize {
    while chars[at] != '#' && chars[at] != '"' {
      at += 1;
    }

    let mut hashes: usize = 0;

    while chars[at] == '#' {
      hashes += 1;
      at += 1;
    }

    at += 1;

    while at < chars.len() {
      if chars[at] == '"' && (1..=hashes).all(|offset| chars.get(at + offset) == Some(&'#')) {
        return at + 1 + hashes;
      }

      if chars[at] == '\n' {
        *line += 1;
      }

      at += 1;
    }

    at
  }

  /// Skips a character literal or a lifetime whose quote is at `at`, returning where it ends.
  fn skip_quote(chars: &[char], at: usize) -> usize {
    match (chars.get(at + 1), chars.get(at + 2)) {
      (Some('\\'), _) => {
        // Past the escaped character, which may itself be a quote.
        let mut end: usize = at + 3;

        while end < chars.len() && chars[end] != '\'' {
          end += 1;
        }

        end + 1
      }
      (Some(_), Some('\'')) => at + 3,
      _ => {
        let mut end: usize = at + 1;

        while end < chars.len() && (chars[end].is_alphanumeric() || chars[end] == '_') {
          end += 1;
        }

        end
      }
    }
  }
}

/// Finds every path a source names from a root: `crate`, `super` resolved against the file's module, and any
/// crate's name.
struct PathFinder<'a> {
  tokens: &'a [Token],
  /// The module path of the file read: its directories, and its stem unless it is a `mod.rs`.
  module: Vec<String>,
}

impl PathFinder<'_> {
  fn find(&self) -> Vec<NamedPath> {
    let mut paths: Vec<NamedPath> = Vec::new();

    for at in 0..self.tokens.len() {
      let TokenKind::Ident(ident) = &self.tokens[at].kind else {
        continue;
      };

      if !self.is_root(at) || self.tokens.get(at + 1).map(|token| &token.kind) != Some(&TokenKind::PathSeparator) {
        continue;
      }

      match ident.as_str() {
        "crate" => self.read_tree(at + 2, Vec::new(), &mut paths),
        "super" => {
          let mut module: Vec<String> = self.module.clone();
          let mut next: usize = at;

          while self.is_super(next) {
            module.pop();
            next += 2;
          }

          self.read_tree(next, module, &mut paths);
        }
        "self" | "Self" => {}
        name => paths.push(NamedPath {
          segments: vec![String::from("::"), String::from(name)],
          line: self.tokens[at].line,
        }),
      }
    }

    paths
  }

  /// Whether `super::` stands at `at`.
  fn is_super(&self, at: usize) -> bool {
    let is_named: bool = matches!(
      self.tokens.get(at).map(|token| &token.kind),
      Some(TokenKind::Ident(name)) if name == "super"
    );

    is_named && self.tokens.get(at + 1).map(|token| &token.kind) == Some(&TokenKind::PathSeparator)
  }

  /// Whether the identifier at `at` starts a path: nothing joins it to a path before, unless a leading `::` does.
  fn is_root(&self, at: usize) -> bool {
    if at == 0 || self.tokens[at - 1].kind != TokenKind::PathSeparator {
      return true;
    }

    !matches!(
      self.tokens.get(at.wrapping_sub(2)).map(|token| &token.kind),
      Some(TokenKind::Ident(_) | TokenKind::Other('>'))
    )
  }

  /// Reads the path or `use` tree starting at `at` below `prefix` into `paths`.
  fn read_tree(&self, at: usize, prefix: Vec<String>, paths: &mut Vec<NamedPath>) {
    let Some(token) = self.tokens.get(at) else {
      return;
    };

    match &token.kind {
      TokenKind::OpenBrace => {
        let mut next: usize = at + 1;
        let mut depth: usize = 0;
        let mut item_start: usize = next;

        while let Some(inner) = self.tokens.get(next) {
          match inner.kind {
            TokenKind::OpenBrace => depth += 1,
            TokenKind::CloseBrace if depth == 0 => {
              self.read_tree(item_start, prefix, paths);
              return;
            }
            TokenKind::CloseBrace => depth -= 1,
            TokenKind::Comma if depth == 0 => {
              self.read_tree(item_start, prefix.clone(), paths);
              item_start = next + 1;
            }
            _ => {}
          }

          next += 1;
        }
      }
      TokenKind::Ident(name) if name == "self" => paths.push(NamedPath {
        segments: prefix,
        line: token.line,
      }),
      TokenKind::Ident(name) => {
        let mut segments: Vec<String> = prefix;

        segments.push(name.clone());

        if self.tokens.get(at + 1).map(|token| &token.kind) == Some(&TokenKind::PathSeparator) {
          self.read_tree(at + 2, segments, paths);
        } else {
          paths.push(NamedPath {
            segments,
            line: token.line,
          });
        }
      }
      TokenKind::Star => {
        let mut segments: Vec<String> = prefix;

        segments.push(String::from("*"));
        paths.push(NamedPath {
          segments,
          line: token.line,
        });
      }
      _ => paths.push(NamedPath {
        segments: prefix,
        line: token.line,
      }),
    }
  }
}

impl Layer {
  /// Whether `file`, relative to the sources, names the layer freely: one of its own sources, its homes or the root's.
  fn holds(&self, file: &str) -> bool {
    [self.sources, self.homes, ROOT_SOURCES]
      .iter()
      .any(|sources| sources.iter().any(|source| Self::is_within(file, source)))
  }

  /// Whether `file` is `source`: the file itself, or one below it when it is a directory.
  fn is_within(file: &str, source: &str) -> bool {
    match source.strip_suffix('/') {
      Some(directory) => file.strip_prefix(directory).is_some_and(|rest| rest.starts_with('/')),
      None => file == source,
    }
  }

  /// Returns the module path `source` is named by (`run/game_run.rs` is `run::game_run`); `None` for the crate's root
  /// files, which nothing names by path.
  fn find_module(source: &str) -> Option<Vec<&str>> {
    let module: &str = match source.strip_suffix('/') {
      Some(directory) => directory,
      None if source == "lib.rs" || source == "main.rs" => return None,
      None => source.strip_suffix(".rs")?,
    };

    Some(module.split('/').collect())
  }

  /// The path into the layer that `path` names (`crate::tools::draw::game_draw_kind::…`, `xrf_game_devtools`); `None`
  /// where it names nothing of the layer.
  fn reach(&self, path: &NamedPath) -> Option<String> {
    let segments: Vec<&str> = path.segments.iter().map(String::as_str).collect();

    if let ["::", name] = segments.as_slice() {
      return self.crates.contains(name).then(|| String::from(*name));
    }

    self
      .sources
      .iter()
      .filter_map(|source| Self::find_module(source))
      .any(|module| segments.starts_with(&module))
      .then(|| format!("crate::{}", segments.join("::")))
  }
}

/// Reads every source of the crate below `src` relative to it, `tests/` left out.
fn read_sources(src: &Path) -> Vec<PathBuf> {
  let mut pending: Vec<PathBuf> = vec![src.to_path_buf()];
  let mut sources: Vec<PathBuf> = Vec::new();

  while let Some(directory) = pending.pop() {
    for entry in fs::read_dir(&directory).expect("the sources list") {
      let path: PathBuf = entry.expect("a source entry").path();

      if path.is_dir() {
        if path != src.join(SKIPPED) {
          pending.push(path);
        }
      } else if path.extension().is_some_and(|extension| extension == "rs") {
        sources.push(path.strip_prefix(src).expect("a source below src").to_path_buf());
      }
    }
  }

  sources.sort();
  sources
}

/// The module path of `file`: its directories and its stem, a `mod.rs` or `lib.rs` its directory alone.
fn module_of(file: &str) -> Vec<String> {
  let mut module: Vec<String> = file.split('/').map(String::from).collect();
  let stem: String = module.pop().unwrap_or_default();
  let stem: &str = stem.trim_end_matches(".rs");

  if stem != "mod" && stem != "lib" && stem != "main" {
    module.push(String::from(stem));
  }

  module
}

/// Every path into `layer` that `source`, the file `file` of the crate, names; none for a file of the layer itself.
fn find_violations(layer: &Layer, file: &str, source: &str) -> Vec<Violation> {
  if layer.holds(file) {
    return Vec::new();
  }

  let tokens: Vec<Token> = Lexer::read(source);
  let finder: PathFinder<'_> = PathFinder {
    tokens: &tokens,
    module: module_of(file),
  };

  finder
    .find()
    .iter()
    .filter_map(|path| {
      layer.reach(path).map(|reached| Violation {
        file: String::from(file),
        line: path.line,
        edge: reached,
      })
    })
    .collect()
}

fn src() -> PathBuf {
  Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Reads `file` of the crate's sources, relative to them.
fn read_source(src: &Path, file: &str) -> String {
  fs::read_to_string(src.join(file)).expect("a source reads")
}

/// The refusals `source`, the file `file` of the crate, earns from every layer: where it names one from outside its
/// sources and homes, the path it names and the layer.
fn refuse(file: &str, source: &str) -> Vec<String> {
  LAYERS
    .iter()
    .flat_map(|layer| {
      find_violations(layer, file, source).into_iter().map(move |violation| {
        format!(
          "src/{}:{}: -> {} ({})",
          violation.file, violation.line, violation.edge, layer.name
        )
      })
    })
    .collect()
}

#[test]
fn names_each_layer_only_from_its_own_modules() {
  let src: PathBuf = src();
  let mut lines: Vec<String> = Vec::new();

  for source in read_sources(&src) {
    let file: String = source.to_string_lossy().replace('\\', "/");

    lines.extend(refuse(&file, &read_source(&src, &file)));
  }

  let fixes: Vec<String> = LAYERS
    .iter()
    .filter(|layer| lines.iter().any(|line| line.ends_with(&format!("({})", layer.name))))
    .map(|layer| format!("for a path into the {}: {}", layer.name, layer.fixes))
    .collect();

  assert!(
    lines.is_empty(),
    "{} paths name a layer from outside it:\n{}\n{}",
    lines.len(),
    lines.join("\n"),
    fixes.join("\n")
  );
}

#[test]
fn names_in_each_layer_only_modules_and_files_that_exist() {
  let src: PathBuf = src();

  for layer in LAYERS {
    for source in layer.sources.iter().chain(layer.homes) {
      let path: PathBuf = src.join(source.trim_end_matches('/'));
      let is_held: bool = if source.ends_with('/') {
        path.join("mod.rs").is_file()
      } else {
        path.is_file()
      };

      assert!(
        is_held,
        "layer {} names {source}, which the crate does not hold",
        layer.name
      );
    }
  }
}

#[test]
fn refuses_a_line_planted_in_a_presentation_file_that_names_the_root_the_tools_or_the_wire() {
  let planted: &str = "\
use crate::view::game_view_target::GameViewTarget;
use crate::tools::devtools::game_panels::GamePanels;
use xrf_game_endpoint::GameEndpoint;
use crate::arguments::game_window_input_argument::GameWindowInputArgument;
use crate::run::game_run::GameRun;
use crate::run::game_run_end::GameRunEnd;
use xrf_game_wire::GameLaunch;
";

  assert_eq!(
    refuse("view/game_view_target.rs", planted),
    vec![
      "src/view/game_view_target.rs:4: -> crate::arguments::game_window_input_argument::GameWindowInputArgument (root)",
      "src/view/game_view_target.rs:5: -> crate::run::game_run::GameRun (root)",
      "src/view/game_view_target.rs:2: -> crate::tools::devtools::game_panels::GamePanels (developer tools)",
      "src/view/game_view_target.rs:3: -> xrf_game_endpoint (developer tools)",
      "src/view/game_view_target.rs:7: -> xrf_game_wire (wire)",
    ]
  );
  assert_eq!(
    refuse(
      "run/game_play.rs",
      "use super::game_tools::GameTools;\nuse super::game_flow::GameFlow;\n"
    ),
    vec!["src/run/game_play.rs:1: -> crate::run::game_tools::GameTools (root)"],
    "a play file of the run is presentation, its assembly's files the root's"
  );
  assert_eq!(
    refuse("toolsmith/game_toolsmith.rs", planted).len(),
    5,
    "a directory named like a home is not one"
  );

  for root in [
    "run/game_tools.rs",
    "run/game_run.rs",
    "description/game_describer.rs",
    "main.rs",
    "lib.rs",
  ] {
    assert!(
      refuse(root, planted).is_empty(),
      "{root}, the root's, names every layer"
    );
  }

  assert!(
    refuse("tools/devtools/game_panels.rs", planted).is_empty(),
    "the tools name the root and the wire until they leave the crate"
  );
}

/// A layer of the self-test alone: module `tools` and crate `xrf_tools`.
const FIXTURE_LAYER: Layer = Layer {
  name: "tools",
  sources: &["tools/"],
  crates: &["xrf_tools"],
  homes: &[],
  fixes: "",
};

#[test]
fn finds_a_path_named_in_each_way_a_source_can_name_it() {
  let source: &str = "\
use xrf_tools_wire::ToolsWire;
pub use crate::tools::game_tool::GameTool;
use crate::{view::game_view::GameView, tools::game_panel::GamePanel};
use crate::tools::{game_panels::GamePanels, game_readout::GameReadout};
use super::super::tools::game_menu::GameMenu;
// use crate::tools::game_hidden::GameHidden;
fn read() {
  use crate::tools::game_sound::GameSound;
  let text: &str = \"crate::tools::game_text::GameText\";
  let source: Box<dyn xrf_tools::ToolsSource> = todo!();
  let _ = crate::tools::game_level::GameLevel::list_levels;
  let _: xrf_tools::Space = ::xrf_tools::Id::NULL;
  let _ = 'a';
}
";
  let edges: Vec<String> = find_violations(&FIXTURE_LAYER, "view/game_view_target.rs", source)
    .into_iter()
    .map(|violation| format!("{}: {}", violation.line, violation.edge))
    .collect();

  assert_eq!(
    edges,
    vec![
      "2: crate::tools::game_tool::GameTool",
      "3: crate::tools::game_panel::GamePanel",
      "4: crate::tools::game_panels::GamePanels",
      "4: crate::tools::game_readout::GameReadout",
      "5: crate::tools::game_menu::GameMenu",
      "8: crate::tools::game_sound::GameSound",
      "10: xrf_tools",
      "11: crate::tools::game_level::GameLevel::list_levels",
      "12: xrf_tools",
      "12: xrf_tools",
    ]
  );
  assert!(
    find_violations(&FIXTURE_LAYER, "tools/game_tool.rs", source).is_empty(),
    "a file of the layer names it freely"
  );
}
