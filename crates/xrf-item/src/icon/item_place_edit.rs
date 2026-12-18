use xrf_error::{XrfError, XrfResult};
use xrf_ltx::LtxResolution;
use xrf_ltx_project::LtxTreeEditor;
use xrf_math::Rect;

use crate::icon::{ItemIconSheet, ItemPlaceChange};

/// One coordinate of a place, as its field names it and a rectangle of cells holds it.
struct PlaceAxis {
  key: &'static str,
  read: fn(&Rect<u32>) -> u32,
}

/// A coordinate to write into one section's line.
struct PlaceLine<'a> {
  section: &'a str,
  value: u32,
}

/// A section laid on the sheet, and the sections a line given to it or found in it moves in turn.
struct PlacedSection<'a> {
  name: &'a str,
  cells: Rect<u32>,
  /// The sections giving it the coordinate, first the one asked: a line in any of them moves it.
  lineage: Vec<&'a str>,
}

/// Writing where items lie on the inventory sheet into the configs of their tree, `inv_grid_x` and `inv_grid_y` each on
/// its own.
///
/// A coordinate is written in the line it is read from where every section that line places moves with it to the same
/// place, so a family sharing a slot through a parent moves by one line; otherwise each moved item is given a line of
/// its own. A line that would carry along a section not moving is followed by one of that section's own, keeping it
/// where it lies.
pub struct ItemPlaceEdit<'a> {
  configs: &'a LtxResolution,
}

impl<'a> ItemPlaceEdit<'a> {
  const AXES: [PlaceAxis; 2] = [
    PlaceAxis {
      key: ItemIconSheet::COLUMN_FIELD,
      read: |cells| cells.x,
    },
    PlaceAxis {
      key: ItemIconSheet::ROW_FIELD,
      read: |cells| cells.y,
    },
  ];

  /// Writes into the files `configs` were resolved from, which have to say where each field comes from.
  pub fn new(configs: &'a LtxResolution) -> Self {
    Self { configs }
  }

  /// Has `editor` write every one of `changes`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the item when it lies on no slot, is moved twice or to cells of another size, or its
  /// configs no longer say what was read of them; and when the configs were read without saying where each field comes
  /// from, as the line to write would be a guess.
  pub fn apply(&self, editor: &mut LtxTreeEditor<'_>, changes: &[ItemPlaceChange]) -> XrfResult {
    if changes.is_empty() {
      return Ok(());
    }

    if self.configs.provenance.is_empty() {
      return Err(XrfError::invalid(
        "The configs were read without where each field comes from, so no line can be chosen to move an item by",
      ));
    }

    self.require_current(changes)?;

    for axis in &Self::AXES {
      for line in self.plan(axis, changes) {
        editor.set(line.section, axis.key, &line.value.to_string())?;
      }
    }

    Ok(())
  }

  /// Requires every change to name an item once, laid where it was read, keeping its size.
  fn require_current(&self, changes: &[ItemPlaceChange]) -> XrfResult {
    for (index, change) in changes.iter().enumerate() {
      let name: &str = &change.section;

      if changes[..index].iter().any(|it| it.section == change.section) {
        return Err(XrfError::invalid(format!(
          "'{name}' is to be laid in two places at once"
        )));
      }

      let cells: Rect<u32> = self
        .configs
        .ltx
        .section(name)
        .and_then(ItemIconSheet::read_cells)
        .ok_or_else(|| XrfError::not_found(format!("'{name}' lies on no slot of the sheet")))?;

      if cells != change.read {
        return Err(XrfError::invalid(format!(
          "Where '{name}' lies was changed in its configs since they were read"
        )));
      }

      if (change.place.width, change.place.height) != (cells.width, cells.height) {
        return Err(XrfError::invalid(format!(
          "'{name}' takes {}x{} cells, not {}x{}",
          cells.width, cells.height, change.place.width, change.place.height
        )));
      }
    }

    Ok(())
  }

  /// The lines to write for one coordinate: in the line read where every section it places moves alike, else in the
  /// moved sections' own; then a line of their own for those a written line would carry along.
  fn plan<'p>(&'p self, axis: &PlaceAxis, changes: &'p [ItemPlaceChange]) -> Vec<PlaceLine<'p>> {
    let moved: Vec<PlaceLine<'p>> = changes
      .iter()
      .filter(|change| (axis.read)(&change.place) != (axis.read)(&change.read))
      .map(|change| PlaceLine {
        section: &change.section,
        value: (axis.read)(&change.place),
      })
      .collect();

    if moved.is_empty() {
      return moved;
    }

    let placed: Vec<PlacedSection<'p>> = self.list_placed(axis);
    let target = |name: &str| moved.iter().find(|line| line.section == name).map(|line| line.value);
    let mut lines: Vec<PlaceLine<'p>> = Vec::new();

    for line in &moved {
      let Some(section) = placed.iter().find(|it| it.name == line.section) else {
        continue;
      };
      let writer: &'p str = section.lineage.last().copied().unwrap_or(section.name);
      let is_shared_alike: bool = placed
        .iter()
        .filter(|it| it.lineage.contains(&writer))
        .all(|it| target(it.name) == Some(line.value));
      let written: &'p str = if is_shared_alike { writer } else { line.section };

      if !lines.iter().any(|it| it.section == written) {
        lines.push(PlaceLine {
          section: written,
          value: line.value,
        });
      }
    }

    // A line of its own stops a section being carried along, and may carry along those below it in turn.
    while let Some(carried) = placed.iter().find(|it| {
      target(it.name).is_none()
        && Self::find_written(&lines, &it.lineage).is_some_and(|value| value != (axis.read)(&it.cells))
    }) {
      lines.push(PlaceLine {
        section: carried.name,
        value: (axis.read)(&carried.cells),
      });
    }

    lines
  }

  /// Every section laid on the sheet, with the sections giving it the coordinate `axis` reads.
  fn list_placed(&self, axis: &PlaceAxis) -> Vec<PlacedSection<'_>> {
    self
      .configs
      .ltx
      .iter()
      .filter_map(|(name, section)| {
        Some(PlacedSection {
          name,
          cells: ItemIconSheet::read_cells(section)?,
          lineage: self.configs.provenance.list_lineage(name, axis.key),
        })
      })
      .collect()
  }

  /// The value the first line of `lines` met along `lineage` gives.
  fn find_written(lines: &[PlaceLine<'_>], lineage: &[&str]) -> Option<u32> {
    lineage
      .iter()
      .find_map(|name| lines.iter().find(|line| line.section == *name).map(|line| line.value))
  }
}
