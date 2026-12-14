//! The direction the crate's modules depend in, read from its own sources: each layer names its modules and files,
//! the only ones of the crate it may name, and the crates it may not. A path is caught wherever it is named: a `use`
//! at any depth, grouped or `pub`, and a qualified path in an expression or a type, `super::` resolved by file.

use std::fs;
use std::path::{Path, PathBuf};

/// One layer of the crate: its top-level `modules`, the single `files` of other modules it holds, which together are
/// all of the crate it may name, the `refused_crates` it may not name at all, and the `refused_families`, each a crate
/// and every crate whose name starts with it and an underscore.
struct Layer {
  name: &'static str,
  modules: &'static [&'static str],
  files: &'static [&'static str],
  refused_crates: &'static [&'static str],
  refused_families: &'static [&'static str],
}

/// Crates that draw, play, take input or are the developer tools, which the simulation never names.
const PRESENTATION_CRATES: &[&str] = &[
  "xrf_world",
  "xrf_level_source",
  "xrf_audio",
  "xrf_session",
  "xrf_game_overlay",
  "xrf_game_ui",
  "xrf_game_platform",
  "xrf_game_settings",
  "xrf_game_devtools",
  "egui",
  "eframe",
  "sdl3",
  "wgpu",
];

/// The renderer and every crate named after it, which the simulation never names.
const PRESENTATION_FAMILIES: &[&str] = &["xrf_renderer"];

/// The layers, each a row; a new layer is one more.
const LAYERS: &[Layer] = &[Layer {
  name: "simulation",
  modules: &[
    "creature", "hit", "host", "phase", "record", "script", "session", "spawn", "state", "time",
  ],
  files: &[
    "save/game_save_codec.rs",
    "save/game_save_context.rs",
    "save/game_save_load.rs",
    "save/game_save_proof.rs",
    "save/game_save_round_trip.rs",
    "save/game_save_snapshot.rs",
  ],
  refused_crates: PRESENTATION_CRATES,
  refused_families: PRESENTATION_FAMILIES,
}];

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
  /// Whether `file`, relative to the sources, belongs to the layer.
  fn holds(&self, file: &str) -> bool {
    self.files.contains(&file)
      || file
        .split('/')
        .next()
        .is_some_and(|module| self.modules.contains(&module))
  }

  /// Why the layer may not name `path`, as the edge it would make; `None` where it may.
  fn refuse(&self, path: &NamedPath) -> Option<String> {
    let segments: Vec<&str> = path.segments.iter().map(String::as_str).collect();

    match segments.as_slice() {
      ["::", name] => (self.refused_crates.contains(name)
        || self
          .refused_families
          .iter()
          .any(|family| name == family || name.starts_with(&format!("{family}_"))))
      .then(|| format!("{} -> {name}", self.name)),
      [] => None,
      [module, rest @ ..] => {
        let file: Option<String> = rest.first().map(|file| format!("{module}/{file}.rs"));

        if self.modules.contains(module) || file.as_deref().is_some_and(|file| self.files.contains(&file)) {
          return None;
        }

        Some(format!("{} -> crate::{}", self.name, segments.join("::")))
      }
    }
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

/// Every path `source`, the file `file` of the crate, names that `layer` refuses.
fn find_violations(layer: &Layer, file: &str, source: &str) -> Vec<Violation> {
  let tokens: Vec<Token> = Lexer::read(source);
  let finder: PathFinder<'_> = PathFinder {
    tokens: &tokens,
    module: module_of(file),
  };

  finder
    .find()
    .iter()
    .filter_map(|path| {
      layer.refuse(path).map(|edge| Violation {
        file: String::from(file),
        line: path.line,
        edge,
      })
    })
    .collect()
}

fn src() -> PathBuf {
  Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

#[test]
fn names_from_each_layer_only_its_own_modules_and_no_crate_it_refuses() {
  let src: PathBuf = src();
  let mut violations: Vec<Violation> = Vec::new();

  for source in read_sources(&src) {
    let file: String = source.to_string_lossy().replace('\\', "/");

    for layer in LAYERS.iter().filter(|layer| layer.holds(&file)) {
      let text: String = fs::read_to_string(src.join(&source)).expect("a source reads");

      violations.extend(find_violations(layer, &file, &text));
    }
  }

  let lines: Vec<String> = violations
    .iter()
    .map(|violation| format!("src/{}:{}: {}", violation.file, violation.line, violation.edge))
    .collect();

  assert!(
    lines.is_empty(),
    "{} paths cross a layer; move the type into the layer, or have the composition pass it in as an input:\n{}",
    lines.len(),
    lines.join("\n")
  );
}

#[test]
fn names_in_each_layer_only_modules_and_files_that_exist() {
  let src: PathBuf = src();

  for layer in LAYERS {
    for module in layer.modules {
      assert!(
        src.join(module).join("mod.rs").is_file(),
        "layer {} names module {module}, which the crate does not hold",
        layer.name
      );
    }

    for file in layer.files {
      assert!(
        src.join(file).is_file(),
        "layer {} names file {file}, which the crate does not hold",
        layer.name
      );
    }
  }
}

#[test]
fn finds_a_path_named_in_each_way_a_source_can_name_it() {
  let layer: &Layer = &LAYERS[0];
  let source: &str = "\
use crate::state::game_state::GameState;
pub use crate::view::game_view::GameView;
use crate::{spawn::game_start::GameStart, input::game_controls::GameControls};
use crate::save::{game_save_codec::GameSaveCodec, game_save_job::GameSaveJob};
use super::super::hud::game_hud::GameHud;
// use crate::overlay::game_overlay::GameOverlay;
fn read() {
  use crate::sound::game_sound::GameSound;
  let text: &str = \"crate::visual::game_hands::GameHands\";
  let source: Box<dyn xrf_world::WorldLevelSource> = todo!();
  let _ = crate::level::game_level::GameLevel::list_levels;
  let _: xrf_renderer_contract::EngineSpace = ::egui::Id::NULL;
  let _ = 'a';
}
";
  let edges: Vec<String> = find_violations(layer, "state/game_state_start.rs", source)
    .into_iter()
    .map(|violation| format!("{}: {}", violation.line, violation.edge))
    .collect();

  assert_eq!(
    edges,
    vec![
      "2: simulation -> crate::view::game_view::GameView",
      "3: simulation -> crate::input::game_controls::GameControls",
      "4: simulation -> crate::save::game_save_job::GameSaveJob",
      "5: simulation -> crate::hud::game_hud::GameHud",
      "8: simulation -> crate::sound::game_sound::GameSound",
      "10: simulation -> xrf_world",
      "11: simulation -> crate::level::game_level::GameLevel::list_levels",
      "12: simulation -> xrf_renderer_contract",
      "12: simulation -> egui",
    ]
  );
}
