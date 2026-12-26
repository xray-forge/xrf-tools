use crate::file::config_file::ConfigFile;
use crate::file::section_definition_check::SectionDefinitionCheck;
use crate::issue::config_issue::ConfigIssue;

#[test]
fn warns_once_of_all_the_sections_of_a_kind_nothing_defines() {
  let system: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[bread]\nclass = FOOD\n[tea]\nclass = FOOD\n[soup]\nclass = FOOD\n[box]\nclass = BOX\n[tables]\nsize = 1\n",
  )
  .expect("the configs");
  let check = |defined: &[&str]| -> Option<ConfigIssue> {
    SectionDefinitionCheck {
      kind: "food",
      effect: "nobody eats it",
    }
    .run(&system, |class| class == "FOOD", |section| defined.contains(&section))
  };
  let warning: ConfigIssue = check(&["tea"]).expect("a warning");

  assert_eq!(warning.section.as_deref(), Some("bread"));
  assert_eq!(
    warning.message,
    "has no food definition, as 2 of the 3 food sections have none, so nobody eats it"
  );
  assert_eq!(check(&["bread", "soup", "tea"]), None);
}
