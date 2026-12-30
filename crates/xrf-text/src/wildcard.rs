/// Matching of a text against a mask such as `w_*.ltx`.
pub struct Wildcard;

impl Wildcard {
  /// Character of a mask that stands for any others, or for none.
  pub const ANY: char = '*';
  /// Character of a mask that stands for exactly one.
  pub const ONE: char = '?';

  /// Returns whether `mask` fits the whole of `text`. Case counts, and neither has to be valid UTF-8.
  pub fn matches(text: impl AsRef<[u8]>, mask: impl AsRef<[u8]>) -> bool {
    const ANY: u8 = Wildcard::ANY as u8;
    const ONE: u8 = Wildcard::ONE as u8;

    let (mut text, mut mask): (&[u8], &[u8]) = (text.as_ref(), mask.as_ref());
    // What was left of both at the last `*`: only that one may have to take more, so a match needs no recursion.
    let mut retry: Option<(&[u8], &[u8])> = None;

    while let Some((first, rest)) = text.split_first() {
      match mask.split_first() {
        Some((&ANY, after)) => {
          retry = Some((rest, after));
          mask = after;
        }
        Some((&ONE, after)) => {
          text = Self::skip_character_end(rest);
          mask = after;
        }
        Some((byte, after)) if byte == first => {
          text = rest;
          mask = after;
        }
        _ => {
          let Some((left, after)) = retry else {
            return false;
          };

          retry = left.split_first().map(|(_, rest)| (rest, after));
          text = left;
          mask = after;
        }
      }
    }

    mask.iter().all(|byte| *byte == ANY)
  }

  /// Returns `text` without the bytes at its start that continue a UTF-8 character.
  fn skip_character_end(text: &[u8]) -> &[u8] {
    let length: usize = text
      .iter()
      .take_while(|byte| **byte & 0b1100_0000 == 0b1000_0000)
      .count();

    &text[length..]
  }
}

#[cfg(test)]
mod tests {
  use crate::wildcard::Wildcard;

  #[test]
  fn an_asterisk_stands_for_any_characters_and_for_none() {
    assert!(Wildcard::matches("w_ak74.ltx", "w_*.ltx"));
    assert!(Wildcard::matches("w_.ltx", "w_*.ltx"));
    assert!(Wildcard::matches("ak_shot_1_shot_2_far", "*_shot_*_far"));
    assert!(Wildcard::matches("any", "**"));
    assert!(Wildcard::matches("", "*"));

    assert!(!Wildcard::matches("aw_ak74.ltx", "w_*.ltx"));
    assert!(!Wildcard::matches("w_ak74.ltx.bak", "w_*.ltx"));
    assert!(!Wildcard::matches("acb", "a*b*c"));
    // The start and the end share no characters.
    assert!(!Wildcard::matches("shot", "shot*ot"));
  }

  #[test]
  fn a_text_may_repeat_what_follows_an_asterisk() {
    assert!(Wildcard::matches("w_a.ltx.ltx", "w_*.ltx"));
    assert!(Wildcard::matches("a_b_b", "*_b"));
    assert!(Wildcard::matches("aaab", "*aab"));
  }

  #[test]
  fn a_question_mark_stands_for_one_character() {
    assert!(Wildcard::matches(".json", "*.js?n"));
    assert!(Wildcard::matches("звук", "зв?к"));
    assert!(Wildcard::matches("звук", "*??к"));

    assert!(!Wildcard::matches("звук", "????к"));
    assert!(!Wildcard::matches(".jsn", "*.js?n"));
    assert!(!Wildcard::matches("", "?"));
  }

  #[test]
  fn a_mask_without_wildcards_fits_the_same_text_alone() {
    assert!(Wildcard::matches("", ""));
    assert!(Wildcard::matches("shot", "shot"));
    assert!(!Wildcard::matches("Shot", "shot"));
    assert!(!Wildcard::matches("shot_1", "shot"));
  }

  #[test]
  fn a_text_does_not_have_to_be_unicode() {
    // 0xFF cannot appear in UTF-8.
    let name: &[u8] = b"section_\xffbroken.ltx";

    assert!(Wildcard::matches(name, "section_*.ltx"));
    assert!(Wildcard::matches(name, "section_?broken.ltx"));
    assert!(!Wildcard::matches(name, "section_*.xml"));
  }
}
