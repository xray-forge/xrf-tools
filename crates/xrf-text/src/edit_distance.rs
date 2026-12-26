/// Edit distance between two words, for suggesting the name a misspelt one meant.
pub struct EditDistance;

impl EditDistance {
  /// Longest name that allows one edit for a typo; longer names allow two.
  const SHORT_NAME: usize = 4;

  /// Returns the optimal string alignment distance between `left` and `right`: Levenshtein's edits, with a swap of two
  /// neighbouring characters counted as one, so `giev` is one edit from `give`.
  pub fn measure(left: &str, right: &str) -> usize {
    let left: Vec<char> = left.chars().collect();
    let right: Vec<char> = right.chars().collect();
    // Rows of the left word's characters two back, for a swap, and one back, then the row being filled.
    let mut before: Vec<usize> = vec![0; right.len() + 1];
    let mut last: Vec<usize> = (0..=right.len()).collect();
    let mut row: Vec<usize> = vec![0; right.len() + 1];

    for (index, left_character) in left.iter().enumerate() {
      row[0] = index + 1;

      for (column, right_character) in right.iter().enumerate() {
        let replaced: usize = last[column] + usize::from(left_character != right_character);
        let edited: usize = replaced.min(last[column + 1] + 1).min(row[column] + 1);
        let is_swapped: bool =
          index > 0 && column > 0 && *left_character == right[column - 1] && left[index - 1] == *right_character;

        row[column + 1] = if is_swapped {
          edited.min(before[column - 1] + 1)
        } else {
          edited
        };
      }

      std::mem::swap(&mut before, &mut last);
      std::mem::swap(&mut last, &mut row);
    }

    last[right.len()]
  }

  /// Returns the one of `names` that `typed` most likely misspells, the first of those equally near.
  ///
  /// Returns `None` when none is within one edit, for a name of four letters or fewer, or two for a longer one.
  pub fn find_closest<'a>(typed: &str, names: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    names
      .into_iter()
      .map(|name| (name, Self::measure(typed, name)))
      .filter(|(name, distance)| {
        let reach: usize = if name.chars().count() <= Self::SHORT_NAME { 1 } else { 2 };

        *distance <= reach
      })
      .min_by_key(|(_, distance)| *distance)
      .map(|(name, _)| name)
  }
}

#[cfg(test)]
mod tests {
  use crate::edit_distance::EditDistance;

  #[test]
  fn counts_a_swap_of_neighbours_as_one_edit() {
    assert_eq!(EditDistance::measure("giev", "give"), 1);
    assert_eq!(EditDistance::measure("", "give"), 4);
    assert_eq!(EditDistance::measure("give", "give"), 0);
  }

  #[test]
  fn finds_the_name_a_typo_meant_and_none_for_another_word() {
    let names: [&str; 3] = ["rate", "modes", "distance"];

    assert_eq!(EditDistance::find_closest("rat", names), Some("rate"));
    assert_eq!(EditDistance::find_closest("dsitanse", names), Some("distance"));
    assert_eq!(EditDistance::find_closest("rt", names), None);
    assert_eq!(EditDistance::find_closest("colour", names), None);
  }
}
