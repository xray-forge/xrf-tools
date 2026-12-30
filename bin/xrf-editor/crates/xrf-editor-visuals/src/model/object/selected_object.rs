use xray_editable_object::EditableObjectFile;
use xray_object_rawdata::{ObjectCompileOptions, ObjectCompileSource, ObjectProvenance};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetSource;
use xrf_extension::XrayExtension;
use xrf_object_visual::ObjectVisual;
use xrf_vfs::XraySearch;

use crate::model::object::selected_object_description::SelectedObjectDescription;

/// Opens an SDK `.object` by compiling it in memory as `xrf-cli xray-object compile` does, so it shows as any model.
pub struct SelectedObject;

impl SelectedObject {
  /// Returns whether `source` names an SDK object rather than a compiled model.
  pub fn is_object(source: &AssetSource) -> bool {
    XrayExtension::Object.matches(source.label())
  }

  /// Compiles and packs the object `source` names, and describes what only the object holds.
  ///
  /// # Errors
  ///
  /// Returns an error when the object cannot be read or does not compile.
  pub fn read(source: &AssetSource, search: &XraySearch) -> TauriResult<(ObjectVisual, SelectedObjectDescription)> {
    let label: &str = source.label();
    let object: EditableObjectFile = source
      .read(search)
      .and_then(EditableObjectFile::read_from_bytes)
      .map_err(|error| format!("Failed to read object '{label}': {error}"))?;
    let provenance: Option<ObjectProvenance> = source.physical_path().and_then(|path| {
      ObjectProvenance::read_beside(path)
        .inspect_err(|error| log::warn!("Object '{label}' has a sidecar that does not read: {error}"))
        .ok()
        .flatten()
    });
    // A decompiled object is compiled with the tangent method of its source, the CLI's default.
    let visual: ObjectVisual = ObjectVisual::compile(
      &object,
      &ObjectCompileSource {
        source_file: String::from(label),
        convertor: String::from("xrf-editor visuals"),
        built_at: 0,
      },
      &ObjectCompileOptions::following(provenance.as_ref()),
    )
    .map_err(|error| format!("Failed to compile object '{label}': {error}"))?;

    Ok((visual, SelectedObjectDescription::of(&object, provenance.as_ref())))
  }
}
