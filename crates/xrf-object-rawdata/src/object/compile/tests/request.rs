use std::fs;
use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_ogf::{OgfDescriptionChunk, OgfFile};
use xrf_testing::GeneratedResources;

use crate::object::compile::object_compile_request::ObjectCompileRequest;
use crate::object::compile::object_compiler::ObjectCompiler;
use crate::object::compile::tangent_method::TangentMethod;
use crate::object::compile::tests::ogf::authored;
use crate::provenance::object_provenance::ObjectProvenance;

fn get_tangents(source: &Path, tangents: Option<TangentMethod>) -> XrfResult<TangentMethod> {
  let request: ObjectCompileRequest = ObjectCompileRequest {
    source: source.to_path_buf(),
    destination: source.with_extension("ogf"),
    tangents,
    is_forced: false,
  };

  Ok(request.get_options()?.tangents)
}

#[test]
fn takes_the_tangent_method_a_sidecar_records_unless_told_otherwise() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("rawdata-object-compile/tangents")?;
  let (decompiled, authored) = (root.join("decompiled.object"), root.join("authored.object"));
  let provenance: ObjectProvenance = ObjectProvenance::new(Vec::new(), TangentMethod::MikkTSpace);

  fs::write(ObjectProvenance::sidecar_path(&decompiled), provenance.to_json()?)?;

  assert_eq!(get_tangents(&decompiled, None)?, TangentMethod::MikkTSpace);
  assert_eq!(
    get_tangents(&decompiled, Some(TangentMethod::ActorEditor))?,
    TangentMethod::ActorEditor
  );
  assert_eq!(get_tangents(&authored, None)?, TangentMethod::ActorEditor);
  assert_eq!(
    get_tangents(&authored, Some(TangentMethod::MikkTSpace))?,
    TangentMethod::MikkTSpace
  );

  Ok(())
}

#[test]
fn compiles_the_same_bytes_wherever_the_object_stands() -> XrfResult {
  let compile = |directory: &str| -> XrfResult<Vec<u8>> {
    let root: PathBuf = GeneratedResources::create_dir(&format!("rawdata-object-compile/{directory}"))?;
    let request: ObjectCompileRequest = ObjectCompileRequest {
      source: root.join("crate.object"),
      destination: root.join("crate.ogf"),
      tangents: None,
      is_forced: true,
    };

    authored()?.write_to_path(&request.source)?;
    ObjectCompiler::compile_to_path(&request)?;

    Ok(fs::read(&request.destination)?)
  };
  let compiled: Vec<u8> = compile("first-place")?;
  let file: OgfFile = OgfFile::read_from_bytes(compiled.clone())?;
  let description: &OgfDescriptionChunk = file.get_description().expect("the compiled model describes itself");

  assert_eq!(compiled, compile("second-place")?);
  assert_eq!(
    (description.source_file.as_str(), description.built_at),
    ("crate.object", 0)
  );

  Ok(())
}
