use xrf_ltx::Ltx;
use xrf_math::Rect;

use crate::icon::ItemIconSheet;

fn read(text: &str) -> Option<u32> {
  ItemIconSheet::read(&Ltx::read_from_str(text).expect("the test config reads"))
    .ok()
    .map(|sheet| sheet.cell_size)
}

#[test]
fn has_fifty_pixels_a_cell_unless_the_tree_says_otherwise() {
  assert_eq!(read("[inventory]\nmax_weight = 50\n"), Some(50));
  assert_eq!(read("[actor]\nhealth = 1\n"), Some(50));
  assert_eq!(read("[inventory]\nicon_cell_size = 128\n"), Some(128));
}

#[test]
fn refuses_a_cell_of_no_whole_number_of_pixels() {
  for size in ["0", "-50", "12.5", "large"] {
    assert_eq!(read(&format!("[inventory]\nicon_cell_size = {size}\n")), None, "{size}");
  }
}

#[test]
fn spans_the_pixels_of_its_own_cells() {
  let cells: Rect<u32> = Rect::new(25, 4, 5, 2);

  assert_eq!(
    ItemIconSheet::default().get_pixels(&cells),
    Rect::new(1250, 200, 250, 100)
  );
  assert_eq!(
    ItemIconSheet { cell_size: 128 }.get_pixels(&cells),
    Rect::new(3200, 512, 640, 256)
  );
}
