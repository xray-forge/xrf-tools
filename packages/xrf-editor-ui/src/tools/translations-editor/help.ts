import { EToolId, IToolHelp } from "@/core/routing/tool";

export const TRANSLATIONS_EDITOR_HELP: IToolHelp = {
  summary:
    "Compare localization tables across languages and edit target text beside a reference language. " +
    "Open authored project sources or the per-language tables shipped with game data.",
  workflow: [
    "Choose the root containing the translations and check `Layout`: `Project sources` for multi-language JSON, " +
      "or `Game data` for a text directory with language subdirectories.",
    "Open the project, choose a file and the reference and target languages, then filter by id or text if needed.",
    "Edit cells in the target column. Review reported problems and any character encoding errors on edited cells.",
    "Undo and redo edits from the toolbar, the Edit menu or the keyboard; each shows the cell it changed. " +
      "Use `Save translations` to write every changed file.",
  ],
  nuances: [
    "The root can be project sources, a gamedata tree, or an installation. The suggested layout is detected from " +
      "the path, but you can change it before opening; that choice determines what a save writes.",
    "`not translated` marks an absent value. It is different from a translation whose text is empty.",
    "Edits stay pending until saved. Target text is checked for characters the language's code page cannot " +
      "represent and for a length the game's XML reader cannot load. Game data is read in the code page the game " +
      "draws each language in, whatever a file declares, since shipped files often declare the wrong one.",
    "Saving writes every changed file together, or none of them: a save is refused when a file it writes changed " +
      "on disk since the project read it, and the edits stay unsaved. Undo reaches past a save.",
    "The Problems panel reports issues found while reading the project; a clean read does not mean every id " +
      "has been translated into every language.",
  ],
  limitations: [
    "The table edits target text for existing ids; it does not provide controls to rename ids or create source files.",
    "Saving project sources does not build the per-language game output. Use the translations builder to compile JSON sources.",
  ],
  relatedTools: [EToolId.TRANSLATIONS_VERIFIER, EToolId.TRANSLATIONS_BUILDER, EToolId.TRANSLATIONS_PARSER],
};
