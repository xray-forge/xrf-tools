use xrf_collections::{HashMap, HashSet, OrderedMap};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::LtxResolution;
use xrf_ltx_project::LtxTreeEditor;
use xrf_math::Rect;

use crate::icon::{ItemIconSheet, ItemPlaceChange};

/// One coordinate of a place: its config field and its reader from a rectangle of cells.
struct PlaceAxis {
  key: &'static str,
  read: fn(&Rect<u32>) -> u32,
}

/// Section with a place on the sheet.
struct PlacedSection<'a> {
  name: &'a str,
  /// Coordinate as read.
  value: u32,
  /// Sections the coordinate is inherited through, this one first; a line in any of them moves it.
  lineage: Vec<&'a str>,
}

/// Writes the places of items on the inventory sheet into the configs of their tree, `inv_grid_x` and `inv_grid_y`
/// separately.
///
/// A line shared through a parent is edited in place when every section it places moves to the same coordinate;
/// otherwise each moved item gets its own line. A section that a written line would move by mistake gets a line keeping
/// its place.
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

  /// Writes every change into the configs through `editor`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the item when it has no place on the sheet, is moved twice or to cells of another size, or
  /// its configs no longer give the place that was read.
  pub fn apply(editor: &mut LtxTreeEditor<'a>, changes: &[ItemPlaceChange]) -> XrfResult {
    if changes.is_empty() {
      return Ok(());
    }

    let edit: Self = Self {
      configs: editor.get_configs(),
    };

    edit.require_current(changes)?;

    for axis in &Self::AXES {
      for (section, value) in edit.plan(axis, changes) {
        editor.set(section, axis.key, &value.to_string())?;
      }
    }

    Ok(())
  }

  /// Requires each item to be named once, to lie where it was read, and to keep its size.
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

  /// Returns the coordinate to write into each section, in writing order.
  ///
  /// A moved item is written in the line it reads when everything that line places moves alike, else in its own
  /// section. Sections that a written line would carry along come last, with the coordinate they have.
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

    // One pass is enough: a line that keeps a section in place also keeps every section reading through it.
    for section in &placed {
      let written: Option<u32> = section.lineage.iter().find_map(|name| lines.get(name).copied());

      if written.is_some_and(|value| value != section.value) && !moved.contains_key(section.name) {
        lines.insert(section.name, section.value);
      }
    }

    lines
  }

  /// Returns every section on the sheet, with the sections it reads the `axis` coordinate through.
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

  /// Returns, for each of `writers`, the coordinate that every section it places moves to, or `None` when one stays or
  /// they differ. `writers` maps a moved section to the section whose line gives its coordinate.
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
