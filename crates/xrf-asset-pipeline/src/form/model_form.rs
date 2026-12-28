use xray_editable_object::EditableObjectFile;
use xray_level::DetailModel;
use xray_object_rawdata::{
  ObjectCompile, ObjectCompileOptions, ObjectCompileSource, ObjectCompiler, ObjectDecompile, ObjectDecompiler,
  ObjectProvenance, ObjectVerification, ObjectVerifier,
};
use xray_ogf::OgfFile;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::UnpackedDirectory;
use xrf_vfs::XrayLogicalPath;

use crate::form::source_form::SourceForm;
use crate::form::source_match::SourceMatch;

/// Source form of a model: the object that the SDK's editors open and the sidecar that a compile back needs, where the
/// SDK keeps objects. `meshes/wpn/ak74.ogf` becomes `objects/wpn/ak74.object`.
///
/// A detail model keeps its extension, as in `objects/dm/rain.dm.object`, so the object's name tells the two kinds
/// apart.
pub(crate) struct ModelForm;

impl ModelForm {
  /// Directory of the models in gamedata.
  const MODELS_ROOT: &'static str = "meshes\\";
  const OBJECTS_ROOT: &'static str = "objects\\";

  /// Directory of the objects that levels are built of, which are not sources of models.
  const LEVELS_ROOT: &'static str = "objects\\levels\\";

  const OBJECT_SUFFIX: &'static str = ".object";
  const VISUAL_SUFFIX: &'static str = ".ogf";
  const DETAIL_SUFFIX: &'static str = ".dm";

  /// Maximum number of a model's differences that a reason names.
  const NAMED_DIFFERENCES: usize = 3;

  /// Returns whether the gamedata file at `asset` is a model whose object path maps back to the same path.
  pub(crate) fn is_of(asset: &XrayLogicalPath) -> bool {
    Self::find_object(asset)
      .and_then(|object| Self::find_asset(&object))
      .as_ref()
      == Some(asset)
  }

  /// Finds the model that the rawdata file at `path`, an object or its sidecar, is a source of.
  pub(crate) fn find_asset(path: &XrayLogicalPath) -> Option<XrayLogicalPath> {
    let path: &str = path.as_str();
    let name: &str = path
      .strip_suffix(ObjectProvenance::SIDECAR_SUFFIX)
      .unwrap_or(path)
      .strip_suffix(Self::OBJECT_SUFFIX)?;

    if path.starts_with(Self::LEVELS_ROOT) {
      return None;
    }

    let name: &str = name.strip_prefix(Self::OBJECTS_ROOT)?;
    let suffix: &str = if name.ends_with(Self::DETAIL_SUFFIX) {
      ""
    } else {
      Self::VISUAL_SUFFIX
    };

    XrayLogicalPath::new(&format!("{}{name}{suffix}", Self::MODELS_ROOT)).ok()
  }

  /// Finds the path of the object of the model at `asset`.
  fn find_object(asset: &XrayLogicalPath) -> Option<XrayLogicalPath> {
    let name: &str = asset.as_str().strip_prefix(Self::MODELS_ROOT)?;
    let name: &str = name
      .strip_suffix(Self::VISUAL_SUFFIX)
      .or_else(|| name.ends_with(Self::DETAIL_SUFFIX).then_some(name))?;

    XrayLogicalPath::new(&format!("{}{name}{}", Self::OBJECTS_ROOT, Self::OBJECT_SUFFIX)).ok()
  }

  /// Returns the object path of a model of this form, as [`Self::find_object`] finds it.
  fn get_object(asset: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    Self::find_object(asset).ok_or_else(|| XrfError::internal(format!("{asset} is no model an object is made of")))
  }

  /// Returns the name of the sidecar beside the object `object`.
  fn get_sidecar_name(object: &str) -> String {
    format!("{object}{}", ObjectProvenance::SIDECAR_SUFFIX)
  }

  fn is_detail(asset: &XrayLogicalPath) -> bool {
    asset.has_extension(XrayExtension::Dm)
  }
}

impl SourceForm for ModelForm {
  fn get_directory(&self, asset: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    Self::get_object(asset)?
      .parent()
      .ok_or_else(|| XrfError::internal(format!("The object of {asset} stands in no directory")))
  }

  fn holds(&self, asset: &XrayLogicalPath, name: &str) -> bool {
    Self::find_object(asset)
      .is_some_and(|object| name == object.file_name() || name == Self::get_sidecar_name(object.file_name()))
  }

  fn unpack(&self, asset: &XrayLogicalPath, bytes: Vec<u8>, directory: &mut UnpackedDirectory) -> XrfResult {
    let object: XrayLogicalPath = Self::get_object(asset)?;
    let decompile: ObjectDecompile = if Self::is_detail(asset) {
      ObjectDecompiler::decompile_detail(&DetailModel::read_from_bytes(bytes)?)?
    } else {
      ObjectDecompiler::decompile(&OgfFile::read_from_bytes(bytes)?)?
    };

    directory.insert(object.file_name(), decompile.object.write_to_bytes()?);
    directory.insert(
      &Self::get_sidecar_name(object.file_name()),
      decompile.get_provenance().to_json()?.into_bytes(),
    );

    Ok(())
  }

  fn pack(&self, asset: &XrayLogicalPath, directory: &UnpackedDirectory) -> XrfResult<Vec<u8>> {
    let object: XrayLogicalPath = Self::get_object(asset)?;
    let name: &str = object.file_name();
    let sidecar: String = Self::get_sidecar_name(name);
    let source: EditableObjectFile = EditableObjectFile::read_from_bytes(directory.read(name)?.to_vec())?;
    // An authored object has no sidecar and compiles as the editors export it.
    let provenance: Option<ObjectProvenance> = directory
      .contains(&sidecar)
      .then(|| ObjectProvenance::read_from_bytes(directory.read(&sidecar)?, &directory.get_file_path(&sidecar)))
      .transpose()?;

    let compile: ObjectCompile = if Self::is_detail(asset) {
      ObjectCompiler::compile_detail(
        &source,
        &provenance.and_then(|provenance| provenance.detail).unwrap_or_default(),
      )?
    } else {
      ObjectCompiler::compile_with(
        &source,
        &ObjectCompileSource::of_file(&directory.get_file_path(name)),
        &ObjectCompileOptions::following(provenance.as_ref()),
      )?
    };

    Ok(compile.bytes)
  }

  /// Compares two models by what the engine reads, since a compile orders vertices and faces in its own way. A detail
  /// model is compared by bytes, since its export has a single order.
  fn compare(&self, asset: &XrayLogicalPath, packed: &[u8], original: &[u8]) -> XrfResult<SourceMatch> {
    if packed == original {
      return Ok(SourceMatch::Identical);
    }

    if Self::is_detail(asset) {
      return Ok(SourceMatch::Different(String::from(
        "its object would not give its bytes back",
      )));
    }

    let verification: ObjectVerification = ObjectVerifier::compare(
      &OgfFile::read_from_bytes(packed.to_vec())?,
      &OgfFile::read_from_bytes(original.to_vec())?,
    );
    let differences: Vec<&str> = verification.list_differences().collect();

    if differences.is_empty() {
      return Ok(SourceMatch::Equivalent {
        is_drawn_whole: verification.is_drawn_whole(),
      });
    }

    let named: String = differences[..differences.len().min(Self::NAMED_DIFFERENCES)].join("; ");

    Ok(SourceMatch::Different(
      match differences.len().checked_sub(Self::NAMED_DIFFERENCES) {
        None | Some(0) => named,
        Some(more) => format!("{named}; and {more} more"),
      },
    ))
  }
}
