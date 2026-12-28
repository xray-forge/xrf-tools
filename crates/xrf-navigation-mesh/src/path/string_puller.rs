use xrf_math::glam::Vec2;

use crate::path::leg_opening::LegOpening;

/// Pulls a string tight through openings (the funnel algorithm, Detour `findStraightPath`).
pub(crate) struct StringPuller;

impl StringPuller {
  /// Metres off a line that count as on it.
  const SLACK: f32 = 1e-3;

  /// Returns the places where the string from `start` through `openings` turns, each with the polygon behind its
  /// opening. The last opening is the string's end and no turn.
  pub(crate) fn pull(start: Vec2, openings: &[LegOpening]) -> Vec<LegOpening> {
    let mut turns: Vec<LegOpening> = Vec::new();
    let mut apex: Vec2 = start;
    let mut next: usize = 0;

    while next < openings.len() {
      let Some(turn) = Self::find_turn(apex, &openings[next..]) else {
        break;
      };
      let place: Vec2 = turn.place;

      // A string that starts on a corner does not turn there.
      if place != apex {
        turns.push(LegOpening::at(place, openings[next + turn.opening].polygon));
      }

      apex = place;
      next += turn.opening + 1;
    }

    turns
  }

  /// Finds the first place the string from `apex` turns at, or `None` when it leads straight to the end.
  fn find_turn(apex: Vec2, openings: &[LegOpening]) -> Option<StringTurn> {
    let mut left: StringTurn = StringTurn {
      place: apex,
      opening: 0,
    };
    let mut right: StringTurn = left;

    for (opening, ends) in openings.iter().enumerate() {
      // The string stands in this opening, so nothing holds it yet. A way may go right round such a place.
      if opening == 0 || ends.is_at(apex) {
        left = StringTurn {
          place: ends.left,
          opening,
        };
        right = StringTurn {
          place: ends.right,
          opening,
        };
        continue;
      }

      let is_right_of = |end: Vec2, line: Vec2| (line - apex).perp_dot(end - apex) < 0.0;
      let is_behind = |end: Vec2, line: Vec2| Self::is_opposite(end - apex, line - apex);

      if !is_right_of(ends.right, right.place) || is_behind(ends.right, right.place) {
        if right.place != apex && is_right_of(left.place, ends.right) {
          return Some(left);
        }

        right = StringTurn {
          place: ends.right,
          opening,
        };
      }

      if !is_right_of(left.place, ends.left) || is_behind(ends.left, left.place) {
        if left.place != apex && is_right_of(ends.left, right.place) {
          return Some(right);
        }

        left = StringTurn {
          place: ends.left,
          opening,
        };
      }
    }

    None
  }

  /// Returns whether two ways lead opposite ways from one place.
  ///
  /// An end swings so far only from an opening the string stands in, always toward the other end, though by its side
  /// alone that is left to rounding.
  fn is_opposite(first: Vec2, second: Vec2) -> bool {
    first.dot(second) < 0.0 && first.perp_dot(second).abs() <= Self::SLACK * first.length().max(second.length())
  }
}

/// End of an opening a string is held by.
#[derive(Clone, Copy, Debug)]
struct StringTurn {
  place: Vec2,
  opening: usize,
}
