use xrf_game_objects::EntityName;

use crate::time_to_kill::time_to_kill_table::TimeToKillTable;

/// Text of the table.
impl TimeToKillTable {
  /// Describes the rows as text: a heading for each set of gear, then a line for each gun and round, with the shots and
  /// seconds for each zone.
  pub fn describe(&self) -> String {
    let mut lines: Vec<String> = Vec::new();

    for rows in self.rows.chunk_by(|first, second| first.worn == second.worn) {
      let worn: String = if rows[0].worn.is_empty() {
        String::from("nothing")
      } else {
        rows[0]
          .worn
          .iter()
          .map(EntityName::as_str)
          .collect::<Vec<_>>()
          .join(", ")
      };
      let clothes: String = self
        .visual
        .as_ref()
        .map(|visual| format!(" as {visual}"))
        .unwrap_or_default();
      let mut cells: Vec<Vec<String>> = vec![
        ["weapon", "ammo", "power", "piercing"]
          .into_iter()
          .map(String::from)
          .chain(
            rows[0]
              .zones
              .iter()
              .map(|zone| zone.zone.clone().unwrap_or_else(|| String::from("body"))),
          )
          .collect(),
      ];

      cells.extend(rows.iter().map(|row| {
        let power: String = if row.pellets > 1 {
          format!("{}x{:.3}", row.pellets, row.power)
        } else {
          format!("{:.3}", row.power)
        };

        [
          row.weapon.to_string(),
          row.ammo.to_string(),
          power,
          format!("{:.3}", row.armor_piercing),
        ]
        .into_iter()
        .chain(row.zones.iter().map(ToString::to_string))
        .collect()
      }));

      if !lines.is_empty() {
        lines.push(String::new());
      }

      lines.push(format!("{}{clothes}, wearing {worn}", self.target));
      lines.extend(Self::align(&cells));
    }

    lines.join("\n")
  }

  /// Returns a line for each row of `cells`, with every column as wide as its widest cell.
  fn align(cells: &[Vec<String>]) -> Vec<String> {
    let columns: usize = cells.first().map_or(0, Vec::len);
    let widths: Vec<usize> = (0..columns)
      .map(|column| cells.iter().map(|row| row[column].len()).max().unwrap_or(0))
      .collect();

    cells
      .iter()
      .map(|row| {
        let line: Vec<String> = row
          .iter()
          .zip(&widths)
          .map(|(cell, width)| format!("{cell:<width$}"))
          .collect();

        String::from(line.join("  ").trim_end())
      })
      .collect()
  }
}
