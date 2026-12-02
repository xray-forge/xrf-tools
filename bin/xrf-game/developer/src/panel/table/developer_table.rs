use crate::panel::table::developer_table_column::DeveloperTableColumn;

/// Panel table drawn as a monospace grid: columns, each flagged numeric or not, and rows of text cells.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DeveloperTable {
  columns: Vec<DeveloperTableColumn>,
  rows: Vec<Vec<String>>,
}

impl DeveloperTable {
  /// Spaces between columns.
  const GAP: usize = 2;

  /// Creates an empty table with `columns`.
  pub fn new(columns: Vec<DeveloperTableColumn>) -> Self {
    Self {
      columns,
      rows: Vec::new(),
    }
  }

  pub fn get_columns(&self) -> &[DeveloperTableColumn] {
    &self.columns
  }

  /// Returns the rows in push order, one cell per column.
  pub fn get_rows(&self) -> &[Vec<String>] {
    &self.rows
  }

  /// Appends a row of `cells`, one per column.
  pub fn push(&mut self, cells: Vec<String>) {
    self.rows.push(cells);
  }

  pub fn is_empty(&self) -> bool {
    self.rows.is_empty()
  }

  /// Formats the header and rows as lines with columns padded to their widest cell, text left-aligned and numbers
  /// right-aligned in a monospace font.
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

  /// Formats `cells` as one line, each padded to its column width and side.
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
