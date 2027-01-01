use crate::scene::static_scene::draw::slot::static_row::StaticRow;

fn unpack(word: u32) -> [u32; 3] {
  [word & 15, (word >> 4) & 15, (word >> 8) & 0xFFFF]
}

// Zaton's helicopter wreck is a progressive mesh of 1421 slide windows, more than eight bits count.
#[test]
fn static_row_counts_a_mesh_of_many_windows() {
  assert_eq!(unpack(StaticRow::pack_band(3, 4, 1421)), [3, 4, 1421]);
}

#[test]
fn static_row_grades_a_mesh_of_more_windows_than_a_band_word_counts_as_its_most() {
  assert_eq!(
    unpack(StaticRow::pack_band(1, 4, 100_000)),
    [1, 4, StaticRow::MAX_WINDOWS]
  );
}
