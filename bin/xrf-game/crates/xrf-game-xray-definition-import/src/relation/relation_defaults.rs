use xrf_collections::BTreeSet;

use crate::relation::relation_matrix::RelationMatrix;

/// Fields `others` and `from_others` of each name of a [`RelationMatrix`], chosen so that few of its numbers are left
/// to write one by one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RelationDefaults {
  others: Vec<Option<i32>>,
  from_others: Vec<Option<i32>>,
}

impl RelationDefaults {
  /// Chooses the defaults of `matrix`: starting from none, it takes each that makes the definitions shorter, until none
  /// does.
  pub(crate) fn choose(matrix: &RelationMatrix) -> Self {
    let count: usize = matrix.get_names().len();
    let mut defaults: Self = Self {
      others: vec![None; count],
      from_others: vec![None; count],
    };

    while defaults.shorten(matrix) {}

    defaults
  }

  /// Returns the `others` of the name at `holder`.
  pub(crate) fn get_others(&self, holder: usize) -> Option<i32> {
    self.others[holder]
  }

  /// Returns the `from_others` of the name at `target`.
  pub(crate) fn get_from_others(&self, target: usize) -> Option<i32> {
    self.from_others[target]
  }

  /// Returns the number at which `holder` regards `target` where its `regards` does not say: the game's rule for
  /// definitions that derive from none.
  pub(crate) fn get_number(&self, holder: usize, target: usize) -> i32 {
    if holder == target {
      0
    } else {
      self.others[holder].or(self.from_others[target]).unwrap_or_default()
    }
  }

  /// Takes the best default of each name in turn, and returns whether any made the definitions shorter.
  fn shorten(&mut self, matrix: &RelationMatrix) -> bool {
    let count: usize = matrix.get_names().len();
    let mut is_shorter: bool = false;

    for holder in 0..count {
      let cells: Vec<(i32, i32)> = (0..count)
        .filter(|target| *target != holder)
        .map(|target| {
          (
            matrix.get_row(holder)[target],
            self.from_others[target].unwrap_or_default(),
          )
        })
        .collect();

      is_shorter |= Self::improve(&mut self.others[holder], &cells);
    }

    for target in 0..count {
      // Who has `others` never asks for the target's `from_others`.
      let cells: Vec<(i32, i32)> = (0..count)
        .filter(|holder| *holder != target && self.others[*holder].is_none())
        .map(|holder| (matrix.get_row(holder)[target], 0))
        .collect();

      is_shorter |= Self::improve(&mut self.from_others[target], &cells);
    }

    is_shorter
  }

  /// Sets `default` to the one that leaves the fewest lines, if it leaves fewer than now, and returns whether it did.
  ///
  /// Each of `cells` is a number the default applies to, with what the number would be without the default.
  fn improve(default: &mut Option<i32>, cells: &[(i32, i32)]) -> bool {
    let count_lines = |default: Option<i32>| -> usize {
      usize::from(default.is_some())
        + cells
          .iter()
          .filter(|(number, otherwise)| *number != default.unwrap_or(*otherwise))
          .count()
    };
    let numbers: BTreeSet<i32> = cells.iter().map(|(number, _)| *number).collect();
    let best: Option<i32> = std::iter::once(None)
      .chain(numbers.into_iter().map(Some))
      .min_by_key(|default| count_lines(*default))
      .flatten();
    let is_shorter: bool = count_lines(best) < count_lines(*default);

    if is_shorter {
      *default = best;
    }

    is_shorter
  }
}
