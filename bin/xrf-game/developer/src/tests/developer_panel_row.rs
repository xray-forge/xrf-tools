use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_panel_row::DeveloperPanelRow;

#[test]
fn docks_each_panel_opened_at_the_left_end_and_closes_up_behind_one_shut_or_floated() {
  use DeveloperPanelKind::{Alife, Graphics, Inspector, Weather};

  let mut row: DeveloperPanelRow = DeveloperPanelRow::default();

  row.follow(&[Weather]);
  row.follow(&[Alife, Weather]);
  row.follow(&[Graphics, Alife, Weather]);

  assert_eq!(row.get_docked(), [Weather, Alife, Graphics]);

  row.float(Alife);

  assert_eq!(row.get_docked(), [Weather, Graphics]);
  assert!(row.is_floating(Alife));

  // Shut, the floating one is let go; opened again, it docks at the left end, after one opened meanwhile.
  row.follow(&[Graphics, Weather]);
  row.follow(&[Graphics, Weather, Inspector]);
  row.follow(&[Graphics, Alife, Weather, Inspector]);

  assert!(!row.is_floating(Alife));
  assert_eq!(row.get_docked(), [Weather, Graphics, Inspector, Alife]);
}

#[test]
fn caps_only_the_panels_wider_than_an_equal_share_of_what_the_narrower_leave() {
  assert_eq!(DeveloperPanelRow::find_cap(&[300.0, 300.0], 1000.0), None);
  assert_eq!(DeveloperPanelRow::find_cap(&[600.0, 600.0], 1000.0), Some(500.0));
  assert_eq!(
    DeveloperPanelRow::find_cap(&[100.0, 700.0, 700.0], 1000.0),
    Some(450.0),
    "the narrow one keeps its 100, the two wide share the 900 left"
  );
}
