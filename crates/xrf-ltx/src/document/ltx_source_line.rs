/// Line of an LTX file as written. It refuses text that LTX passes over or reads otherwise than it looks, which a config
/// may hold, and a file of definitions or schemas may not.
#[derive(Clone, Copy, Debug)]
pub struct LtxSourceLine<'a>(pub &'a str);

impl LtxSourceLine<'_> {
  /// Checks that nothing but parents or a comment follows the bracket of a header.
  ///
  /// # Errors
  ///
  /// Returns the text that nothing reads, phrased with the header as its subject.
  pub fn check_header(self) -> Result<(), String> {
    let rest: &str = self.0.split_once(']').map_or("", |(_, rest)| rest);
    let text: &str = Self::find_comment(rest).map_or(rest, |start| &rest[..start]).trim();

    if text.is_empty() || text.starts_with(':') {
      Ok(())
    } else {
      Err(format!("'{text}' stands after the bracket, where nothing reads it"))
    }
  }

  /// Checks that a comment starts where a person sees one, given the `value` LTX read from the line.
  ///
  /// LTX looks for `//` only at the line's first `/`, so it reads `a/b // c` whole and cuts `https://a` short, and it
  /// looks for no comment once the first quotes hold one.
  ///
  /// # Errors
  ///
  /// Returns the way out, phrased with the line's field as its subject.
  pub fn check_comment(self, value: &str) -> Result<(), String> {
    let Some(start) = Self::find_comment(self.0) else {
      return Ok(());
    };
    let (text, comment) = self.0.split_at(start);
    let is_cut: bool = text.trim_end().ends_with(value.trim_end());

    if comment.starts_with("//") && !(is_cut && text.ends_with(char::is_whitespace)) {
      Err(String::from(
        "holds '//' outside quotes: write a comment after ';', or quote the text",
      ))
    } else if !is_cut {
      Err(String::from(
        "has a comment that is read as text, since the quotes before it hold ';' or '//': give the comment a line of \
         its own",
      ))
    } else {
      Ok(())
    }
  }

  /// Returns the start of the first `;` or `//` of `text` outside quotes.
  fn find_comment(text: &str) -> Option<usize> {
    let mut is_quoted: bool = false;

    // By bytes, as none of these characters is a part of another.
    text.as_bytes().iter().enumerate().find_map(|(index, byte)| {
      if *byte == b'"' {
        is_quoted = !is_quoted;
      }

      let is_start: bool = *byte == b';' || (*byte == b'/' && text.as_bytes().get(index + 1) == Some(&b'/'));

      (is_start && !is_quoted).then_some(index)
    })
  }
}
