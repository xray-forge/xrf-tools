use xray_editable_object::EditableObjectFile;
use xray_level::DetailModel;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, WrittenFiles, format_path};

use crate::object::compile::detail::detail_model_builder::DetailModelBuilder;
use crate::object::compile::object_compile::ObjectCompile;
use crate::object::compile::object_compile_options::ObjectCompileOptions;
use crate::object::compile::object_compile_report::ObjectCompileReport;
use crate::object::compile::object_compile_request::ObjectCompileRequest;
use crate::object::compile::object_compile_source::ObjectCompileSource;
use crate::object::compile::packing_method::PackingMethod;
use crate::object::compile::rigid::rigid_geometry::RigidGeometry;
use crate::object::compile::rigid::rigid_geometry_builder::RigidGeometryBuilder;
use crate::object::compile::rigid::rigid_ogf_writer::RigidOgfWriter;
use crate::object::compile::skeleton::skeleton_face::SkeletonFace;
use crate::object::compile::skeleton::skeleton_geometry::SkeletonGeometry;
use crate::object::compile::skeleton::skeleton_geometry_builder::SkeletonGeometryBuilder;
use crate::object::compile::skeleton::skeleton_ogf_writer::SkeletonOgfWriter;
use crate::object::detail_parameters::DetailParameters;
use crate::provenance::object_provenance::ObjectProvenance;

/// Compiles editable objects into the files of the Actor Editor's `Export OGF`.
///
/// The crate documentation lists what matches the editor's output and what only matches the picture in game.
pub struct ObjectCompiler;

impl ObjectCompiler {
  /// Compiles the `.object` of `request` into its destination, a detail model where it ends in `.dm` and an OGF
  /// otherwise.
  ///
  /// A detail model takes the flags and scale range of the sidecar, or the editor's defaults. An OGF is described by
  /// [`ObjectCompileSource::of_file`], so the same object always compiles to the same bytes. An existing destination is
  /// refused before the object is read unless the request is forced.
  ///
  /// # Errors
  ///
  /// Returns an error when the destination exists unforced, the object or its sidecar does not read, the compile fails
  /// (see [`Self::compile`] and [`Self::compile_detail`]), or the file is not written.
  pub fn compile_to_path(request: &ObjectCompileRequest) -> XrfResult<ObjectCompileReport> {
    WrittenFiles::of_path(&request.destination).ensure_free(request.is_forced)?;

    let object: EditableObjectFile = EditableObjectFile::read_from_path(&request.source)?;
    let compiled: ObjectCompile = if request.is_detail() {
      let parameters: DetailParameters = ObjectProvenance::read_beside(&request.source)?
        .and_then(|provenance| provenance.detail)
        .unwrap_or_default();

      Self::compile_detail(&object, &parameters)?
    } else {
      Self::compile_with(
        &object,
        &ObjectCompileSource::of_file(&request.source),
        &request.get_options()?,
      )?
    };

    StagedFile::write_creating_directories(&request.destination, &compiled.bytes).map_err(|error| {
      XrfError::io(
        format!("{} was not written: {error}", format_path(&request.destination)),
        error.kind(),
      )
    })?;

    Ok(ObjectCompileReport {
      source: format_path(&request.source).to_string(),
      destination: format_path(&request.destination).to_string(),
      children: compiled.children,
      vertices: compiled.vertices,
      faces: compiled.faces,
      dropped_faces: compiled.dropped_faces,
      bones: object.bones.as_ref().map_or(0, Vec::len),
      bytes: compiled.bytes.len(),
      tangents: compiled.tangents,
    })
  }

  /// Compiles an object into an OGF, a skeleton where it has bones and a static visual otherwise
  /// (`CEditableObject::PrepareOGF`).
  ///
  /// # Errors
  ///
  /// Returns an error where the export fails (see [`Self::build_skeleton_geometry`] for a skeleton), or a chunk does
  /// not write.
  pub fn compile(object: &EditableObjectFile, source: &ObjectCompileSource) -> XrfResult<ObjectCompile> {
    Self::compile_with(object, source, &ObjectCompileOptions::default())
  }

  /// Compiles an object as [`Self::compile`] does, with `options` for the choices left open by the editor's export.
  ///
  /// A static visual stores no tangents, so it ignores the tangent method.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::compile`] does.
  pub fn compile_with(
    object: &EditableObjectFile,
    source: &ObjectCompileSource,
    options: &ObjectCompileOptions,
  ) -> XrfResult<ObjectCompile> {
    if Self::is_skeleton(object) {
      let geometry: SkeletonGeometry = Self::build_skeleton_geometry_with(object, options)?;

      Ok(ObjectCompile {
        bytes: SkeletonOgfWriter::write(object, &geometry, source, options.packing)?,
        children: geometry.splits.len(),
        vertices: geometry
          .splits
          .iter()
          .map(|split| split.levels.mesh.vertices.len())
          .sum(),
        faces: geometry.splits.iter().map(|split| split.levels.mesh.faces.len()).sum(),
        dropped_faces: geometry.dropped_faces,
        tangents: Some(options.tangents),
      })
    } else {
      let geometry: RigidGeometry = RigidGeometryBuilder::build(object, options)?;

      Ok(ObjectCompile {
        bytes: RigidOgfWriter::write(object, &geometry, source)?,
        children: geometry.splits.len(),
        vertices: geometry
          .splits
          .iter()
          .map(|split| split.levels.mesh.vertices.len())
          .sum(),
        faces: geometry.splits.iter().map(|split| split.levels.mesh.faces.len()).sum(),
        dropped_faces: geometry.dropped_faces,
        tangents: None,
      })
    }
  }

  /// Compiles an object of one surface into a detail model (`.dm`), as the Level Editor's `EDetail` exports it.
  ///
  /// The flags and scale range come from `parameters`, since the object does not hold them.
  ///
  /// # Errors
  ///
  /// Returns an error for an object of other than one surface or of no mesh, a corner whose reference names no texture
  /// coordinate first, more than 65,535 vertices, or a mesh that does not hold together.
  pub fn compile_detail(object: &EditableObjectFile, parameters: &DetailParameters) -> XrfResult<ObjectCompile> {
    DetailModelBuilder::build(object, parameters)
  }

  /// Builds the model written by [`Self::compile_detail`], for a file such as `level.details` that holds several.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::compile_detail`] does.
  pub fn build_detail_model(object: &EditableObjectFile, parameters: &DetailParameters) -> XrfResult<DetailModel> {
    DetailModelBuilder::build_model(object, parameters).map(|build| build.model)
  }

  /// Writes the OGF of a skeleton object with `geometry`.
  ///
  /// The geometry comes from the object ([`Self::build_skeleton_geometry`]) or from faces following its bones
  /// ([`Self::build_skeleton_geometry_from_faces`]).
  ///
  /// # Errors
  ///
  /// Returns an error where the object's own motions do not export, or a chunk does not write, such as a description
  /// time past the 32-bit times it was authored with.
  pub fn write_skeleton(
    object: &EditableObjectFile,
    geometry: &SkeletonGeometry,
    source: &ObjectCompileSource,
  ) -> XrfResult<Vec<u8>> {
    SkeletonOgfWriter::write(object, geometry, source, PackingMethod::ActorEditor)
  }

  /// Builds the children of a skeleton object's OGF.
  ///
  /// # Errors
  ///
  /// Returns an error where the Actor Editor's export fails, an object without bones among them.
  pub fn build_skeleton_geometry(object: &EditableObjectFile) -> XrfResult<SkeletonGeometry> {
    Self::build_skeleton_geometry_with(object, &ObjectCompileOptions::default())
  }

  /// Builds the children as [`Self::build_skeleton_geometry`] does, with `options` for the choices left open by the
  /// editor's export.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::build_skeleton_geometry`] does.
  pub fn build_skeleton_geometry_with(
    object: &EditableObjectFile,
    options: &ObjectCompileOptions,
  ) -> XrfResult<SkeletonGeometry> {
    SkeletonGeometryBuilder::build(object, options)
  }

  /// Builds the children of a skeleton from `faces`, each following one bone.
  ///
  /// The Level Editor's Build exports a breakable part this way, without the meshes of an object.
  ///
  /// # Errors
  ///
  /// Returns an error for no face, or where the tangent pass cannot read a child's faces.
  pub fn build_skeleton_geometry_from_faces(
    faces: &[SkeletonFace<'_>],
    options: &ObjectCompileOptions,
  ) -> XrfResult<SkeletonGeometry> {
    SkeletonGeometryBuilder::build_from_faces(faces, options)
  }

  /// Returns whether the object has bones and so exports as a skeleton, whatever its dynamic flag says
  /// (`CEditableObject::IsSkeleton`).
  fn is_skeleton(object: &EditableObjectFile) -> bool {
    object.bones.as_ref().is_some_and(|bones| !bones.is_empty())
  }
}
