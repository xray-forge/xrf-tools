//! The checks of the state's digests with their fields: one pinned, and those of two runs of one game.

use xrf_game_loop::LoopStepper;

use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_state::GameState;

/// Returns the fields block a pin keeps of `digests`: a line a field, its path and value in eight hexadecimal digits,
/// in the order the state writes them.
fn format_fields(digests: &GameStateDigests) -> String {
  digests
    .list_fields()
    .iter()
    .map(|path| format!("{path} {:08x}\n", digests.get_value(path).unwrap_or(0)))
    .collect()
}

/// Checks `digests` against the pin `name`: its root digest `root`, the authority recordings follow, and its fields
/// block `fields` ([`format_fields`]), which tells a moved root where it moved. Either failing, the failure lists the
/// fields moved and prints the block to paste.
pub fn assert_pinned(digests: &GameStateDigests, name: &str, root: &str, fields: &str) {
  let block: String = format_fields(digests);
  let pinned: Vec<(&str, &str)> = fields.lines().filter_map(|line| line.trim().split_once(' ')).collect();
  let current: Vec<(&str, &str)> = block.lines().filter_map(|line| line.split_once(' ')).collect();
  let moved: Vec<&str> = current
    .iter()
    .filter(|field| !pinned.contains(field))
    .map(|(path, _)| *path)
    .chain(
      pinned
        .iter()
        .filter(|(path, _)| !current.iter().any(|(current, _)| current == path))
        .map(|(path, _)| *path),
    )
    .collect();
  let whole: String = digests.whole.to_string();

  assert!(
    whole == root,
    "the state's digest {whole} is not `{name}`'s {root}, so recordings made before no longer match: record again the \
     replays kept to check the game against, then set the new digest in `{name}` and this block in `{name}_FIELDS`; \
     the fields moved: {}\n{block}",
    moved.join(", ")
  );
  assert!(
    moved.is_empty(),
    "the state's digest holds as `{name}`, but its fields moved: {}; set this block in `{name}_FIELDS`\n{block}",
    moved.join(", ")
  );
}

/// Returns the digests of `stepper`'s state when it stands at a tick of the digests' interval.
pub fn take_digests(stepper: &LoopStepper<GameState>) -> Option<GameStateDigests> {
  let tick: u64 = stepper.get_time().tick;

  tick
    .is_multiple_of(GameStateDigest::INTERVAL)
    .then(|| GameStateDigests::of(tick, stepper.get_state()))
}

/// Checks that two runs of one game over `ticks` ticks took a digest each interval ([`take_digests`]) and met digest
/// for digest; where they part, the failure lists the fields that moved.
pub fn assert_same_digests(first: &[GameStateDigests], second: &[GameStateDigests], ticks: u64) {
  assert_eq!(first.len() as u64, ticks / GameStateDigest::INTERVAL);
  assert_eq!(first.len(), second.len());

  for (index, (first, second)) in first.iter().zip(second).enumerate() {
    assert!(
      first.whole == second.whole,
      "the runs part by digest {index}, in fields {}",
      first.fields.find_differences(&second.fields).join(", ")
    );
  }
}
