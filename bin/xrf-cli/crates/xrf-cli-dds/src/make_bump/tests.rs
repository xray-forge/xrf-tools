//! Tests what `dds make-bump` generates from a height map and reports about the gloss.

use std::path::PathBuf;

use serde_json::Value;
use xrf_cli_core::command::CommandResult;
use xrf_cli_core::command::command_testing::run_command_for_result;
use xrf_dds::{DdsFile, DxgiFormat};
use xrf_image::{Rgba, RgbaImage};
use xrf_testing::GeneratedResources;

use crate::make_bump::command::MakeBumpCommand;

fn height(case: &str) -> CommandResult<PathBuf> {
  let path: PathBuf = GeneratedResources::path(&format!("dds_make_bump/{case}/height.png"));

  xrf_fs::create_dir_all(path.parent().expect("case directory"))?;

  RgbaImage::from_fn(16, 16, |_, y| {
    let level: u8 = (y * 16) as u8;

    Rgba([level, level, level, u8::MAX])
  })
  .save(&path)
  .expect("Expect the height map to be written");

  Ok(path)
}

fn run(case: &str, arguments: &[&str]) -> CommandResult<(PathBuf, Value)> {
  let source: PathBuf = height(case)?;
  let destination: PathBuf = source.with_file_name("act_wall");

  let mut command: Vec<String> = vec![
    String::from("make-bump"),
    source.display().to_string(),
    String::from("-d"),
    destination.display().to_string(),
  ];

  command.extend(arguments.iter().map(|it| (*it).to_owned()));
  command.extend([String::from("--force"), String::from("--json")]);

  let result: Value = run_command_for_result(&MakeBumpCommand, &command)?.expect("Expect a reported result");

  Ok((destination, result))
}

#[test]
fn writes_both_halves_beside_the_texture_they_belong_to() -> CommandResult {
  let (destination, report) = run("pair", &[])?;

  let bump: PathBuf = destination.with_file_name("act_wall_bump.dds");
  let companion: PathBuf = destination.with_file_name("act_wall_bump#.dds");

  assert!(bump.is_file() && companion.is_file());
  assert!(
    report["bump"]
      .as_str()
      .is_some_and(|it| it.ends_with("act_wall_bump.dds"))
  );
  assert!(
    report["companion"]
      .as_str()
      .is_some_and(|it| it.ends_with("act_wall_bump%23.dds") || it.ends_with("act_wall_bump#.dds"))
  );

  // The SDK writes both files as DXT5 with a mip chain.
  assert_eq!(DdsFile::read_from_path(&bump)?.metadata().mipmap_levels, 5);
  assert_eq!(DdsFile::read_from_path(&companion)?.metadata().mipmap_levels, 5);
  assert_eq!(report["format"], "BC3 (DXT5)");
  assert_eq!(report["compatibility"][0]["support"], "supported");

  Ok(())
}

#[test]
fn writes_a_bc7_pair_and_says_dx9_cannot_load_it() -> CommandResult {
  let (destination, report) = run("bc7", &["--format", "bc7", "--quality", "fast"])?;

  for half in ["act_wall_bump.dds", "act_wall_bump#.dds"] {
    assert_eq!(
      DdsFile::read_from_path(destination.with_file_name(half))?
        .metadata()
        .dx10_format,
      Some(DxgiFormat::BC7_UNorm)
    );
  }

  assert_eq!(report["format"], "BC7");

  let compatibility = report["compatibility"]
    .as_array()
    .expect("Expect one answer per renderer");

  assert_eq!(compatibility[0]["renderer"], "DX9");
  assert_eq!(compatibility[0]["support"], "unsupported");
  assert_eq!(compatibility[1]["support"], "supported");
  assert_eq!(compatibility[2]["support"], "unverified");

  Ok(())
}

#[test]
fn replaces_either_half_only_when_forced() -> CommandResult {
  for (case, half) in [
    ("existing_bump", "act_wall_bump.dds"),
    ("existing_companion", "act_wall_bump#.dds"),
  ] {
    let directory: PathBuf = GeneratedResources::path(&format!("dds_make_bump/{case}"));

    // The other half may be left by an earlier run.
    if directory.exists() {
      xrf_fs::remove_dir_all(&directory)?;
    }

    let source: PathBuf = height(case)?;
    let kept: PathBuf = source.with_file_name(half);

    xrf_fs::write(&kept, b"kept")?;

    // The height map is missing, so this refusal comes before it is read.
    let error: String = run_command_for_result(
      &MakeBumpCommand,
      &[
        String::from("make-bump"),
        source.with_file_name("missing.png").display().to_string(),
        String::from("-d"),
        source.with_file_name("act_wall").display().to_string(),
      ],
    )
    .expect_err("Expect the existing half to stop the run")
    .to_string();

    assert!(error.contains("already holds what this run writes"), "got: {error}");
    assert_eq!(xrf_fs::read(&kept)?, b"kept", "{half}");

    run(case, &[])?;

    assert_eq!(DdsFile::read_from_path(&kept)?.metadata().width, 16, "{half}");
  }

  Ok(())
}

#[test]
fn refuses_a_format_without_a_full_alpha_channel() -> CommandResult {
  // The pair keeps the normal's `x` and the height in alpha, which BC1 stores in one bit and BC2 in four.
  assert!(run("bc1", &["--format", "bc1"]).is_err());

  Ok(())
}

#[test]
fn reports_the_gloss_it_was_given() -> CommandResult {
  let (_, report) = run("gloss", &["--gloss-constant", "0.75"])?;

  assert!(
    report["glossPower"].as_f64().is_some_and(|it| (it - 0.75).abs() < 0.01),
    "got {}",
    report["glossPower"]
  );
  assert_eq!(report["isGlossTooDark"], false);

  Ok(())
}

#[test]
fn a_gloss_too_dark_is_a_verdict_and_not_a_failure() -> CommandResult {
  // The SDK returns -1000 for a dark gloss and still keeps the files.
  let (destination, report) = run("dark", &["--gloss-constant", "0.05"])?;

  assert_eq!(report["isGlossTooDark"], true);
  assert!(destination.with_file_name("act_wall_bump.dds").is_file());

  Ok(())
}

#[test]
fn refuses_a_gloss_outside_the_range_a_gloss_is_measured_in() -> CommandResult {
  assert!(run("invalid", &["--gloss-constant", "4"]).is_err());

  Ok(())
}
