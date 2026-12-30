use xrf_definition::DefinitionKey;
use xrf_dialog::{DialogInfoPortion, DialogListedFiles, DialogPartners, DialogProjectMode};
use xrf_game_definition::DefinitionWriter;
use xrf_game_facts::FactDefinition;
use xrf_ltx::Ltx;
use xrf_vfs::XraySearch;

use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;

/// Import of info portions as boolean facts, false until something gives them.
pub(crate) struct InfoPortionImport;

impl InfoPortionImport {
  /// File for facts, under a tree's `definitions`.
  const PATH: &'static str = "story/facts.ltx";

  /// Reads the info portion files that `system` lists, as the engine's id index does.
  pub(crate) fn read_listed(search: &XraySearch, system: &Ltx) -> DialogPartners {
    DialogPartners::from_listed(
      search,
      DialogProjectMode::DIALOGS_PREFIX,
      &DialogListedFiles {
        info_portions: DialogListedFiles::from_system_ltx(system)
          .unwrap_or_default()
          .info_portions,
        ..DialogListedFiles::default()
      },
    )
  }

  /// Writes a fact for each info portion of `partners`, and notes what giving one does in X-Ray that a fact does not.
  pub(crate) fn read_all(partners: &DialogPartners, notes: &mut Vec<DefinitionImportNote>) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);

    notes.extend(partners.get_findings().iter().map(|finding| {
      DefinitionImportNote::of_section(finding.subject.as_deref().unwrap_or("info_portions"), &finding.message)
    }));

    for info_portion in partners.get_info_portions().values() {
      let id: &str = info_portion.get_id();

      if let Err(problem) = DefinitionKey::check_name(id).and_then(|()| FactDefinition::check_name(id)) {
        notes.push(DefinitionImportNote::of_section(id, &format!("is left out: {problem}")));

        continue;
      }

      Self::note_consequences(info_portion, notes);
      // Every field of the fact is at its default.
      text.push(id, &DefinitionWriter::new::<FactDefinition>().finish());
    }

    text
  }

  /// Notes the info portions that giving `info_portion` takes away and the dialogs it opens.
  fn note_consequences(info_portion: &DialogInfoPortion, notes: &mut Vec<DefinitionImportNote>) {
    for (key, names, what) in [
      ("disable", info_portion.get_disables(), "takes away"),
      ("dialog", info_portion.get_dialogs(), "opens"),
    ] {
      if !names.is_empty() {
        notes.push(DefinitionImportNote::of_key(
          info_portion.get_id(),
          key,
          format!(
            "giving it also {what} {}, and setting the fact does not",
            names.join(", ")
          ),
        ));
      }
    }
  }
}
