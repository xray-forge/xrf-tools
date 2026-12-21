use xrf_collections::{HashMap, HashSet, OrderedMap};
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

/// A section laid on the sheet, and the sections a line given to it or found in it moves in turn.
struct PlacedSection<'a> {
  name: &'a str,
  /// Its coordinate as read.
  value: u32,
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
      for (section, value) in self.plan(axis, changes) {
        editor.set(section, axis.key, &value.to_string())?;
      }
    }

    Ok(())
  }

  /// Requires every change to name an item once, laid where it was read, keeping its size.
  fn require_current(&self, changes: &[ItemPlaceChange]) -> XrfResult {
    let mut named: HashSet<&str> = HashSet::default();

    for change in changes {
      let name: &str = &change.section;

      if !named.insert(name) {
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

  /// The coordinate to write into each section's line, in the order to write them: into the line read where every
  /// section it places moves alike, else into the moved sections' own; then a line of their own for those a written line
  /// would carry along.
  fn plan<'p>(&'p self, axis: &PlaceAxis, changes: &'p [ItemPlaceChange]) -> OrderedMap<&'p str, u32> {
    let moved: OrderedMap<&'p str, u32> = changes
      .iter()
      .filter(|change| (axis.read)(&change.place) != (axis.read)(&change.read))
      .map(|change| (change.section.as_str(), (axis.read)(&change.place)))
      .collect();

    if moved.is_empty() {
      return moved;
    }

    let placed: Vec<PlacedSection<'p>> = self.list_placed(axis);
    let writers: HashMap<&'p str, &'p str> = placed
      .iter()
      .filter(|section| moved.contains_key(section.name))
      .filter_map(|section| Some((section.name, *section.lineage.last()?)))
      .collect();
    let shared: HashMap<&'p str, Option<u32>> = Self::find_shared_moves(&placed, &moved, &writers);
    let mut lines: OrderedMap<&'p str, u32> = OrderedMap::default();

    for (name, value) in &moved {
      let Some(writer) = writers.get(name) else {
        continue;
      };
      let is_shared_alike: bool = shared.get(writer) == Some(&Some(*value));

      lines
        .entry(if is_shared_alike { writer } else { name })
        .or_insert(*value);
    }

    // One pass is enough: a line keeping a section where it lies gives the same place to all that read it through that
    // section, so it carries none of those passed along.
    for section in &placed {
      let written: Option<u32> = section.lineage.iter().find_map(|name| lines.get(name).copied());

      if written.is_some_and(|value| value != section.value) && !moved.contains_key(section.name) {
        lines.insert(section.name, section.value);
      }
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
          value: (axis.read)(&ItemIconSheet::read_cells(section)?),
          lineage: self.configs.provenance.list_lineage(name, axis.key),
        })
      })
      .collect()
  }

  /// For each of `writers`, held by the moved section it gives the coordinate to, the one coordinate every section it
  /// places is `moved` to, so its line may move them all; `None` where one stays or they part.
  fn find_shared_moves<'p>(
    placed: &[PlacedSection<'p>],
    moved: &OrderedMap<&'p str, u32>,
    writers: &HashMap<&'p str, &'p str>,
  ) -> HashMap<&'p str, Option<u32>> {
    let mut shared: HashMap<&'p str, Option<u32>> = writers
      .iter()
      .map(|(name, writer)| (*writer, moved.get(name).copied()))
      .collect();

    for section in placed {
      for name in &section.lineage {
        if let Some(value) = shared.get_mut(name) {
          *value = value.filter(|value| Some(value) == moved.get(section.name));
        }
      }
    }

    shared
  }
}
