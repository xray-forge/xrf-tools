import { defineKeybindCommand, EKeybindCommandCategory, IKeybindCommand } from "@/core/commands";

/**
 * Command that focuses the search field of the open screen.
 *
 * Only screens with a search field declare it. As a root command it would appear in Help where nothing handles it.
 */
export const FOCUS_SEARCH_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  category: EKeybindCommandCategory.NAVIGATION,
  chords: ["mod+k", "/"],
  description: "Puts the caret in the search field of the surface that is open.",
  id: "search/focus-field",
  label: "Focus search",
});
