use std::path::PathBuf;

use xray_editable_object::EditableObjectFile;
use xray_level::DetailModel;
use xray_object_rawdata::{DetailParameters, ObjectCompiler};
use xrf_error::XrfResult;
use xrf_job::JobHandle;
use xrf_math::Vector2d;

use crate::build::level_build_atlas_place::LevelBuildAtlasPlace;
use crate::details::level_detail_match::LevelDetailMatch;
use crate::details::level_detail_source::LevelDetailSource;
use crate::level_object_library::LevelObjectLibrary;
use crate::level_object_library_entry::LevelObjectLibraryEntry;

/// Library detail objects to match a level's models against, each compiled as `EDetail` exports it.
///
/// Only the `detail\` directory of each root is read, where the Level Editor keeps them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct LevelDetailLibrary {
  /// Compiled objects, in the order of their paths.
  sources: Vec<LevelDetailSource>,
  /// Objects that did not compile, reported only by [`Self::record_uncompiled`].
  uncompiled: Vec<LevelDetailUncompiled>,
}

impl LevelDetailLibrary {
  /// Directory of the detail objects under a library root.
  pub(crate) const DIRECTORY: &'static str = "detail";

  /// Largest difference between a remapped and a stored texture coordinate, for single-precision rounding.
  const REMAP_TOLERANCE: f32 = 1e-5;

  /// Smallest span of a source's coordinates on an axis that gives the axis a scale.
  const SPAN_EPSILON: f32 = 1e-6;

  /// Creates a library of `sources`, in the order [`Self::find`] tries them.
  #[cfg(test)]
  pub(crate) fn new(sources: Vec<LevelDetailSource>) -> Self {
    Self {
      sources,
      uncompiled: Vec::new(),
    }
  }

  /// Reads and compiles the detail objects of `library`, until `job` is cancelled.
  ///
  /// One that does not read is recorded in `library`, one that does not compile is held for
  /// [`Self::record_uncompiled`], and neither matches anything.
  pub(crate) fn read_from_library(library: &mut LevelObjectLibrary, job: &JobHandle) -> XrfResult<Self> {
    let mut detail: Self = Self::default();

    library.read_each(job, Self::is_detail, |entry, object| {
      detail.add(entry, &object);

      Ok(())
    })?;

    Ok(detail)
  }

  /// Returns whether `entry` is under its root's [`Self::DIRECTORY`].
  pub(crate) fn is_detail(entry: &LevelObjectLibraryEntry) -> bool {
    entry.is_under(Self::DIRECTORY)
  }

  /// Compiles `object` as `EDetail` exports it and adds it, or holds the failure for [`Self::record_uncompiled`].
  ///
  /// Of two roots' objects with one reference the first counts, since the scene can hold only one.
  pub(crate) fn add(&mut self, entry: &LevelObjectLibraryEntry, object: &EditableObjectFile) {
    if self
      .sources
      .iter()
      .any(|source| source.reference.eq_ignore_ascii_case(&entry.reference))
    {
      return;
    }

    match ObjectCompiler::build_detail_model(object, &DetailParameters::default()) {
      Ok(model) => self.sources.push(LevelDetailSource {
        reference: entry.reference.clone(),
        path: entry.path.clone(),
        model,
      }),
      Err(error) => self.uncompiled.push(LevelDetailUncompiled {
        path: entry.path.clone(),
        cause: format!("it did not compile as a detail object: {error}"),
      }),
    }
  }

  /// Moves the compile failures into the findings of `library`. Call it only for a level with details, so another level
  /// does not report them.
  pub(crate) fn record_uncompiled(&mut self, library: &mut LevelObjectLibrary) {
    for object in self.uncompiled.drain(..) {
      library.record_unread(&object.path, object.cause);
    }
  }

  /// Finds the first object with the positions and indices of `stored` whose texture coordinates `MergedTextureRemapUV`
  /// can have moved to those of `stored`.
  pub(crate) fn find(&self, stored: &DetailModel) -> Option<LevelDetailMatch<'_>> {
    self.sources.iter().find_map(|source| {
      let model: &DetailModel = &source.model;
      let is_same_shape: bool = model.indices == stored.indices
        && model.vertices.len() == stored.vertices.len()
        && model
          .vertices
          .iter()
          .zip(&stored.vertices)
          .all(|(source, stored)| source.position == stored.position);

      if is_same_shape { Self::fit(source, stored) } else { None }
    })
  }

  /// Matches the model of `source` when the coordinates of `stored` are its own remapped into an atlas, unturned or else
  /// turned.
  ///
  /// A remap is `scale * source + offset` on each axis, with `u` and `v` swapped for a turned texture.
  fn fit<'a>(source: &'a LevelDetailSource, stored: &DetailModel) -> Option<LevelDetailMatch<'a>> {
    [false, true].into_iter().find_map(|is_rotated| {
      let pairs = |axis: usize| -> Vec<LevelDetailRemapPair> {
        source
          .model
          .vertices
          .iter()
          .zip(&stored.vertices)
          .map(|(source, stored)| {
            let from: [f32; 2] = if is_rotated {
              [source.v, source.u]
            } else {
              [source.u, source.v]
            };

            LevelDetailRemapPair {
              from: from[axis],
              to: [stored.u, stored.v][axis],
            }
          })
          .collect()
      };
      let u: LevelDetailAxisRemap = Self::fit_axis(&pairs(0))?;
      let v: LevelDetailAxisRemap = Self::fit_axis(&pairs(1))?;
      let place: Option<LevelBuildAtlasPlace> = match (u, v) {
        (
          LevelDetailAxisRemap::Line {
            scale: u_scale,
            offset: u_offset,
          },
          LevelDetailAxisRemap::Line {
            scale: v_scale,
            offset: v_offset,
          },
        ) => Some(LevelBuildAtlasPlace {
          offset: Vector2d::new(u_offset, v_offset),
          scale: Vector2d::new(u_scale, v_scale),
          is_rotated,
        }),
        _ => None,
      };

      Some(LevelDetailMatch {
        reference: &source.reference,
        path: &source.path,
        source: &source.model,
        place,
      })
    })
  }

  /// Fits the remap of one axis from its lowest and highest source coordinate, and returns `None` when it misses any
  /// pair.
  fn fit_axis(pairs: &[LevelDetailRemapPair]) -> Option<LevelDetailAxisRemap> {
    let Some(first) = pairs.first() else {
      return Some(LevelDetailAxisRemap::Shift { offset: 0.0 });
    };
    let (low, high) = pairs.iter().fold((first, first), |(low, high), pair| {
      (
        if pair.from < low.from { pair } else { low },
        if pair.from > high.from { pair } else { high },
      )
    });
    let span: f32 = high.from - low.from;
    let remap: LevelDetailAxisRemap = if span.abs() < Self::SPAN_EPSILON {
      LevelDetailAxisRemap::Shift {
        offset: low.to - low.from,
      }
    } else {
      let scale: f32 = (high.to - low.to) / span;

      LevelDetailAxisRemap::Line {
        scale,
        offset: low.to - scale * low.from,
      }
    };

    pairs
      .iter()
      .all(|pair| (remap.apply(pair.from) - pair.to).abs() <= Self::REMAP_TOLERANCE)
      .then_some(remap)
  }
}

/// Detail object that did not compile, with the reason.
#[derive(Clone, Debug, PartialEq)]
struct LevelDetailUncompiled {
  path: PathBuf,
  cause: String,
}

/// Coordinate of one vertex on one axis: `from` in the source, `to` in the level.
struct LevelDetailRemapPair {
  from: f32,
  to: f32,
}

/// Remap of one axis from a source's coordinates into the atlas.
#[derive(Clone, Copy)]
enum LevelDetailAxisRemap {
  /// `scale * from + offset`.
  Line { scale: f32, offset: f32 },
  /// `from + offset`, for a source that spans nothing on the axis, so has no scale.
  Shift { offset: f32 },
}

impl LevelDetailAxisRemap {
  fn apply(self, from: f32) -> f32 {
    match self {
      Self::Line { scale, offset } => scale * from + offset,
      Self::Shift { offset } => from + offset,
    }
  }
}
