//! Models held in rawdata as the objects they are exported from.

use std::fs;
use std::path::Path;

use xrf_chunk::{ChunkReadWrite, ChunkWriter};
use xrf_editable_object::EditableObjectFile;
use xrf_error::XrfResult;
use xrf_level::{DetailModel, DetailVertex};
use xrf_math::Vector3d;
use xrf_object_rawdata::{ObjectCompileSource, ObjectCompiler, ObjectDecompiler};
use xrf_ogf::{OgfDescriptionChunk, OgfDescriptionTimeWidth, OgfModelType};

use crate::compare::{GamedataComparer, GamedataComparison};
use crate::compile::{GamedataCompileResult, GamedataCompiler};
use crate::decompile::{GamedataDecompileOptions, GamedataDecompileResult, GamedataDecompiler};
use crate::record::BuildRecord;
use crate::rule::AssetRule;
use crate::tests::fixtures::Trees;

/// A leaf of two triangles, as wide as `width`.
fn leaf(width: f32) -> DetailModel {
  let vertex = |x: f32, y: f32| DetailVertex {
    position: Vector3d::new(x * width, y, 0.0),
    u: x,
    v: 1.0 - y,
  };

  DetailModel {
    shader: String::from("details\\blend"),
    texture: String::from("det\\det_listya"),
    flags: 1,
    min_scale: 0.25,
    max_scale: 0.75,
    vertices: vec![vertex(0.0, 0.0), vertex(1.0, 0.0), vertex(1.0, 1.0), vertex(0.0, 1.0)],
    indices: vec![0, 1, 2, 0, 2, 3],
  }
}

fn write(root: &Path, path: &str, bytes: &[u8]) -> XrfResult {
  Trees::write(root, path, "")?;
  fs::write(root.join(path), bytes)?;

  Ok(())
}

fn write_detail(gamedata: &Path, width: f32) -> XrfResult {
  let mut writer: ChunkWriter = ChunkWriter::new();

  leaf(width).write(&mut writer)?;

  write(gamedata, "meshes/dm/leaf.dm", &writer.into_bytes())
}

/// The object of the leaf, as somebody could author it.
fn object(width: f32) -> XrfResult<EditableObjectFile> {
  Ok(ObjectDecompiler::decompile_detail(&leaf(width))?.object)
}

/// The leaf as a visual of another exporter, which describes itself where the editor's export of one surface does
/// not.
fn visual(width: f32) -> XrfResult<Vec<u8>> {
  let source: ObjectCompileSource = ObjectCompileSource::of_file(Path::new("leaf.object"));
  let mut visual: Vec<u8> = ObjectCompiler::compile(&object(width)?, &source)?.bytes;
  let mut description: ChunkWriter = ChunkWriter::new();

  OgfDescriptionChunk {
    source_file: String::from("leaf.blend"),
    convertor: String::from("exporter"),
    built_at: 1_000,
    creator: String::new(),
    created_at: 0,
    editor: String::new(),
    edited_at: 0,
    time_width: OgfDescriptionTimeWidth::Narrow,
  }
  .write(&mut description)?;
  visual.extend(description.flush_chunk_into_buffer(OgfDescriptionChunk::CHUNK_ID)?);

  Ok(visual)
}

fn write_visual(gamedata: &Path, width: f32) -> XrfResult {
  write(gamedata, "meshes/props/leaf.ogf", &visual(width)?)
}

#[test]
fn decompiles_models_into_objects_that_compile_into_what_the_engine_reads_alike() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "round_trip")?;

  write_visual(&trees.gamedata, 1.0)?;
  write_detail(&trees.gamedata, 1.0)?;

  let decompiled: GamedataDecompileResult =
    GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;
  let compiled: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!(
    (decompiled.count_findings(), decompiled.unconverted.len()),
    (0, 0),
    "{decompiled:?}"
  );
  assert_eq!(decompiled.rules[&AssetRule::Model].written, 4);
  assert_eq!(
    (compiled.count_written(), compiled.count_findings()),
    (5, 0),
    "{compiled:?}"
  );

  // The visual loses its exporter's description, which the engine does not read.
  assert_eq!(
    GamedataComparer::compare(&Trees::search(&trees.compiled)?, &Trees::search(&trees.gamedata)?)?,
    GamedataComparison {
      identical: 4,
      equivalent: 1,
      drawn_whole: 0,
      ..GamedataComparison::default()
    }
  );

  let record: BuildRecord = BuildRecord::read(&trees.compiled)?.expect("a record");
  let reads = |unit: &str| -> Vec<String> {
    record.units[unit]
      .reads
      .iter()
      .map(|file| String::from(file.path.as_str()))
      .collect()
  };

  assert_eq!(
    reads("model:meshes/props/leaf.ogf"),
    ["objects/props/leaf.object", "objects/props/leaf.object.xrf.json"]
  );
  assert_eq!(
    reads("model:meshes/dm/leaf.dm"),
    ["objects/dm/leaf.dm.object", "objects/dm/leaf.dm.object.xrf.json"]
  );

  Ok(())
}

#[test]
fn keeps_a_model_no_object_gives_back_and_says_why() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "kept")?;
  let mut detail: DetailModel = leaf(1.0);
  let mut writer: ChunkWriter = ChunkWriter::new();

  // Vertices in an order no export gives them.
  detail.vertices.reverse();
  detail.indices = vec![3, 2, 1, 3, 1, 0];
  detail.write(&mut writer)?;
  write(&trees.gamedata, "meshes/dm/leaf.dm", &writer.into_bytes())?;

  // A type no object exports to, which the header's second byte names, after the chunk's id and size.
  let mut tree: Vec<u8> = visual(1.0)?;

  tree[9] = OgfModelType::TreeSt.to_raw();
  write(&trees.gamedata, "meshes/trees/fir.ogf", &tree)?;

  let decompiled: GamedataDecompileResult =
    GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;

  assert_eq!(
    (decompiled.count_findings(), decompiled.unconverted.len()),
    (0, 2),
    "{decompiled:?}"
  );

  let kept: Vec<&str> = decompiled.unconverted.iter().map(|file| file.path.as_str()).collect();

  assert_eq!(kept, ["meshes\\dm\\leaf.dm", "meshes\\trees\\fir.ogf"]);
  assert!(
    decompiled.unconverted[1].reason.contains("MT_TREE_ST"),
    "{decompiled:?}"
  );
  assert_eq!(
    GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?.count_findings(),
    0
  );
  assert_eq!(
    GamedataComparer::compare(&Trees::search(&trees.compiled)?, &Trees::search(&trees.gamedata)?)?.identical,
    5
  );

  Ok(())
}

#[test]
fn names_what_a_compared_model_draws_otherwise() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "compared")?;

  for root in [&trees.gamedata, &trees.compiled] {
    Trees::write(root, "meshes/broken.ogf", "no model")?;
  }

  Trees::write(&trees.compiled, "meshes/broken.ogf", "no model either")?;
  write_visual(&trees.gamedata, 1.0)?;
  write_visual(&trees.compiled, 2.0)?;

  let comparison: GamedataComparison =
    GamedataComparer::compare(&Trees::search(&trees.compiled)?, &Trees::search(&trees.gamedata)?)?;
  let reasons: Vec<&str> = comparison
    .different
    .iter()
    .filter_map(|file| file.reason.as_deref())
    .collect();

  assert_eq!(reasons.len(), 2, "{comparison:?}");
  assert!(reasons[1].starts_with("bounds "), "{reasons:?}");

  Ok(())
}

#[test]
fn compiles_an_authored_object_and_names_the_sources_that_give_no_model() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "authored")?;

  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;

  write(
    &trees.rawdata,
    "objects/props/leaf.object",
    &object(1.0)?.write_to_bytes()?,
  )?;
  Trees::write(
    &trees.rawdata,
    "objects/props/gone.object.xrf.json",
    "{\"inferred\":[]}",
  )?;
  Trees::write(&trees.rawdata, "objects/props/notes.txt", "to do")?;
  write(
    &trees.rawdata,
    "objects/levels/l01.object",
    &object(1.0)?.write_to_bytes()?,
  )?;

  let result: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;
  let refused: Vec<&str> = result.refused.iter().map(|refusal| refusal.path.as_str()).collect();

  assert!(trees.compiled.join("meshes/props/leaf.ogf").is_file());
  assert_eq!(
    refused,
    ["meshes\\props\\gone.ogf", "objects\\levels\\l01.object"],
    "{result:?}"
  );
  assert!(result.refused[0].reason.contains("gone.object"), "{result:?}");
  // Nothing tells a note from a file some script reads.
  assert!(trees.compiled.join("objects/props/notes.txt").is_file());

  Ok(())
}

#[test]
fn never_mixes_a_model_with_its_object() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "forms")?;
  let decompile = |forced: &[&str]| {
    GamedataDecompiler::decompile_opt(
      &Trees::search(&trees.gamedata)?,
      &trees.rawdata,
      &GamedataDecompileOptions {
        forced: forced.iter().map(|path| Trees::path(path)).collect(),
        ..GamedataDecompileOptions::default()
      },
    )
  };
  let sidecar: &str = "objects/props/leaf.object.xrf.json";

  write_visual(&trees.gamedata, 1.0)?;
  decompile(&[])?;
  Trees::write(&trees.rawdata, sidecar, "{\"inferred\":[]}")?;
  write_visual(&trees.gamedata, 2.0)?;

  // The object alone changes, but beside a sidecar somebody edited it is no half of theirs.
  assert_eq!(decompile(&[])?.count_written(), 0);

  let forced: GamedataDecompileResult = decompile(&["meshes/props/leaf.ogf"])?;

  assert_eq!((forced.count_written(), forced.count_findings()), (2, 0), "{forced:?}");

  // The same model kept beside its object: a compile takes neither.
  fs::create_dir_all(trees.rawdata.join("meshes/props"))?;
  fs::copy(
    trees.gamedata.join("meshes/props/leaf.ogf"),
    trees.rawdata.join("meshes/props/leaf.ogf"),
  )?;

  let compiled: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!(
    (compiled.count_written(), compiled.refused.len()),
    (3, 1),
    "{compiled:?}"
  );
  assert_eq!(compiled.refused[0].path, Trees::path("meshes\\props\\leaf.ogf"));
  assert_eq!(decompile(&[])?.refused.len(), 1);

  Ok(())
}
