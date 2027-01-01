use xrf_error::{XrfError, XrfResult};

use crate::value::{LtxValue, LtxValueField};

/// Recursive descent parser of one field's text into an [`LtxValue`].
pub(crate) struct LtxValueParser<'a> {
  text: &'a str,
  /// Byte offset of the next character.
  position: usize,
  /// Number of lists and records open at `position`.
  depth: usize,
}

impl<'a> LtxValueParser<'a> {
  /// Greatest number of lists and records inside one another, so a hostile file cannot exhaust the stack.
  pub(crate) const MAX_DEPTH: usize = 16;

  /// Marks that follow the brace of a condition list: `{+info -info =check !check ~50}`.
  const CONDLIST_MARKS: [char; 5] = ['+', '-', '=', '!', '~'];

  /// Characters that a field's name does not hold.
  const NAME_ENDS: [char; 9] = ['=', ',', '[', ']', '{', '}', '(', ')', '"'];

  pub(crate) const fn new(text: &'a str) -> Self {
    Self {
      text,
      position: 0,
      depth: 0,
    }
  }

  /// Parses the whole text as one value.
  pub(crate) fn parse_value(mut self) -> XrfResult<LtxValue> {
    self.skip_space();

    let value: LtxValue = match self.peek() {
      Some('[') => self.read_list()?,
      Some('{') => self.read_record()?,
      _ => return Ok(LtxValue::Text(String::from(self.text.trim()))),
    };

    self.skip_space();

    match self.get_rest() {
      "" => Ok(value),
      rest => Err(self.refuse(format!(
        "has '{rest}' after its closing bracket: a text that starts with a bracket or a brace takes quotes"
      ))),
    }
  }

  /// Parses the whole text as the items of a list written without brackets.
  pub(crate) fn parse_items(mut self) -> XrfResult<Vec<LtxValue>> {
    self.skip_space();

    if self.peek().is_none() {
      return Ok(Vec::new());
    }

    self.read_items(None)
  }

  /// Reads a list from its opening bracket.
  fn read_list(&mut self) -> XrfResult<LtxValue> {
    self.open()?;

    let items: Vec<LtxValue> = if self.peek() == Some(']') {
      self.advance();

      Vec::new()
    } else {
      self.read_items(Some(']'))?
    };

    self.depth -= 1;

    Ok(LtxValue::List(items))
  }

  /// Reads a record from its opening brace.
  fn read_record(&mut self) -> XrfResult<LtxValue> {
    self.open()?;

    if self.peek().is_some_and(|symbol| Self::CONDLIST_MARKS.contains(&symbol)) {
      return Err(self.refuse("is a condition list, not a record of fields"));
    }

    if self.peek() == Some('}') {
      return Err(self.refuse("holds no field: write '{ name = value }'"));
    }

    let mut fields: Vec<LtxValueField> = Vec::new();

    loop {
      fields.push(self.read_field()?);

      if self.read_separator(Some('}'))? {
        break;
      }
    }

    self.depth -= 1;

    Ok(LtxValue::Record(fields))
  }

  /// Reads items up to and including `end`, or to the end of the text for `None`.
  fn read_items(&mut self, end: Option<char>) -> XrfResult<Vec<LtxValue>> {
    let mut items: Vec<LtxValue> = Vec::new();

    loop {
      let item: LtxValue = self.read_nested()?;

      if item == LtxValue::Text(String::new()) {
        return Err(self.refuse_empty());
      }

      items.push(item);

      if self.read_separator(end)? {
        return Ok(items);
      }
    }
  }

  /// Reads a field of a record: `name = value`.
  fn read_field(&mut self) -> XrfResult<LtxValueField> {
    self.skip_space();

    let rest: &str = self.get_rest();
    let stop: usize = rest.find(Self::NAME_ENDS).unwrap_or(rest.len());
    let name: &str = rest[..stop].trim_end();

    match (name, rest[stop..].chars().next()) {
      ("", Some('=')) => return Err(self.refuse("has a '=' with no name before it")),
      (_, Some('=')) => {}
      ("", Some(',' | '}') | None) => return Err(self.refuse_empty()),
      ("", Some(symbol)) => return Err(self.refuse(format!("has a '{symbol}' where a field's name belongs"))),
      _ => {
        return Err(self.refuse(format!(
          "holds '{name}' with no '=': write 'name = value', and a list in square brackets, 'name = [one, two]'"
        )));
      }
    }

    self.position += stop + 1;

    Ok(LtxValueField {
      name: String::from(name),
      value: self.read_nested()?,
    })
  }

  /// Reads a value inside a list or a record.
  fn read_nested(&mut self) -> XrfResult<LtxValue> {
    self.skip_space();

    match self.peek() {
      Some('[') => self.read_list(),
      Some('{') => self.read_record(),
      _ => self.read_text().map(|text| LtxValue::Text(String::from(text))),
    }
  }

  /// Reads a text up to the comma or closing bracket that ends it. Quotes and parentheses keep commas in it.
  fn read_text(&mut self) -> XrfResult<&'a str> {
    let start: usize = self.position;
    let mut is_quoted: bool = false;
    let mut parentheses: usize = 0;

    while let Some(symbol) = self.peek() {
      match symbol {
        '"' => is_quoted = !is_quoted,
        _ if is_quoted => {}
        '(' => parentheses += 1,
        ')' if parentheses == 0 => return Err(self.refuse("has a ')' that closes nothing")),
        ')' => parentheses -= 1,
        '[' if parentheses > 0 => {
          return Err(self.refuse("has a '[' inside parentheses, where a list takes parentheses too: '(1, 2, 3)'"));
        }
        '[' | '{' => {
          return Err(self.refuse(format!("has a '{symbol}' inside a text, which takes quotes")));
        }
        ',' if parentheses == 0 => break,
        ']' | '}' => break,
        _ => {}
      }

      self.advance();
    }

    if is_quoted {
      Err(self.refuse("leaves a quote open"))
    } else if parentheses > 0 {
      Err(self.refuse("lacks a ')'"))
    } else {
      Ok(self.text[start..self.position].trim())
    }
  }

  /// Reads the comma before the next item, returning `false`, or `end`, returning `true`.
  fn read_separator(&mut self, end: Option<char>) -> XrfResult<bool> {
    self.skip_space();

    match self.peek() {
      Some(',') => {
        self.advance();

        Ok(false)
      }
      symbol if symbol == end => {
        self.advance();

        Ok(true)
      }
      Some(symbol @ (']' | '}')) => Err(self.refuse(format!("has a '{symbol}' that closes nothing"))),
      Some(symbol) => Err(self.refuse(format!("has '{symbol}' where a comma belongs"))),
      None => Err(self.refuse(format!(
        "lacks a '{}': a value is one whole line, and ';' or '//' in it starts a comment",
        end.unwrap_or_default()
      ))),
    }
  }

  /// Enters the list or record whose opening bracket is next.
  fn open(&mut self) -> XrfResult {
    if self.depth == Self::MAX_DEPTH {
      return Err(self.refuse(format!("nests more than {} lists and records", Self::MAX_DEPTH)));
    }

    self.depth += 1;
    self.advance();
    self.skip_space();

    Ok(())
  }

  fn get_rest(&self) -> &'a str {
    &self.text[self.position..]
  }

  fn peek(&self) -> Option<char> {
    self.get_rest().chars().next()
  }

  /// Moves past the next character, if any.
  fn advance(&mut self) {
    self.position += self.peek().map_or(0, char::len_utf8);
  }

  fn skip_space(&mut self) {
    let rest: &str = self.get_rest();

    self.position += rest.len() - rest.trim_start().len();
  }

  /// Returns the error of an item that is not there.
  fn refuse_empty(&self) -> XrfError {
    self.refuse("has a comma with nothing beside it")
  }

  /// Returns the error of the next character.
  fn refuse(&self, message: impl Into<String>) -> XrfError {
    XrfError::Syntax {
      line: 1,
      col: self.text[..self.position].chars().count() + 1,
      message: message.into(),
    }
  }
}
