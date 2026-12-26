//! Field text read as the engine reads it: the comments and quotes of `CInifile::Load`, `r_bool` and `r_float`.

use memchr::memchr2;
use xrf_error::XrfError;

use crate::syntax::ltx_syntax::LTX_SYMBOL_COMMENT;

/// Words `CInifile::r_bool` reads as true, in any case; anything else is false.
const TRUE_WORDS: [&str; 4] = ["on", "yes", "true", "1"];

/// Returns the part of `line` that `CInifile::Load` keeps: the text before the first `;`, or before the first `/` when
/// a second follows it, unless that cut falls between the line's first two quotes.
///
/// Only the first `/` counts, so `a/b // c` keeps its `// c`, as in the engine.
pub(crate) fn strip_engine_comment(line: &str) -> &str {
  let bytes: &[u8] = line.as_bytes();

  // Past a lone `/`, only a `;` can start the comment, since no later `/` counts.
  let Some(first) = memchr2(b';', b'/', bytes) else {
    return line;
  };
  let start: usize = if bytes[first] == b';' || bytes.get(first + 1) == Some(&b'/') {
    first
  } else {
    match line[first + 1..].find(LTX_SYMBOL_COMMENT) {
      Some(semicolon) => first + 1 + semicolon,
      None => return line,
    }
  };
  let is_quoted: bool = line[..start]
    .find('"')
    .is_some_and(|open| line[open + 1..].find('"').is_some_and(|close| open + 1 + close > start));

  if is_quoted { line } else { &line[..start] }
}

/// Returns the reason `value` would not read back as itself from a field, or `None` when it would.
///
/// Padding is trimmed, a line break starts a new statement, and a comment is cut as [`strip_engine_comment`] cuts it.
/// An open quote matters only in a section, where `CInifile::Load` reads the following lines into the value; before the
/// first header it reads as one line.
pub(crate) fn find_value_change(value: &str, is_in_section: bool) -> Option<&'static str> {
  if value.starts_with(char::is_whitespace) || value.ends_with(char::is_whitespace) {
    return Some("has padding the reader trims");
  }

  let bytes: &[u8] = value.as_bytes();

  // Nearly every value has none of these, and this scan vectorizes.
  if !bytes
    .iter()
    .any(|&byte| matches!(byte, b'\r' | b'\n' | b';' | b'/' | b'"'))
  {
    return None;
  }

  let mut semicolon: Option<usize> = None;
  let mut slash: Option<usize> = None;
  let mut quotes: [Option<usize>; 2] = [None, None];
  let mut quote_count: usize = 0;

  for (index, &byte) in bytes.iter().enumerate() {
    match byte {
      b'\r' | b'\n' => return Some("breaks the line, and the reader reads what follows as further statements"),
      b';' if semicolon.is_none() => semicolon = Some(index),
      b'/' if slash.is_none() => slash = Some(index),
      b'"' => {
        if let Some(quote) = quotes.get_mut(quote_count) {
          *quote = Some(index);
        }

        quote_count += 1;
      }
      _ => {}
    }
  }

  // Only the first `/` counts, and only with a second straight after it.
  let slashes: Option<usize> = slash.filter(|&slash| bytes.get(slash + 1) == Some(&b'/'));

  if let Some(start) = semicolon.into_iter().chain(slashes).min() {
    let is_quoted: bool = matches!(quotes, [Some(open), Some(close)] if open < start && close > start);

    if !is_quoted {
      return Some("holds a comment the reader cuts");
    }
  }

  if is_in_section && quote_count % 2 == 1 {
    Some("leaves a quote open, which no reader takes back")
  } else {
    None
  }
}

/// Returns the error for a value [`find_value_change`] finds changing.
pub(crate) fn new_value_change_error(section: &str, key: &str, change: &str) -> XrfError {
  XrfError::invalid(format!("Value of '{key}' in section '{section}' {change}"))
}

/// Returns whether `value` reads back as itself from a field: it has no padding, line break, comment or open quote.
pub fn is_value_kept(value: &str) -> bool {
  find_value_change(value, true).is_none()
}

/// Reads `value` as `CInifile::r_bool` does: true for one of the true words, trimmed and in any case.
pub fn read_engine_bool(value: &str) -> bool {
  let value: &str = value.trim();

  TRUE_WORDS.iter().any(|it| value.eq_ignore_ascii_case(it))
}

/// Reads `value` as `CInifile::r_float` does through `atof`: the longest leading decimal number, exponent included, or
/// zero.
pub fn read_engine_float(value: &str) -> f32 {
  scan_engine_float(value).map_or(0.0, |(number, _)| number)
}

/// Reads a number as `strtod` does for `atof` and the `%f` of `sscanf`: leading whitespace, then the longest decimal
/// number, sign and exponent included.
///
/// Returns the number and the bytes it took, whitespace included, or `None` when the text does not start with a number,
/// which `atof` reads as zero and `sscanf` stops at.
pub fn scan_engine_float(value: &str) -> Option<(f32, usize)> {
  let text: &str = value.trim_start();
  let skipped: usize = value.len() - text.len();
  let bytes: &[u8] = text.as_bytes();
  let digits = |from: usize| -> usize { bytes[from..].iter().take_while(|it| it.is_ascii_digit()).count() };
  let mut end: usize = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
  let whole: usize = digits(end);

  end += whole;

  let fraction: usize = if bytes.get(end) == Some(&b'.') {
    digits(end + 1)
  } else {
    0
  };

  if whole + fraction == 0 {
    return None;
  }

  if bytes.get(end) == Some(&b'.') {
    end += 1 + fraction;
  }

  // An exponent counts only with a digit after it, as in `strtod`.
  if matches!(bytes.get(end), Some(b'e' | b'E')) {
    let sign: usize = usize::from(matches!(bytes.get(end + 1), Some(b'+' | b'-')));
    let exponent: usize = digits(end + 1 + sign);

    if exponent > 0 {
      end += 1 + sign + exponent;
    }
  }

  Some((text[..end].parse().unwrap_or(0.0), skipped + end))
}

/// Reads up to `most` floats as `sscanf(value, "%f,%f,...")` does for `r_fvector2`, `r_fvector3` and `r_fvector4`.
///
/// Each number must be followed straight by a comma for the next to be read. Returns fewer than `most` components when
/// the scan stops early; the engine keeps the rest at zero.
///
/// `CInifile::Load` drops space outside quotes first, so the engine joins `1 2` into `12`. This reads `1` and stops,
/// and the scheme check refuses such a value.
pub fn read_engine_floats(value: &str, most: usize) -> Vec<f32> {
  let mut components: Vec<f32> = Vec::with_capacity(most);

  for item in value.split(',').take(most).map(str::trim) {
    let Some((number, used)) = scan_engine_float(item) else {
      break;
    };

    components.push(number);

    if used != item.len() {
      break;
    }
  }

  components
}

#[cfg(test)]
mod tests {
  use crate::syntax::{is_value_kept, read_engine_bool, read_engine_float, read_engine_floats};

  #[test]
  fn tells_a_value_that_reads_back_as_written() {
    assert!(is_value_kept("wp00|a={+gar_conc_camp_arbaiten_3}probe_way"));
    assert!(is_value_kept("\"a;b\""));
    assert!(!is_value_kept("wp00 "), "trimmed");
    assert!(!is_value_kept("a ; b"), "cut at the comment");
    assert!(!is_value_kept("a // b"), "cut at the comment");
    assert!(is_value_kept("\"a\""));
    assert!(!is_value_kept("\"a"), "a quote left open");
    assert!(!is_value_kept("\"a\" \"b"), "a quote left open after a closed pair");
    assert!(!is_value_kept("a\nb"), "a line break");
  }

  #[test]
  fn reads_a_flag_as_r_bool_does() {
    assert!(read_engine_bool("On"));
    assert!(read_engine_bool(" 1 "));
    assert!(!read_engine_bool("no"));
    assert!(!read_engine_bool("truer"));
  }

  #[test]
  fn reads_a_number_as_atof_does() {
    assert_eq!(read_engine_float("2.5"), 2.5);
    assert_eq!(read_engine_float(" -0.25 ; a comment the reader kept"), -0.25);
    assert_eq!(read_engine_float("1e2x"), 100.0);
    assert_eq!(read_engine_float("3e"), 3.0);
    assert_eq!(read_engine_float("3."), 3.0);
    assert_eq!(read_engine_float(".5"), 0.5);
    assert_eq!(read_engine_float("-."), 0.0);
    assert_eq!(read_engine_float("abc"), 0.0);
  }

  #[test]
  fn reads_a_vector_as_sscanf_does() {
    assert_eq!(read_engine_floats("0.1, 0.2, 0.3", 3), vec![0.1, 0.2, 0.3]);
    assert_eq!(read_engine_floats("1,2,3,4,5", 3), vec![1.0, 2.0, 3.0]);
    assert_eq!(read_engine_floats("1, 2", 3), vec![1.0, 2.0]);
    // The engine drops space outside quotes at load, so space by a comma never reaches the scan.
    assert_eq!(read_engine_floats(" 1 , 2 ", 2), vec![1.0, 2.0]);
    assert_eq!(read_engine_floats("1.5abc,2", 2), vec![1.5]);
    assert_eq!(read_engine_floats("1,x,3", 3), vec![1.0]);
    assert!(read_engine_floats("", 3).is_empty());
  }
}
