use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;

use crate::object::compile::object_compile_options::ObjectCompileOptions;
use crate::object::compile::packing_method::PackingMethod;
use crate::object::compile::tangent_method::TangentMethod;
use crate::object::decompile::object_inference::ObjectInference;
use crate::object::detail_parameters::DetailParameters;
use crate::provenance::object_provenance::ObjectProvenance;

fn directory(name: &str) -> PathBuf {
  let directory: PathBuf = GeneratedResources::path(&format!("rawdata/provenance/{name}"));

  let _ = xrf_fs::remove_dir_all(&directory);

  xrf_fs::create_dir_all(&directory).expect("test directory is creatable");

  directory
}

#[test]
fn names_the_sidecar_after_its_object() {
  assert_eq!(
    ObjectProvenance::sidecar_path(&PathBuf::from("objects/crate.object")),
    PathBuf::from("objects/crate.object.xrf.json")
  );
}

#[test]
fn reads_back_the_sidecar_it_writes() -> XrfResult {
  let object: PathBuf = directory("round-trip").join("crate.object");
  let provenance: ObjectProvenance = ObjectProvenance::new(
    vec![ObjectInference::SurfaceNames, ObjectInference::Smoothing],
    TangentMethod::MikkTSpace,
  );

  xrf_fs::write(ObjectProvenance::sidecar_path(&object), provenance.to_json()?).expect("sidecar is writable");

  assert_eq!(ObjectProvenance::read_beside(&object)?, Some(provenance));

  Ok(())
}

#[test]
fn compiles_with_the_tangent_method_a_sidecar_records_and_the_editors_without_one() -> XrfResult {
  // A sidecar written before the tangent method was recorded.
  let object: PathBuf = directory("older").join("crate.object");

  xrf_fs::write(ObjectProvenance::sidecar_path(&object), r#"{"inferred":[]}"#).expect("sidecar is writable");

  let older: Option<ObjectProvenance> = ObjectProvenance::read_beside(&object)?;
  let mut blender: ObjectProvenance = older.clone().expect("expect the older sidecar read");

  blender.tangents = TangentMethod::MikkTSpace;

  assert_eq!(
    ObjectCompileOptions::following(older.as_ref()).tangents,
    TangentMethod::ActorEditor
  );
  assert_eq!(
    ObjectCompileOptions::following(Some(&blender)).tangents,
    TangentMethod::MikkTSpace
  );
  assert_eq!(
    ObjectCompileOptions::following(None).tangents,
    TangentMethod::ActorEditor
  );

  Ok(())
}

#[test]
fn packs_a_decompiled_object_exactly_and_one_of_an_older_sidecar_as_the_editor() -> XrfResult {
  let packing = |sidecar: &str| -> XrfResult<PackingMethod> {
    let provenance: ObjectProvenance = ObjectProvenance::read_from_bytes(sidecar.as_bytes(), Path::new("sidecar"))?;

    Ok(ObjectCompileOptions::following(Some(&provenance)).packing)
  };
  let written: String = ObjectProvenance::new(Vec::new(), TangentMethod::ActorEditor).to_json()?;

  assert_eq!(packing(&written)?, PackingMethod::Exact);
  assert_eq!(packing(r#"{"inferred":[]}"#)?, PackingMethod::ActorEditor);
  assert_eq!(
    ObjectCompileOptions::following(None).packing,
    PackingMethod::ActorEditor
  );

  Ok(())
}

#[test]
fn keeps_a_detail_models_parameters_and_none_for_an_ogf() -> XrfResult {
  let object: PathBuf = directory("detail").join("leaf.object");
  let detail: DetailParameters = DetailParameters {
    flags: 1,
    min_scale: 0.8,
    max_scale: 1.3,
  };
  let provenance: ObjectProvenance =
    ObjectProvenance::new(Vec::new(), TangentMethod::ActorEditor).with_detail(Some(detail));

  xrf_fs::write(ObjectProvenance::sidecar_path(&object), provenance.to_json()?).expect("sidecar is writable");

  assert_eq!(
    ObjectProvenance::read_beside(&object)?.and_then(|it| it.detail),
    Some(detail)
  );

  // An OGF's sidecar writes no field for it, and reads back none.
  let ogf: ObjectProvenance = ObjectProvenance::new(Vec::new(), TangentMethod::ActorEditor);

  assert!(!ogf.to_json()?.contains("detail"));

  Ok(())
}

#[test]
fn reads_no_provenance_beside_an_authored_object() -> XrfResult {
  assert_eq!(
    ObjectProvenance::read_beside(&directory("authored").join("crate.object"))?,
    None
  );

  Ok(())
}

#[test]
fn refuses_a_sidecar_that_is_not_one() {
  let object: PathBuf = directory("broken").join("crate.object");

  xrf_fs::write(ObjectProvenance::sidecar_path(&object), "not json").expect("sidecar is writable");

  assert!(ObjectProvenance::read_beside(&object).is_err());
}
