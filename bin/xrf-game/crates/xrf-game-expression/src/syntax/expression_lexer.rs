use crate::syntax::comparison_operator::ComparisonOperator;
use crate::syntax::expression_error::ExpressionError;
use crate::syntax::expression_token::ExpressionToken;
use crate::syntax::expression_token_kind::ExpressionTokenKind;

/// Lexer of a condition's text.
pub(crate) struct ExpressionLexer;

impl ExpressionLexer {
  /// Symbols by their text. A longer one stands before the symbol it starts with.
  const SYMBOLS: [(&'static str, ExpressionTokenKind); 9] = [
    ("==", ExpressionTokenKind::Comparison(ComparisonOperator::Equal)),
    ("!=", ExpressionTokenKind::Comparison(ComparisonOperator::NotEqual)),
    ("<=", ExpressionTokenKind::Comparison(ComparisonOperator::LessOrEqual)),
    (
      ">=",
      ExpressionTokenKind::Comparison(ComparisonOperator::GreaterOrEqual),
    ),
    ("<", ExpressionTokenKind::Comparison(ComparisonOperator::Less)),
    (">", ExpressionTokenKind::Comparison(ComparisonOperator::Greater)),
    ("(", ExpressionTokenKind::OpenBracket),
    (")", ExpressionTokenKind::CloseBracket),
    (",", ExpressionTokenKind::Comma),
  ];

  /// Splits `text` into tokens, leaving out the space between them.
  ///
  /// # Errors
  ///
  /// Returns the first character that starts no token.
  pub(crate) fn read(text: &str) -> Result<Vec<ExpressionToken<'_>>, ExpressionError> {
    let mut tokens: Vec<ExpressionToken<'_>> = Vec::new();
    let mut start: usize = 0;

    while let Some(first) = text[start..].chars().next() {
      if first.is_whitespace() {
        start += first.len_utf8();

        continue;
      }

      let (kind, token) = Self::read_token(&text[start..], first)
        .ok_or_else(|| ExpressionError::new(text, start, Self::describe_refusal(first)))?;

      tokens.push(ExpressionToken {
        kind,
        text: token,
        start,
      });
      start += token.len();
    }

    Ok(tokens)
  }

  /// Returns whether `text` is one name and nothing else.
  pub(crate) fn is_name(text: &str) -> bool {
    !text.is_empty() && text.chars().all(Self::is_word) && Self::get_word_kind(text) == ExpressionTokenKind::Name
  }

  /// Returns the token that `rest` starts with, whose first character is `first`.
  fn read_token(rest: &str, first: char) -> Option<(ExpressionTokenKind, &str)> {
    if Self::is_word(first) {
      let word: &str = &rest[..rest.find(|it| !Self::is_word(it)).unwrap_or(rest.len())];

      return Some((Self::get_word_kind(word), word));
    }

    Self::SYMBOLS
      .into_iter()
      .find(|(symbol, _)| rest.starts_with(symbol))
      .map(|(symbol, kind)| (kind, symbol))
  }

  fn get_word_kind(word: &str) -> ExpressionTokenKind {
    match word {
      "and" => ExpressionTokenKind::And,
      "or" => ExpressionTokenKind::Or,
      "not" => ExpressionTokenKind::Not,
      "true" => ExpressionTokenKind::True,
      "false" => ExpressionTokenKind::False,
      _ if Self::is_number(word) => ExpressionTokenKind::Number,
      _ => ExpressionTokenKind::Name,
    }
  }

  /// Returns whether `it` may stand in a name or a number.
  fn is_word(it: char) -> bool {
    it.is_alphanumeric() || matches!(it, '_' | '-' | '.')
  }

  /// Returns whether `word` is digits with an optional sign and fraction. `1e5` is a name.
  fn is_number(word: &str) -> bool {
    let digits: &str = word.strip_prefix('-').unwrap_or(word);
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, "0"));

    [whole, fraction]
      .iter()
      .all(|part| !part.is_empty() && part.bytes().all(|it| it.is_ascii_digit()))
  }

  /// Returns the reason `it` starts no token, naming the word to write for a sign other languages use.
  fn describe_refusal(it: char) -> String {
    match it {
      '=' => String::from("'=' compares nothing: write '=='"),
      '!' => String::from("'!' is no part of a condition: write 'not'"),
      '&' | '+' => format!("'{it}' is no part of a condition: write 'and'"),
      '|' => String::from("'|' is no part of a condition: write 'or'"),
      _ => format!("'{it}' is no part of a condition"),
    }
  }
}
