use std::fmt::Write;

use xrf_game_wire::{GameAvailability, GameReadDescription};

use crate::docs::entry::game_docs_argument::GameDocsArgument;
use crate::docs::game_docs_text::GameDocsText;

/// Page of the reads the control endpoint answers.
pub(crate) struct GameReadsPage;

impl GameReadsPage {
  const INTRODUCTION: &'static str = "# Bridge reads

What a tool can read from a running game over the bridge, with `game_read`. Every run answers them, paused or not.
";

  pub(crate) fn write(reads: &[GameReadDescription]) -> String {
    let mut page: String = String::from(Self::INTRODUCTION);

    for GameReadDescription { name, about, input } in reads {
      // Writing to a `String` never fails.
      let _ = write!(
        page,
        "\n## `{name}` {{#{name}}}\n\n{}\n",
        GameDocsText::format_about(about, GameAvailability::Release)
      );

      page.extend(
        GameDocsArgument::list(input)
          .iter()
          .map(|argument| argument.create_entry(name).write(3)),
      );
    }

    page
  }
}
