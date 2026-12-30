//! Verification against section schemes, and of the scheme files themselves.

use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;

use crate::finding::{LtxFinding, LtxFindingKind};
use crate::project::{LtxProject, LtxProjectOptions, LtxProjectVerifyResult};

struct ConfigFile {
  name: &'static str,
  text: &'static str,
}

fn verify(name: &str, files: &[ConfigFile]) -> XrfResult<LtxProjectVerifyResult> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("schemes/{name}"))?;

  for file in files {
    xrf_fs::write(root.join(file.name), file.text)?;
  }

  let result: LtxProjectVerifyResult = LtxProject::open_at_path_opt(
    &root,
    LtxProjectOptions {
      is_with_schemes_check: true,
      ..Default::default()
    },
  )?
  .verify_entries()?;

  xrf_fs::remove_dir_all(root)?;

  Ok(result)
}

fn describe(findings: &[LtxFinding]) -> Vec<String> {
  findings
    .iter()
    .map(|finding| {
      format!(
        "{} {}",
        finding.file.as_ref().unwrap_or(&finding.entry),
        finding.get_located_message()
      )
    })
    .collect()
}

#[test]
fn a_required_field_is_checked_without_strict_and_an_undeclared_one_only_with_it() -> XrfResult {
  let result: LtxProjectVerifyResult = verify(
    "required",
    &[
      ConfigFile {
        name: "ammo.scheme.ltx",
        text: "[$open]\ncost = u32\nweight = ?f32\n[$closed]:$open\n$strict = true\n",
      },
      ConfigFile {
        name: "ammo.ltx",
        text: "[base]\ncost = 1\n[a]\n$scheme = $open\nextra = 1\n[b]\n$scheme = $closed\nextra = 1\n\
               [c]:base\n$scheme = $closed\n",
      },
    ],
  )?;

  assert_eq!(
    describe(&result.findings),
    [
      "ammo.ltx [a] cost: Required field was not provided",
      "ammo.ltx [b] extra: Unexpected field, definition is required in strict mode",
      "ammo.ltx [b] cost: Required field was not provided",
    ]
  );
  assert_eq!(result.invalid_sections, 2);

  Ok(())
}

#[test]
fn a_defect_of_a_scheme_is_reported_once_where_it_is_written_and_the_rest_is_checked() -> XrfResult {
  let result: LtxProjectVerifyResult = verify(
    "defects",
    &[
      ConfigFile {
        name: "scheme.ltx",
        text: "#include \"base.scheme.ltx\"\n#include \"ammo.scheme.ltx\"\n",
      },
      ConfigFile {
        name: "base.scheme.ltx",
        text: "[$base]\nshell_point = tuple:f32,f23\n",
      },
      ConfigFile {
        name: "ammo.scheme.ltx",
        text: "[$ammo]:$base\ncost = u32\ncost = f32\nbox_size = u8\n",
      },
      ConfigFile {
        name: "second.scheme.ltx",
        text: "[$ammo]\nweight = f99\n",
      },
      ConfigFile {
        name: "ammo.ltx",
        text: "[a]\n$scheme = $ammo\nshell_point = anything\ncost = 1.5\nbox_size = 300\n",
      },
    ],
  )?;

  assert_eq!(
    describe(&result.findings),
    [
      "base.scheme.ltx [$base] shell_point: Unknown type 'f23'",
      "ammo.scheme.ltx [$ammo] cost: The field is declared twice, on lines 2 and 3",
      "second.scheme.ltx [$ammo]: The scheme is declared in 'ammo.scheme.ltx' too",
      "second.scheme.ltx [$ammo] weight: Unknown type 'f99'",
      "ammo.ltx [a] box_size: Invalid value, unsigned 8 bit number is expected, got '300'",
    ]
  );
  assert!(result.findings.iter().all(|it| it.kind == LtxFindingKind::Scheme));

  Ok(())
}

#[test]
fn an_unreadable_scheme_file_is_one_finding_and_not_one_for_every_section_that_names_its_schemes() -> XrfResult {
  let result: LtxProjectVerifyResult = verify(
    "unreadable",
    &[
      ConfigFile {
        name: "ammo.scheme.ltx",
        text: "[$ammo\ncost = u32\n",
      },
      ConfigFile {
        name: "item.scheme.ltx",
        text: "[$item]\ncost = u32\n",
      },
      ConfigFile {
        name: "items.ltx",
        text: "[a]\n$scheme = $ammo\n[b]\n$scheme = $item\ncost = cheap\n",
      },
    ],
  )?;

  assert_eq!(result.findings.len(), 2, "{:?}", result.findings);
  assert_eq!(result.findings[0].kind, LtxFindingKind::Unreadable);
  assert_eq!(result.findings[0].entry, "ammo.scheme.ltx");
  assert_eq!(result.findings[1].section.as_deref(), Some("b"));
  assert_eq!(result.skipped_sections, 1);

  Ok(())
}

#[test]
fn a_scheme_file_two_entry_points_include_declares_its_schemes_once() -> XrfResult {
  let result: LtxProjectVerifyResult = verify(
    "shared",
    &[
      ConfigFile {
        name: "a.scheme.ltx",
        text: "#include \"shared.scheme.ltx\"\n[$a]:$shared\n",
      },
      ConfigFile {
        name: "b.scheme.ltx",
        text: "#include \"shared.scheme.ltx\"\n[$b]:$shared\n",
      },
      ConfigFile {
        name: "shared.scheme.ltx",
        text: "[$shared]\ncost = u32\n",
      },
      ConfigFile {
        name: "ammo.ltx",
        text: "[a]\n$scheme = $a\ncost = 1\n[b]\n$scheme = $b\ncost = 1\n",
      },
    ],
  )?;

  assert!(result.findings.is_empty(), "{:?}", describe(&result.findings));
  assert_eq!(result.valid_sections, 2);

  Ok(())
}

#[test]
fn fields_above_the_first_section_of_a_scheme_file_are_one_defect_and_hide_no_other() -> XrfResult {
  let result: LtxProjectVerifyResult = verify(
    "root_keys",
    &[
      ConfigFile {
        name: "ammo.scheme.ltx",
        text: "cost = u32\ncost = u32\n[$ammo]\ncost = u32\n",
      },
      ConfigFile {
        name: "ammo.ltx",
        text: "[a]\n$scheme = $missing\n",
      },
    ],
  )?;

  assert_eq!(
    describe(&result.findings),
    [
      "ammo.scheme.ltx Fields above the first section belong to no scheme",
      "ammo.ltx [a]: Required schema '$missing' definition is not found",
    ]
  );
  assert!(result.findings.iter().all(|it| it.kind == LtxFindingKind::Scheme));

  Ok(())
}
