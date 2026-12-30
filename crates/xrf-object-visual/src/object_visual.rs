use xray_editable_object::EditableObjectFile;
use xray_object_rawdata::{ObjectCompileOptions, ObjectCompileSource, ObjectCompiler};
use xray_ogf::OgfFile;
use xrf_error::XrfResult;
use xrf_visual::{VisualMotions, VisualPackage, VisualPacker};

/// SDK editable object compiled as the Actor Editor's `Export OGF` writes it and packed as a model, so it draws as the
/// game would draw it.
pub struct ObjectVisual {
  /// Packed model in renderer space: a rigid object in its own space, a skeleton in its bind pose with its skin.
  pub package: VisualPackage,
  /// Data for posing a skeleton, or `None` for an object without a bind pose.
  pub motions: Option<VisualMotions>,
}

impl ObjectVisual {
  /// Compiles `object` to an OGF file, reads the file back and packs it, so the renderer gets only what the file keeps.
  ///
  /// # Errors
  ///
  /// Returns an error when the object does not compile or its compiled file does not read back.
  pub fn compile(
    object: &EditableObjectFile,
    source: &ObjectCompileSource,
    options: &ObjectCompileOptions,
  ) -> XrfResult<Self> {
    let file: OgfFile = ObjectCompiler::compile_with(object, source, options)
      .and_then(|compiled| OgfFile::read_from_bytes(compiled.bytes))?;

    Ok(Self {
      package: match VisualPacker::holds_skinned_vertices(&file) {
        true => VisualPacker::pack(&file),
        false => VisualPacker::pack_static(&file),
      },
      motions: VisualMotions::of(&file),
    })
  }
}
