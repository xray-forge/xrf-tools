//! Only the run's assembly in `src/run/` and `main` name the developer tools' crates; `game_crate_tiers` holds the
//! rest.

use std::path::{Path, PathBuf};

use crate::tests::fixtures::list_rust_sources;

struct Layer {
  name: &'static str,
  /// Files, or directories ending in `/`, that name the layer freely. Their module path also names it:
  /// `run/game_run.rs` is `crate::run::game_run`.
  sources: &'static [&'static str],
  crates: &'static [&'static str],
  /// Other files that may name the layer, written as `sources` are.
  homes: &'static [&'static str],
  /// Advice printed with the layer's refusals.
  fixes: &'static str,
}

const TOOLS: Layer = Layer {
  name: "developer tools",
  sources: &[],
  crates: &["xrf_game_tools", "xrf_game_devtools", "xrf_game_endpoint"],
  homes: &["run/", "main.rs"],
  fixes: "move the code into `xrf-game-tools`; have the run's assembly pass the file what it needs from the tools; \
          take the tool's state through a part `GameTools` creates; or have presentation call the tool through a trait \
          it declares, as `GameScreenshotTaker`",
};

const LAYERS: &[Layer] = &[TOOLS];

/// Test modules compose every layer, so none is checked.
const SKIPPED: &str = "tests";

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

struct NamedPath {
  segments: Vec<String>,
  line: usize,
}

struct Violation {
  file: String,
  line: usize,
  edge: String,
}

/// Leaves out comments, string and character literals and lifetimes, so that only code names a path.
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

  /// Skips `r"…"` and `br#"…"#` from `at`.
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

  /// Skips a character literal or a lifetime.
  fn skip_quote(chars: &[char], at: usize) -> usize {
    match (chars.get(at + 1), chars.get(at + 2)) {
      (Some('\\'), _) => {
        // The escaped character may itself be a quote.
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

/// Finds every path from a root: `crate`, `super` resolved against the file's module, and any crate's name.
struct PathFinder<'a> {
  tokens: &'a [Token],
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

  fn is_super(&self, at: usize) -> bool {
    let is_named: bool = matches!(
      self.tokens.get(at).map(|token| &token.kind),
      Some(TokenKind::Ident(name)) if name == "super"
    );

    is_named && self.tokens.get(at + 1).map(|token| &token.kind) == Some(&TokenKind::PathSeparator)
  }

  /// A leading `::` still starts a path.
  fn is_root(&self, at: usize) -> bool {
    if at == 0 || self.tokens[at - 1].kind != TokenKind::PathSeparator {
      return true;
    }

    !matches!(
      self.tokens.get(at.wrapping_sub(2)).map(|token| &token.kind),
      Some(TokenKind::Ident(_) | TokenKind::Other('>'))
    )
  }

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
  fn holds(&self, file: &str) -> bool {
    [self.sources, self.homes]
      .iter()
      .any(|sources| sources.iter().any(|source| Self::is_within(file, source)))
  }

  fn is_within(file: &str, source: &str) -> bool {
    match source.strip_suffix('/') {
      Some(directory) => file.strip_prefix(directory).is_some_and(|rest| rest.starts_with('/')),
      None => file == source,
    }
  }

  /// Returns `None` for the crate's root files, which nothing names by path.
  fn find_module(source: &str) -> Option<Vec<&str>> {
    let module: &str = match source.strip_suffix('/') {
      Some(directory) => directory,
      None if source == "lib.rs" || source == "main.rs" => return None,
      None => source.strip_suffix(".rs")?,
    };

    Some(module.split('/').collect())
  }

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

fn list_sources(src: &Path) -> Vec<PathBuf> {
  list_rust_sources(src)
    .iter()
    .map(|path| path.strip_prefix(src).expect("a source below src").to_path_buf())
    .filter(|path| !path.starts_with(SKIPPED))
    .collect()
}

fn module_of(file: &str) -> Vec<String> {
  let mut module: Vec<String> = file.split('/').map(String::from).collect();
  let stem: String = module.pop().unwrap_or_default();
  let stem: &str = stem.trim_end_matches(".rs");

  if stem != "mod" && stem != "lib" && stem != "main" {
    module.push(String::from(stem));
  }

  module
}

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

fn read_source(src: &Path, file: &str) -> String {
  xrf_fs::read_to_string(src.join(file)).expect("a source reads")
}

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

  for source in list_sources(&src) {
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
fn refuses_a_line_planted_outside_the_assembly_that_names_the_tools() {
  let planted: &str = "\
use xrf_game_presentation::GameViewTarget;
use xrf_game_tools::GamePanels;
use xrf_game_endpoint::GameEndpoint;
use crate::run::game_run::GameRun;
use xrf_game_devtools::DevtoolsBuild;
use xrf_game_wire::GameLaunch;
";

  assert_eq!(
    refuse("description/game_describer.rs", planted),
    vec![
      "src/description/game_describer.rs:2: -> xrf_game_tools (developer tools)",
      "src/description/game_describer.rs:3: -> xrf_game_endpoint (developer tools)",
      "src/description/game_describer.rs:5: -> xrf_game_devtools (developer tools)",
    ]
  );
  assert_eq!(
    refuse(
      "launch/game_launch_plan.rs",
      "fn tools() -> xrf_game_tools::GameTools { todo!() }\nuse super::game_launch_run::GameLaunchRun;\n"
    ),
    vec!["src/launch/game_launch_plan.rs:1: -> xrf_game_tools (developer tools)"],
    "a qualified path in a signature is caught as a `use` is"
  );
  assert_eq!(
    refuse("runner/game_runner.rs", planted).len(),
    3,
    "a directory named like a home is not one"
  );

  for home in ["run/game_run.rs", "run/windowed/game_app.rs", "main.rs"] {
    assert!(
      refuse(home, planted).is_empty(),
      "{home}, the assembly's, names the tools"
    );
  }
}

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
use crate::{screen::game_screen::GameScreen, tools::game_panel::GamePanel};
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
  let edges: Vec<String> = find_violations(&FIXTURE_LAYER, "screen/game_main_menu.rs", source)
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
