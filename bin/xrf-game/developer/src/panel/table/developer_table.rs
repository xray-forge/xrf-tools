use crate::panel::table::developer_table_column::DeveloperTableColumn;

/// A table a panel shows as a monospace grid: its columns, each saying whether it holds numbers, then rows of text, a
/// cell for each column.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DeveloperTable {
  columns: Vec<DeveloperTableColumn>,
  rows: Vec<Vec<String>>,
}

impl DeveloperTable {
  /// How many spaces stand between two columns.
  const GAP: usize = 2;

  /// A table with no rows under `columns`.
  pub fn new(columns: Vec<DeveloperTableColumn>) -> Self {
    Self {
      columns,
      rows: Vec::new(),
    }
  }

  pub fn get_columns(&self) -> &[DeveloperTableColumn] {
    &self.columns
  }

  /// Its rows, in the order pushed, a cell for each column.
  pub fn get_rows(&self) -> &[Vec<String>] {
    &self.rows
  }

  /// Adds a row of `cells` at the bottom, a cell for each column.
  pub fn push(&mut self, cells: Vec<String>) {
    self.rows.push(cells);
  }

  pub fn is_empty(&self) -> bool {
    self.rows.is_empty()
  }

  /// The header and each row a line of text, every column as wide as its widest cell, so in a monospace font text
  /// lines up on the left and numbers on the right, as each column declares.
  pub fn format_lines(&self) -> Vec<String> {
    let header: Vec<String> = self
      .columns
      .iter()
      .map(|column| String::from(column.get_name()))
      .collect();
    let widths: Vec<usize> = (0..self.columns.len())
      .map(|column| {
        std::iter::once(&header)
          .chain(&self.rows)
          .filter_map(|cells| cells.get(column))
          .map(|cell| cell.chars().count())
          .max()
          .unwrap_or(0)
      })
      .collect();

    std::iter::once(&header)
      .chain(&self.rows)
      .map(|cells| self.format_line(cells, &widths))
      .collect()
  }

  /// `cells` as one line, each in its column's width and on its column's side.
  fn format_line(&self, cells: &[String], widths: &[usize]) -> String {
    let gap: String = " ".repeat(Self::GAP);

    cells
      .iter()
      .zip(widths.iter().zip(&self.columns))
      .map(|(cell, (width, column))| {
        if column.is_number() {
          format!("{cell:>width$}")
        } else {
          format!("{cell:<width$}")
        }
      })
      .collect::<Vec<String>>()
      .join(&gap)
      .trim_end()
      .to_owned()
  }
}
