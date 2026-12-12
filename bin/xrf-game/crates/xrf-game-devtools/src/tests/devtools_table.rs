use crate::panel::table::devtools_table::DevtoolsTable;
use crate::panel::table::devtools_table_column::DevtoolsTableColumn;

#[test]
fn lines_text_up_on_the_left_and_numbers_on_the_right_as_each_column_declares() {
  let mut table: DevtoolsTable = DevtoolsTable::new(vec![
    DevtoolsTableColumn::text("pass"),
    DevtoolsTableColumn::number("gpu ms"),
  ]);

  table.push(vec![String::from("gbuffer"), String::from("12.50")]);
  table.push(vec![String::from("sky"), String::from("0.25")]);
  table.push(vec![String::from("bloom"), String::from("-")]);

  assert_eq!(
    table.format_lines(),
    [
      "pass     gpu ms",
      "gbuffer   12.50",
      "sky        0.25",
      "bloom         -"
    ]
  );
}

#[test]
fn keeps_a_text_column_of_digits_on_the_left_and_a_number_column_of_words_on_the_right() {
  let mut table: DevtoolsTable = DevtoolsTable::new(vec![
    DevtoolsTableColumn::text("id"),
    DevtoolsTableColumn::text("section"),
    DevtoolsTableColumn::number("count"),
  ]);

  table.push(vec![String::from("7"), String::from("stalker"), String::from("1")]);
  table.push(vec![String::from("1024"), String::from("bandit"), String::from("none")]);

  assert_eq!(
    table.format_lines(),
    ["id    section  count", "7     stalker      1", "1024  bandit    none"]
  );
  assert!(!table.is_empty());
  assert!(DevtoolsTable::new(vec![DevtoolsTableColumn::text("phase")]).is_empty());
}
