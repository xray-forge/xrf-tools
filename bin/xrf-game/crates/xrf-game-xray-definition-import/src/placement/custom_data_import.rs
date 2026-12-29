use xrf_game_config::ConfigFile;
use xrf_game_definition::DefinitionWriter;
use xrf_game_state::StoryObject;
use xrf_ltx::Section;

use crate::import::definition_import_note::DefinitionImportNote;

/// Import of a placed object's custom data: the config of its own, and the story id in it.
pub(crate) struct CustomDataImport;

impl CustomDataImport {
  /// Starts of a comment.
  const COMMENTS: [&'static str; 2] = [";", "//"];

  /// Line of a config that says nothing, which keeps out the file of the object's entity.
  const NOTHING: &'static str = "\"[none]\"";

  /// Writes the story id and the lines of `text` to `placement`, of the header `header`, without its comments and the
  /// section that gives the story id. A text that does not parse, or has a quote, which a line of a definition cannot
  /// hold, is noted and left out.
  ///
  /// An object in a spawn never reads the file that its `section` names, so one without lines says so.
  pub(crate) fn write(
    placement: &mut DefinitionWriter,
    header: &str,
    text: &str,
    section: &Section,
    notes: &mut Vec<DefinitionImportNote>,
  ) {
    let kept: Vec<String> = Self::read_lines(placement, header, text, notes);

    if !kept.is_empty() {
      placement.write("custom_data", kept.join(", "));
    } else if section.get("custom_data").is_some_and(|file| !file.trim().is_empty()) {
      placement.write("custom_data", Self::NOTHING);
    }
  }

  /// Writes the story id of `text` to `placement`, and returns its other lines as a definition quotes them.
  fn read_lines(
    placement: &mut DefinitionWriter,
    header: &str,
    text: &str,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Vec<String> {
    let lines: Vec<&str> = text
      .lines()
      .map(Self::strip_comment)
      .filter(|line| !line.is_empty())
      .collect();
    let mut leave_out = |reason: &str| {
      notes.push(DefinitionImportNote::of_key(
        header,
        "custom_data",
        format!("is left out: {reason}"),
      ));

      Vec::new()
    };
    let config: ConfigFile = match ConfigFile::parse(header, text) {
      Ok(config) => config,
      Err(error) => return leave_out(&format!("it does not parse: {error}")),
    };

    if let Some(story_id) = StoryObject::read_story_id(&config) {
      placement.write("story_id", story_id.as_str());
    }

    if lines.iter().any(|line| line.contains('"')) {
      return leave_out("it has a quote, which a definition cannot hold");
    }

    let mut is_story: bool = false;

    lines
      .into_iter()
      .filter(|line| {
        if let Some(section) = line.strip_prefix('[') {
          is_story = section
            .split_once(']')
            .is_some_and(|(name, _)| name.trim().eq_ignore_ascii_case(StoryObject::SECTION));
        }

        !is_story
      })
      .map(|line| format!("\"{line}\""))
      .collect()
  }

  fn strip_comment(line: &str) -> &str {
    let end: usize = Self::COMMENTS
      .iter()
      .filter_map(|start| line.find(start))
      .min()
      .unwrap_or(line.len());

    line[..end].trim()
  }
}
