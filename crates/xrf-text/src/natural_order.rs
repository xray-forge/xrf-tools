use std::cmp::Ordering;

/// Compare two strings the way rustfmt orders identifiers under `style_edition = "2024"`.
///
/// Compares bytes, not characters: UTF-8 orders as the code points it spells, and `_` and the digits are single ASCII
/// bytes no multi-byte character contains, so the order is the one a character walk gives without decoding one.
pub fn natural_cmp(left: &str, right: &str) -> Ordering {
  let left: &[u8] = left.as_bytes();
  let right: &[u8] = right.as_bytes();
  let mut left_at: usize = 0;
  let mut right_at: usize = 0;

  loop {
    let (left_byte, right_byte): (u8, u8) = match (left.get(left_at), right.get(right_at)) {
      (None, None) => return Ordering::Equal,
      (None, Some(_)) => return Ordering::Less,
      (Some(_), None) => return Ordering::Greater,
      (Some(left_byte), Some(right_byte)) => (*left_byte, *right_byte),
    };

    if left_byte.is_ascii_digit() && right_byte.is_ascii_digit() {
      let left_end: usize = digit_run_end(left, left_at);
      let right_end: usize = digit_run_end(right, right_at);

      match compare_digit_runs(&left[left_at..left_end], &right[right_at..right_end]) {
        Ordering::Equal => {
          left_at = left_end;
          right_at = right_end;
        }
        ordering => return ordering,
      }

      continue;
    }

    match compare_bytes(left_byte, right_byte) {
      Ordering::Equal => {
        left_at += 1;
        right_at += 1;
      }
      ordering => return ordering,
    }
  }
}

/// Where the run of digits starting at `at` ends.
fn digit_run_end(value: &[u8], at: usize) -> usize {
  at + value[at..]
    .iter()
    .position(|byte| !byte.is_ascii_digit())
    .unwrap_or(value.len() - at)
}

/// Compare two runs of digits as the numbers they spell.
///
/// Leading zeros are stripped before the comparison rather than parsed away, so an id carrying a number longer than any
/// integer type still orders correctly instead of saturating or refusing.
fn compare_digit_runs(left: &[u8], right: &[u8]) -> Ordering {
  let left_digits: &[u8] = trim_leading_zeros(left);
  let right_digits: &[u8] = trim_leading_zeros(right);

  left_digits
    .len()
    .cmp(&right_digits.len())
    .then_with(|| left_digits.cmp(right_digits))
    // Numerically equal and spelled differently: the longer run first. Two equal-length runs of the same value are the
    // same bytes, so this leaves nothing undecided.
    .then_with(|| right.len().cmp(&left.len()))
}

fn trim_leading_zeros(digits: &[u8]) -> &[u8] {
  let zeros: usize = digits.iter().take_while(|byte| **byte == b'0').count();

  &digits[zeros..]
}

/// Compare two bytes, with `_` ahead of everything else.
fn compare_bytes(left: u8, right: u8) -> Ordering {
  match (left == b'_', right == b'_') {
    (true, true) => Ordering::Equal,
    (true, false) => Ordering::Less,
    (false, true) => Ordering::Greater,
    (false, false) => left.cmp(&right),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn sorted(values: &[&str]) -> Vec<String> {
    let mut values: Vec<String> = values.iter().map(|value| String::from(*value)).collect();

    values.sort_by(|left, right| natural_cmp(left, right));
    values
  }

  #[test]
  fn orders_a_number_as_a_number() {
    assert_eq!(sorted(&["item10", "item2", "item1"]), ["item1", "item2", "item10"]);
  }

  #[test]
  fn matches_what_rustfmt_emits_for_a_mixed_list() {
    // Pinned against `rustfmt --edition 2024` over the same identifiers, so a change here is an intentional divergence
    // from the ordering the workspace's own Rust sources are formatted with.
    assert_eq!(
      sorted(&[
        "Aa", "Ba", "_a", "_b", "aa", "ba", "a_b", "ab", "a1", "a01", "a001", "a2", "a10", "x1y2", "x1y10", "Zz", "zZ"
      ]),
      [
        "_a", "_b", "Aa", "Ba", "Zz", "a_b", "a001", "a01", "a1", "a2", "a10", "aa", "ab", "ba", "x1y2", "x1y10", "zZ"
      ]
    );
  }

  #[test]
  fn an_underscore_precedes_digits_uppercase_and_lowercase() {
    assert_eq!(sorted(&["bAc", "b1c", "b_c"]), ["b_c", "b1c", "bAc"]);
  }

  #[test]
  fn a_longer_spelling_of_one_number_sorts_first() {
    assert_eq!(sorted(&["a0", "a000", "a00"]), ["a000", "a00", "a0"]);
    assert_eq!(sorted(&["a1", "a001", "a01"]), ["a001", "a01", "a1"]);
  }

  #[test]
  fn a_digit_meeting_a_non_digit_falls_through_to_the_character_rule() {
    // Chunked as `a_b` against `a` these would compare as prefixes and come out the other way round.
    assert_eq!(sorted(&["a1", "a_b"]), ["a_b", "a1"]);
    assert_eq!(sorted(&["aa", "a1"]), ["a1", "aa"]);
  }

  #[test]
  fn orders_the_translation_ids_this_exists_for() {
    assert_eq!(
      sorted(&["st_thanks10", "st_thanks2", "st_thanks3"]),
      ["st_thanks2", "st_thanks3", "st_thanks10"]
    );
    assert_eq!(
      sorted(&["ammo-11.43x23-fmj", "ammo-5.45x39-ap"]),
      ["ammo-5.45x39-ap", "ammo-11.43x23-fmj"]
    );
    assert_eq!(
      sorted(&["jup_b10_ufo_searching_tips", "jup_b1_bar_door"]),
      ["jup_b1_bar_door", "jup_b10_ufo_searching_tips"]
    );
  }

  #[test]
  fn a_number_longer_than_any_integer_type_still_orders() {
    assert_eq!(
      sorted(&["a99999999999999999999999999", "a100000000000000000000000000"]),
      ["a99999999999999999999999999", "a100000000000000000000000000"]
    );
  }

  #[test]
  fn a_prefix_precedes_what_extends_it() {
    assert_eq!(sorted(&["ab", "a", "abc"]), ["a", "ab", "abc"]);
  }

  #[test]
  fn non_ascii_text_compares_without_panicking_on_a_char_boundary() {
    assert_eq!(sorted(&["ыb", "ыa"]), ["ыa", "ыb"]);
    assert_eq!(sorted(&["ы2", "ы10"]), ["ы2", "ы10"]);
  }

  #[test]
  fn multi_byte_characters_order_by_code_point() {
    // `ё` (U+0451) sorts after `я` (U+044F) by code point, and both after every ASCII letter and before `€` (U+20AC).
    assert_eq!(sorted(&["€", "ё", "я", "z", "_"]), ["_", "z", "я", "ё", "€"]);
    assert_eq!(sorted(&["aё1", "aя2", "a_"]), ["a_", "aя2", "aё1"]);
  }

  #[test]
  fn equal_strings_are_equal() {
    assert_eq!(natural_cmp("st_a", "st_a"), Ordering::Equal);
    assert_eq!(natural_cmp("", ""), Ordering::Equal);
  }
}
