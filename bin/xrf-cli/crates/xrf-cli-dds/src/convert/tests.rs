//! Tests what `dds convert` writes and reports.

use std::path::{Path, PathBuf};

use serde_json::Value;
use xrf_cli_core::command::CommandResult;
use xrf_cli_core::command::command_testing::run_command_for_result;
use xrf_dds::{DdsEncoding, DdsFile, DdsMipChain, DdsMipmaps, ImageFormat, Quality};
use xrf_image::{ImageFileReader, Rgba, RgbaImage};
use xrf_testing::GeneratedResources;

use crate::convert::command::ConvertCommand;

fn source(case: &str) -> CommandResult<PathBuf> {
  let path: PathBuf = GeneratedResources::path(&format!("dds_convert/{case}/source.dds"));

  xrf_fs::create_dir_all(path.parent().expect("case directory"))?;

  let base: RgbaImage = RgbaImage::from_fn(32, 32, |x, y| {
    Rgba([(x * 7 + y * 13) as u8, (x * 31 + y * 3) as u8, (x * 17) as u8, u8::MAX])
  });

  DdsEncoding::new(ImageFormat::Rgba8Unorm, Quality::Fast)
    .encode(&DdsMipChain::build(base, DdsMipmaps::Disabled)?)?
    .write_to_path(&path)?;

  Ok(path)
}

fn picture(case: &str, name: &str, width: u32, height: u32) -> CommandResult<PathBuf> {
  let path: PathBuf = GeneratedResources::path(&format!("dds_convert/{case}/{name}"));

  xrf_fs::create_dir_all(path.parent().expect("case directory"))?;

  RgbaImage::from_fn(width, height, |x, y| {
    Rgba([(x * 7) as u8, (y * 13) as u8, (x * 3 + y * 5) as u8, u8::MAX])
  })
  .save(&path)
  .expect("Expect the picture to be written");

  Ok(path)
}

fn run(case: &str, arguments: &[&str]) -> CommandResult<(PathBuf, Value)> {
  convert(&source(case)?, arguments)
}

fn convert(source: &Path, arguments: &[&str]) -> CommandResult<(PathBuf, Value)> {
  let destination: PathBuf = source.with_file_name("out.dds");

  let mut command: Vec<String> = vec![
    String::from("convert"),
    source.display().to_string(),
    String::from("-d"),
    destination.display().to_string(),
  ];

  command.extend(arguments.iter().map(|it| (*it).to_owned()));
  command.extend([String::from("--force"), String::from("--json")]);

  let result: Value = run_command_for_result(&ConvertCommand, &command)?.expect("Expect a reported result");

  Ok((destination, result))
}

#[test]
fn writes_the_requested_format_and_prices_it() -> CommandResult {
  let (destination, report) = run("written", &["--format", "bc3"])?;

  assert_eq!(report["written"]["format"], "BC3 (DXT5)");
  assert_eq!(report["mipmapLevels"], 6, "expect a chain unless one is refused");
  assert_eq!(report["width"], 32);

  assert!(report["written"]["psnr"].as_f64().is_some_and(|psnr| psnr > 0.0));
  assert!(report["written"]["gpuBytes"].as_u64().is_some_and(|bytes| bytes > 0));

  assert_eq!(report["candidates"].as_array().map(Vec::len), Some(0));

  assert_eq!(
    DdsFile::read_from_path(&destination)?.metadata().mipmap_levels,
    6,
    "expect the file on disk to carry what the report claims"
  );

  Ok(())
}

#[test]
fn writing_without_a_chain_leaves_only_the_base() -> CommandResult {
  let (_, report) = run("flat", &["--format", "bc1", "--no-mipmaps"])?;

  assert_eq!(report["mipmapLevels"], 1);

  Ok(())
}

#[test]
fn comparing_weighs_every_other_candidate_against_the_same_levels() -> CommandResult {
  let (_, report) = run("compared", &["--format", "bc3", "--compare"])?;
  let candidates = report["candidates"].as_array().expect("Expect the other candidates");

  assert_eq!(candidates.len(), 4);
  assert!(
    candidates.iter().all(|it| it["format"] != "BC3 (DXT5)"),
    "expect the written format to be reported once, not twice"
  );

  // Uncompressed loses nothing and is the largest.
  let uncompressed = candidates
    .iter()
    .find(|it| it["format"] == "RGBA8")
    .expect("Expect RGBA8 among the candidates");

  assert!(
    uncompressed["psnr"].is_null(),
    "expect no loss where nothing is compressed"
  );
  assert!(uncompressed["gpuBytes"].as_u64() > report["written"]["gpuBytes"].as_u64());

  Ok(())
}

#[test]
fn every_candidate_says_which_renderer_paths_load_it() -> CommandResult {
  let (_, report) = run("compatibility", &["--format", "bc7"])?;
  let compatibility = report["written"]["compatibility"]
    .as_array()
    .expect("Expect a renderer table");

  // BC7 is not supported by every renderer, and GL support is unverified.
  assert_eq!(compatibility.len(), 3);
  assert_eq!(compatibility[0]["renderer"], "DX9");
  assert_eq!(compatibility[0]["support"], "unsupported");
  assert_eq!(compatibility[1]["support"], "supported");
  assert_eq!(compatibility[2]["support"], "unverified");

  Ok(())
}

#[test]
fn encodes_a_picture_by_its_extension() -> CommandResult {
  for name in ["map.png", "map.TGA", "map.bmp"] {
    let source: PathBuf = picture("picture", name, 16, 8)?;
    let (destination, report) = convert(&source, &["--format", "rgba8"])?;

    assert_eq!(report["mipmapLevels"], 5, "{name}");
    assert_eq!(
      DdsFile::read_from_path(&destination)?.decode_rgba(0)?,
      ImageFileReader::read_rgba(&source)?,
      "expect an uncompressed texture to hold the pixels of {name}"
    );
  }

  Ok(())
}

#[test]
fn keeps_the_size_of_a_picture_that_ends_inside_a_block() -> CommandResult {
  let source: PathBuf = picture("cut", "map.png", 30, 17)?;
  let (destination, _) = convert(&source, &["--format", "bc7", "--quality", "fast"])?;

  assert_eq!(
    DdsFile::read_from_path(&destination)?.decode_rgba(0)?.dimensions(),
    (30, 17)
  );

  Ok(())
}

#[test]
fn refuses_a_source_whose_extension_names_no_picture() -> CommandResult {
  let source: PathBuf = picture("unknown", "map.png", 8, 8)?;
  let renamed: PathBuf = source.with_extension("webp");

  xrf_fs::copy(&source, &renamed)?;

  let error: String = convert(&renamed, &["--format", "bc1"])
    .expect_err("Expect no decoder for WebP")
    .to_string();

  assert!(error.contains("map.webp"), "got: {error}");

  Ok(())
}

#[test]
fn refuses_to_write_over_the_picture_it_reads_even_when_forced() -> CommandResult {
  let source: PathBuf = picture("itself", "map.png", 8, 8)?;
  let before: Vec<u8> = xrf_fs::read(&source)?;

  assert!(
    run_command_for_result(
      &ConvertCommand,
      &[
        String::from("convert"),
        source.display().to_string(),
        String::from("-d"),
        source.display().to_string(),
        String::from("--format"),
        String::from("bc1"),
        String::from("--force"),
      ],
    )
    .is_err()
  );
  assert_eq!(xrf_fs::read(&source)?, before);

  Ok(())
}

#[test]
fn replaces_an_existing_file_only_when_forced() -> CommandResult {
  let source: PathBuf = source("existing")?;
  let destination: PathBuf = source.with_file_name("out.dds");

  xrf_fs::write(&destination, b"kept")?;

  // The source is missing, so this refusal comes before it is read.
  let error: String = run_command_for_result(
    &ConvertCommand,
    &[
      String::from("convert"),
      source.with_file_name("missing.dds").display().to_string(),
      String::from("-d"),
      destination.display().to_string(),
      String::from("--format"),
      String::from("bc1"),
    ],
  )
  .expect_err("Expect the existing file to stop the run")
  .to_string();

  assert!(error.contains("already holds what this run writes"), "got: {error}");
  assert_eq!(xrf_fs::read(&destination)?, b"kept");

  convert(&source, &["--format", "bc1"])?;

  assert_eq!(DdsFile::read_from_path(&destination)?.metadata().width, 32);

  Ok(())
}

#[test]
fn refuses_a_format_it_has_no_encoder_for() -> CommandResult {
  let source: PathBuf = source("refused")?;

  assert!(
    run_command_for_result(
      &ConvertCommand,
      &[
        String::from("convert"),
        source.display().to_string(),
        String::from("-d"),
        source.with_file_name("out.dds").display().to_string(),
        String::from("--format"),
        String::from("bc4"),
      ],
    )
    .is_err(),
    "expect a format outside the candidate list to be a usage error"
  );

  Ok(())
}
