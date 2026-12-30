use std::path::PathBuf;

use xrf_cli_core::command::CommandResult;
use xrf_cli_core::command::command_testing::run_command;
use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;

use crate::export_blender_template::ExportBlenderTemplateCommand;
use crate::export_blender_template::stored_zip::StoredZip;

#[test]
fn writes_an_archive_whose_list_leads_to_the_file() -> XrfResult {
  let zip: Vec<u8> = StoredZip::render("a/b.py", b"text")?;
  let read = |at: usize| u32::from_le_bytes([zip[at], zip[at + 1], zip[at + 2], zip[at + 3]]) as usize;
  let end: usize = zip.len() - 22;
  let list: usize = read(end + 16);

  assert_eq!(read(end), 0x0605_4B50);
  assert_eq!((read(end + 12), list), (end - list, 30 + 6 + 4));
  assert_eq!(read(list), 0x0201_4B50);
  // The checksum of the text, as `crc32` gives it, and its two sizes.
  assert_eq!((read(list + 16), read(list + 20), read(list + 24)), (0x3B8B_A7C7, 4, 4));
  assert_eq!(&zip[list + 46..end], b"a/b.py");
  assert_eq!(&zip[30..list], b"a/b.pytext");

  Ok(())
}

#[test]
fn does_not_replace_a_file_unless_forced() -> XrfResult {
  let path: PathBuf = GeneratedResources::create_dir("model-export-blender-template")?.join("template.zip");
  let export = |extra: &[&str]| -> CommandResult {
    let mut arguments: Vec<String> = vec![
      String::from("export-blender-template"),
      String::from("--dest"),
      path.display().to_string(),
    ];

    arguments.extend(extra.iter().map(|it| String::from(*it)));

    run_command(&ExportBlenderTemplateCommand, &arguments)
  };

  assert!(export(&[]).is_ok());
  assert!(export(&[]).is_err());
  assert!(export(&["--force"]).is_ok());

  Ok(())
}
