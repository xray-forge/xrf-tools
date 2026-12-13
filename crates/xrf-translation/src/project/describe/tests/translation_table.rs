use xrf_testing::GeneratedResources;
use xrf_vfs::XraySearch;

use crate::project::describe::translation_table::TranslationTable;
use crate::project::tests::fixtures::{roots, table};

fn open(root: &str) -> XraySearch {
  roots(root).to_search_plan().unwrap().open().unwrap()
}

#[test]
fn merges_one_language_directory() {
  let root: &str = "translation_table/merge";

  GeneratedResources::write(&format!("{root}/eng/st_items.xml"), table("st_bread", "Bread"))
    .expect("Expected a written test file");
  GeneratedResources::write(&format!("{root}/eng/st_weapons.xml"), table("st_ak", "AK-74"))
    .expect("Expected a written test file");
  GeneratedResources::write(&format!("{root}/rus/st_items.xml"), table("st_bread", "Hleb"))
    .expect("Expected a written test file");

  let strings: TranslationTable = TranslationTable::read_in(&open(root), "eng", "eng").unwrap();

  assert_eq!(strings.len(), 2);
  assert_eq!(strings.get("st_bread"), Some("Bread"));
  assert_eq!(strings.get("st_ak"), Some("AK-74"));
  assert_eq!(strings.get("st_missing"), None);
}

#[test]
fn leaves_out_nested_tables_and_keeps_the_last_repeat() {
  let root: &str = "translation_table/nested";

  GeneratedResources::write(&format!("{root}/eng/a.xml"), table("st_dup", "first"))
    .expect("Expected a written test file");
  GeneratedResources::write(&format!("{root}/eng/b.xml"), table("st_dup", "last"))
    .expect("Expected a written test file");
  GeneratedResources::write(&format!("{root}/eng/deeper/c.xml"), table("st_nested", "never"))
    .expect("Expected a written test file");
  GeneratedResources::write(&format!("{root}/eng/broken.xml"), "<string_table><string")
    .expect("Expected a written test file");

  let strings: TranslationTable = TranslationTable::read_in(&open(root), "eng", "eng").unwrap();

  assert_eq!(strings.get("st_dup"), Some("last"));
  assert_eq!(strings.get("st_nested"), None);
}
