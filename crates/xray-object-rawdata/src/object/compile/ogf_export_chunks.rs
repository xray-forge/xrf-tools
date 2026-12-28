use xray_chunk::{ChunkReadWrite, ChunkWriter};
use xray_editable_object::{EditableObjectFile, EditableTimeWidth};
use xray_ogf::{OgfDescriptionChunk, OgfDescriptionTimeWidth, OgfHeaderChunk, OgfModelType};
use xrf_error::XrfResult;
use xrf_math::{Aabb, Sphere, Vector3d};

use crate::object::compile::object_compile_source::ObjectCompileSource;

/// Chunks written alike by the skeleton and the static export.
pub(crate) struct OgfExportChunks;

impl OgfExportChunks {
  /// `xrOGF_FormatVersion`.
  const FORMAT_VERSION: u8 = 4;

  /// Creates the header of a visual from its kind and bounds.
  pub(crate) fn header(model_type: OgfModelType, bounds: &Aabb) -> OgfHeaderChunk {
    OgfHeaderChunk {
      version: Self::FORMAT_VERSION,
      model_type: model_type.to_raw(),
      shader_id: 0,
      bounding_box: *bounds,
      bounding_sphere: Self::get_sphere(bounds),
    }
  }

  /// Returns the sphere of `Fbox::getsphere` around `bounds`, from the centre out to the upper corner.
  pub(crate) fn get_sphere(bounds: &Aabb) -> Sphere {
    let center: Vector3d = bounds.min.midpoint(&bounds.max);

    Sphere {
      center,
      radius: center.distance(&bounds.max),
    }
  }

  /// Creates the description chunk of `CEditableObject::PrepareOGFDesc`: the source, the tool and the authoring stamps.
  pub(crate) fn description(object: &EditableObjectFile, source: &ObjectCompileSource) -> OgfDescriptionChunk {
    let authored = object.description.as_ref();

    OgfDescriptionChunk {
      source_file: source.source_file.clone(),
      convertor: source.convertor.clone(),
      built_at: source.built_at,
      creator: authored.map(|it| it.creator.clone()).unwrap_or_default(),
      created_at: authored.map_or(0, |it| it.created_at),
      editor: authored.map(|it| it.modifier.clone()).unwrap_or_default(),
      edited_at: authored.map_or(0, |it| it.modified_at),
      time_width: match authored.map(|it| it.time_width) {
        Some(EditableTimeWidth::Seconds64) => OgfDescriptionTimeWidth::Wide,
        _ => OgfDescriptionTimeWidth::Narrow,
      },
    }
  }

  /// Returns the box around `positions`, or the zero box around none.
  pub(crate) fn get_bounds<'a>(positions: impl IntoIterator<Item = &'a Vector3d>) -> Aabb {
    let mut positions = positions.into_iter();
    let Some(first) = positions.next() else {
      return Aabb {
        min: Vector3d::ZERO,
        max: Vector3d::ZERO,
      };
    };

    positions.fold(
      Aabb {
        min: *first,
        max: *first,
      },
      |bounds, position| Aabb {
        min: bounds.min.min(position),
        max: bounds.max.max(position),
      },
    )
  }

  /// Writes `chunk` into `writer` as chunk `id`.
  pub(crate) fn write_chunk<C: ChunkReadWrite>(writer: &mut ChunkWriter, id: u32, chunk: &C) -> XrfResult {
    let mut contents: ChunkWriter = ChunkWriter::new();

    chunk.write(&mut contents)?;
    contents.flush_chunk_into(writer, id)?;

    Ok(())
  }
}
