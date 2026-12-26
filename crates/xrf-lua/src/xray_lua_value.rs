use full_moon::ast::{Expression, Var};
use full_moon::tokenizer::{StringLiteralQuoteType, TokenType};

use crate::lua_scope::LuaScope;
use crate::xray_lua_binding::XrayLuaBinding;

/// Argument of a Lua call, read without running the script.
#[derive(Clone, Debug, PartialEq)]
pub enum XrayLuaValue {
  String(String),
  Number(f64),
  Boolean(bool),
  /// A global name, or a dotted name such as `blend.srcalpha`, kept verbatim.
  Name(String),
  /// A bare name of a local or a parameter, with its binding.
  Local {
    name: String,
    binding: XrayLuaBinding,
  },
  /// Anything else: a table, an operation, a call, or a string that cannot be decoded.
  Other,
}

impl XrayLuaValue {
  /// Reads one argument expression without running the script, resolving a bare name through `scope`.
  pub(crate) fn of(expression: &Expression, scope: &LuaScope) -> Self {
    match expression {
      Expression::String(token) => match token.token().token_type() {
        TokenType::StringLiteral {
          literal, quote_type, ..
        } => Self::read_string(literal, *quote_type).map_or(Self::Other, Self::String),
        _ => Self::Other,
      },
      Expression::Number(token) => Self::read_number(&token.token().to_string()).map_or(Self::Other, Self::Number),
      // `nil` and `...` are symbols too, and are not read.
      Expression::Symbol(token) => match token.token().to_string().as_str() {
        "true" => Self::Boolean(true),
        "false" => Self::Boolean(false),
        _ => Self::Other,
      },
      Expression::Var(Var::Name(token)) => {
        let name: String = token.token().to_string();

        match scope.resolve(&name) {
          Some(binding) => Self::Local {
            binding: binding.clone(),
            name,
          },
          None => Self::Name(name),
        }
      }
      // A dotted name such as `blend.srcalpha` is kept as spelled, since only the renderer's tables give it a value.
      Expression::Var(variable) => Self::Name(variable.to_string().trim().to_owned()),
      _ => Self::Other,
    }
  }

  /// Reads a number literal: decimal with an optional fraction and exponent, or a hexadecimal integer.
  ///
  /// Returns `None` for a hexadecimal float, and for a spelling only LuaJIT's FFI reads, such as `10LL` or `1i`.
  fn read_number(literal: &str) -> Option<f64> {
    match literal.strip_prefix("0x").or_else(|| literal.strip_prefix("0X")) {
      // Exact only up to 2^53, far above the numbers scripts use.
      Some(digits) => u64::from_str_radix(digits, 16).ok().map(|number| number as f64),
      None => literal.parse::<f64>().ok(),
    }
  }

  /// Reads a string literal: a long bracket as written, and a quoted string with its escapes decoded as LuaJIT's lexer
  /// does (`lj_lex.c`).
  ///
  /// Returns `None` for a string the lexer would refuse, or one that is not UTF-8.
  fn read_string(literal: &str, quote_type: StringLiteralQuoteType) -> Option<String> {
    match quote_type {
      // A long bracket has no escapes, and a newline right after it is dropped.
      StringLiteralQuoteType::Brackets => Some(Self::skip_newline(literal).to_owned()),
      _ => Self::unescape(literal),
    }
  }

  /// Returns the text after one leading newline sequence, `\n`, `\r`, `\r\n` or `\n\r`, as the lexer's `inclinenumber`.
  fn skip_newline(text: &str) -> &str {
    let mut characters = text.chars();

    match (characters.next(), characters.next()) {
      (Some('\n'), Some('\r')) | (Some('\r'), Some('\n')) => &text[2..],
      (Some('\n' | '\r'), _) => &text[1..],
      _ => text,
    }
  }

  /// Decodes a quoted string's escapes as `lj_lex.c` does, or returns `None` for an unknown one.
  fn unescape(literal: &str) -> Option<String> {
    let bytes: &[u8] = literal.as_bytes();
    let mut value: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut at: usize = 0;

    while at < bytes.len() {
      if bytes[at] != b'\\' {
        value.push(bytes[at]);
        at += 1;

        continue;
      }

      let escape: u8 = *bytes.get(at + 1)?;

      at += 2;

      match escape {
        b'a' => value.push(0x07),
        b'b' => value.push(0x08),
        b'f' => value.push(0x0C),
        b'n' => value.push(b'\n'),
        b'r' => value.push(b'\r'),
        b't' => value.push(b'\t'),
        b'v' => value.push(0x0B),
        b'\\' | b'"' | b'\'' => value.push(escape),
        // An escaped line break is a line break, and a two-byte one counts once.
        b'\n' | b'\r' => {
          value.push(b'\n');

          if bytes
            .get(at)
            .is_some_and(|next| matches!(next, b'\n' | b'\r') && *next != escape)
          {
            at += 1;
          }
        }
        // Exactly two hexadecimal digits.
        b'x' => {
          value.push(u8::try_from(Self::read_hex(bytes.get(at..at + 2)?)?).ok()?);
          at += 2;
        }
        // Skips the following whitespace, line breaks included.
        b'z' => {
          while bytes.get(at).is_some_and(|byte| Self::is_space(*byte)) {
            at += 1;
          }
        }
        // `\u{XXX}` is a code point written as UTF-8.
        b'u' => {
          if bytes.get(at) != Some(&b'{') {
            return None;
          }

          let close: usize = at + bytes[at..].iter().position(|byte| *byte == b'}')?;
          let character: char = char::from_u32(Self::read_hex(&bytes[at + 1..close])?)?;

          value.extend_from_slice(character.encode_utf8(&mut [0; 4]).as_bytes());
          at = close + 1;
        }
        // Up to three decimal digits, at most 255.
        b'0'..=b'9' => {
          let mut code: u32 = u32::from(escape - b'0');

          for _ in 0..2 {
            match bytes.get(at) {
              Some(digit) if digit.is_ascii_digit() => {
                code = code * 10 + u32::from(digit - b'0');
                at += 1;
              }
              _ => break,
            }
          }

          value.push(u8::try_from(code).ok()?);
        }
        _ => return None,
      }
    }

    String::from_utf8(value).ok()
  }

  /// Reads a run of hexadecimal digits, or returns `None` for an empty run, another character, or a value past 32 bits.
  fn read_hex(digits: &[u8]) -> Option<u32> {
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_hexdigit) {
      return None;
    }

    u32::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()
  }

  /// Returns whether a byte is whitespace to `lj_char_isspace`: a space, tab, line break, vertical tab or form feed.
  const fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r')
  }

  /// Returns the value of a literal string.
  pub fn as_string(&self) -> Option<&str> {
    match self {
      Self::String(value) => Some(value),
      _ => None,
    }
  }

  /// Returns the value of a literal number.
  pub fn as_number(&self) -> Option<f64> {
    match self {
      Self::Number(value) => Some(*value),
      _ => None,
    }
  }

  /// Returns whether this argument is the literal `true`.
  pub fn is_true(&self) -> bool {
    matches!(self, Self::Boolean(true))
  }

  /// Returns the name this argument spells, whether global, dotted or local.
  pub fn as_name(&self) -> Option<&str> {
    match self {
      Self::Name(value) | Self::Local { name: value, .. } => Some(value),
      _ => None,
    }
  }
}
