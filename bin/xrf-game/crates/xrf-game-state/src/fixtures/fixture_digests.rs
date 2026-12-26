//! The check of the state's digest with its fields against a pin.

use crate::state::digest::game_state_digests::GameStateDigests;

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
