use xrf_editable_object::EditableObjectFile;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, WrittenFiles, format_path};
use xrf_level::DetailModel;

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

/// Turns an editable object into what the Actor Editor's `Export OGF` writes, for the engine to load: see the crate's
/// documentation for what matches the editor's output and what only matches what the engine draws.
pub struct ObjectCompiler;

impl ObjectCompiler {
  /// Compiles the `.object` `request` names into its destination: a detail model where it ends in `.dm`, with the
  /// sidecar's flags and scale range or the editor's defaults, else an OGF described by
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

  /// The OGF of an object: a skeleton's where it has bones, a static visual's otherwise, as
  /// `CEditableObject::PrepareOGF` chooses.
  ///
  /// # Errors
  ///
  /// Returns an error where the export fails (see [`Self::build_skeleton_geometry`] for a skeleton), and where a chunk
  /// does not write.
  pub fn compile(object: &EditableObjectFile, source: &ObjectCompileSource) -> XrfResult<ObjectCompile> {
    Self::compile_with(object, source, &ObjectCompileOptions::default())
  }

  /// [`Self::compile`] with `options` for the choices the editor's export leaves open; a static visual stores no
  /// tangents, so takes no tangent method.
  ///
  /// # Errors
  ///
  /// As [`Self::compile`].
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

  /// The detail model (`.dm`) of an object of one surface, as the Level Editor's `EDetail` exports it, with
  /// `parameters` for the flags and scale range the object does not hold.
  ///
  /// # Errors
  ///
  /// Returns an error for an object of other than one surface or of no mesh, a corner whose reference names no texture
  /// coordinate first, more than 65,535 vertices, or a mesh that does not hold together.
  pub fn compile_detail(object: &EditableObjectFile, parameters: &DetailParameters) -> XrfResult<ObjectCompile> {
    DetailModelBuilder::build(object, parameters)
  }

  /// The model [`Self::compile_detail`] writes, for a caller that keeps detail models in a file of its own, as a level
  /// keeps them in `level.details`.
  ///
  /// # Errors
  ///
  /// As [`Self::compile_detail`].
  pub fn build_detail_model(object: &EditableObjectFile, parameters: &DetailParameters) -> XrfResult<DetailModel> {
    DetailModelBuilder::build_model(object, parameters).map(|build| build.model)
  }

  /// The OGF the editor exports a skeleton object of `geometry` into, as bytes: the object's own
  /// ([`Self::build_skeleton_geometry`]), or one built from faces following its bones
  /// ([`Self::build_skeleton_geometry_from_faces`]).
  ///
  /// # Errors
  ///
  /// Returns an error where the object's own motions do not export, and where a chunk does not write, such as a
  /// description time past the 32-bit times it was authored with.
  pub fn write_skeleton(
    object: &EditableObjectFile,
    geometry: &SkeletonGeometry,
    source: &ObjectCompileSource,
  ) -> XrfResult<Vec<u8>> {
    SkeletonOgfWriter::write(object, geometry, source, PackingMethod::ActorEditor)
  }

  /// The children a skeleton object's OGF holds, before the triangle order the engine draws in.
  ///
  /// # Errors
  ///
  /// Returns an error where the Actor Editor's export fails (see [`SkeletonGeometry`]'s builder), an object without
  /// bones among them.
  pub fn build_skeleton_geometry(object: &EditableObjectFile) -> XrfResult<SkeletonGeometry> {
    Self::build_skeleton_geometry_with(object, &ObjectCompileOptions::default())
  }

  /// [`Self::build_skeleton_geometry`] with `options` for the choices the editor's export leaves open.
  ///
  /// # Errors
  ///
  /// As [`Self::build_skeleton_geometry`].
  pub fn build_skeleton_geometry_with(
    object: &EditableObjectFile,
    options: &ObjectCompileOptions,
  ) -> XrfResult<SkeletonGeometry> {
    SkeletonGeometryBuilder::build(object, options)
  }

  /// The children of a skeleton given by its `faces`, each following one bone, rather than by an object's meshes, as
  /// the Level Editor's Build exports a breakable part.
  ///
  /// # Errors
  ///
  /// Returns an error for no face, and where the tangent pass cannot read a child's faces.
  pub fn build_skeleton_geometry_from_faces(
    faces: &[SkeletonFace<'_>],
    options: &ObjectCompileOptions,
  ) -> XrfResult<SkeletonGeometry> {
    SkeletonGeometryBuilder::build_from_faces(faces, options)
  }

  /// Whether the object exports as a skeleton, `CEditableObject::IsSkeleton`: whether it has bones, whatever its
  /// dynamic flag says.
  fn is_skeleton(object: &EditableObjectFile) -> bool {
    object.bones.as_ref().is_some_and(|bones| !bones.is_empty())
  }
}
