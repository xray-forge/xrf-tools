//! Verification against schemas, and of the schema files themselves.

use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_ltx_schema::LtxSchemaReader;
use xrf_testing::GeneratedResources;

use crate::finding::{LtxFinding, LtxFindingKind};
use crate::project::{LtxProject, LtxProjectVerifyResult};

struct ConfigFile {
  name: &'static str,
  text: &'static str,
}

fn verify(name: &str, files: &[ConfigFile]) -> XrfResult<LtxProjectVerifyResult> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("schemas/{name}"))?;

  for file in files {
    xrf_fs::write(root.join(file.name), file.text)?;
  }

  let result: LtxProjectVerifyResult = LtxProject::open_at_path(&root)?.verify_entries()?;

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
fn a_section_is_checked_against_its_schema_and_every_schema_file_is_read() -> XrfResult {
  let result: LtxProjectVerifyResult = verify(
    "sections",
    &[
      ConfigFile {
        name: "ammo.schema.ltx",
        text: "[$open]\ncost = u32\nweight = ?f32\n* = any\n[$closed]:$common\ncost = u32\n",
      },
      ConfigFile {
        name: "common.schema.ltx",
        text: "[$common]\nname = ?string\n",
      },
      ConfigFile {
        name: "including.schema.ltx",
        text: "#include \"ammo.ltx\"\n",
      },
      ConfigFile {
        name: "ammo.ltx",
        text: "[base]\ncost = 1\n[a]\n$schema = $open\nextra = 1\n[closed@b]\nextra = 1\n\
               [c]:base\n$schema = $closed\nname = c\n",
      },
    ],
  )?;

  assert_eq!(
    describe(&result.findings),
    [
      "including.schema.ltx Line 1: a schema file includes no other: all of them are read together",
      "ammo.ltx [a] cost: is missing",
      "ammo.ltx [closed@b] extra: is not in the schema",
      "ammo.ltx [closed@b] cost: is missing",
    ]
  );
  assert_eq!(result.total_files, 1);
  assert_eq!(
    (result.skipped_sections, result.valid_sections, result.invalid_sections),
    (1, 1, 2)
  );

  Ok(())
}

#[test]
fn a_config_that_includes_a_schema_file_is_told_so_once_for_each_include() -> XrfResult {
  let result: LtxProjectVerifyResult = verify(
    "included",
    &[
      ConfigFile {
        name: "items.ltx",
        text: "#include \"s*.ltx\"\n#include \"names.ltx\"\n[a]\n",
      },
      ConfigFile {
        name: "s1.schema.ltx",
        text: "[$s1]\ncost = u32\n",
      },
      ConfigFile {
        name: "s2.schema.ltx",
        text: "[$s2]\ncost = u32\n",
      },
      ConfigFile {
        name: "names.ltx",
        text: "[b]\n",
      },
    ],
  )?;

  assert_eq!(
    describe(&result.findings),
    ["items.ltx Include 's*.ltx' reaches the schema file 's1.schema.ltx', which no config includes"]
  );
  assert_eq!(result.findings[0].kind, LtxFindingKind::Include);

  Ok(())
}

#[test]
fn a_schema_file_that_is_no_text_is_unreadable_as_a_config_is() {
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();

  reader.add_unreadable("a.schema.ltx", "is gone");

  let findings: Vec<LtxFinding> = reader.read().issues.iter().map(LtxFinding::from_schema_issue).collect();

  assert_eq!(findings, [LtxFinding::new_unreadable("a.schema.ltx", "is gone")]);
}

#[test]
fn a_mistake_in_a_schema_is_reported_once_where_it_is_written_and_the_rest_is_checked() -> XrfResult {
  let result: LtxProjectVerifyResult = verify(
    "defects",
    &[
      ConfigFile {
        name: "base.schema.ltx",
        text: "[$base]\nshell_point = { tuple = [f32, f23] }\n",
      },
      ConfigFile {
        name: "ammo.schema.ltx",
        text: "#include \"absent.ltx\"\n[$ammo]:$base\ncost = u32\nbox_size = u8\n",
      },
      ConfigFile {
        name: "ammo.ltx",
        text: "[a]\n$schema = $ammo\nshell_point = anything\ncost = 1.5\nbox_size = 300\n",
      },
    ],
  )?;

  assert_eq!(
    describe(&result.findings),
    [
      "ammo.schema.ltx Line 1: a schema file includes no other: all of them are read together",
      "base.schema.ltx [$base] shell_point: 'f23' is no type; did you mean 'f32'?",
      "ammo.ltx [a] cost: '1.5' is no whole number from 0 to 4294967295",
      "ammo.ltx [a] box_size: '300' is no whole number from 0 to 255",
    ]
  );
  assert!(result.findings.iter().all(|it| it.kind == LtxFindingKind::Schema));

  Ok(())
}

#[test]
fn a_schema_file_that_does_not_read_costs_only_the_sections_that_name_its_schemas() -> XrfResult {
  let result: LtxProjectVerifyResult = verify(
    "unreadable",
    &[
      ConfigFile {
        name: "ammo.schema.ltx",
        text: "[$ammo\ncost = u32\n",
      },
      ConfigFile {
        name: "item.schema.ltx",
        text: "[$item]\ncost = u32\n",
      },
      ConfigFile {
        name: "items.ltx",
        text: "[a]\n$schema = $ammo\n[b]\n$schema = $item\ncost = cheap\n",
      },
    ],
  )?;

  assert_eq!(result.findings.len(), 2, "{:?}", describe(&result.findings));
  assert_eq!(result.findings[0].entry, "ammo.schema.ltx");
  assert!(
    result.findings[0].message.starts_with("Line 1: "),
    "{:?}",
    result.findings
  );
  assert_eq!(result.findings[1].section.as_deref(), Some("b"));
  assert_eq!(result.skipped_sections, 1);

  Ok(())
}
