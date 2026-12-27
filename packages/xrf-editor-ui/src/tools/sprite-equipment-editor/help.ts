import { EToolId, IToolHelp } from "@/core/routing/tool";

export const SPRITE_EQUIPMENT_EDITOR_HELP: IToolHelp = {
  summary:
    "Inspect an equipment sprite alongside the configuration that maps inventory items to its cells. " +
    "Make the sheet anew from the items' models and compare it with the one in use, or rebuild it from loose icons.",
  workflow: [
    "Choose the equipment `.dds` and the `system.ltx` that describes its icons.",
    "Choose `LTX` for standard configuration rules or `DLTX` for patch rules, then select `Open`.",
    "Use the grid and zoom controls to inspect the sheet. Select a cell to see the sections using it.",
    "Open `New sheet` to draw every item from its model. Compare the new sheet with the open one slot by slot, then " +
      "save it as a `.dds` or a `.png`.",
    "Pick an item and open `Icon` to turn and light its model. Change as many items as needed, then select `Save` " +
      "to write them all into their configs at once.",
    "Drag a slot to move its item, or select one and use `Paste picture` to give it the clipboard's picture.",
    "After editing loose icons outside the application, use `Repack sprite` and confirm the displayed source and output.",
  ],
  nuances: [
    "A new sheet needs the inventory sheet of a game folder, opened with that folder's configs. It is kept until it is " +
      "saved, discarded or made again, and nothing is written before it is saved.",
    "Each slot of a new sheet shows the look most of its items share. Where there is none, or no item has a model, it " +
      "keeps the old picture and the panel says why.",
    "Every change is a step of `Undo` and `Redo`, which pick the item it changed, also past a save. Items changed " +
      "and not saved are marked in `Sprites`.",
    "An icon's settings are written into the section the item names where that section draws it alone, else into a " +
      "new section beside it. Items inheriting from it are drawn as it is, on screen and in the game.",
    "A new sheet draws items as they are changed, saved or not, and draws them again once a change rests.",
    "A picture file of the item's own is shown in place of its model, whatever the settings say.",
    "A finer new sheet needs its cell size in the configs, and only engines that read it can show the sheet.",
    "Opening reads the sprite and configuration without writing either file.",
    "Repack looks for a sibling directory named after the sprite without its extension: " +
      "`ui_icon_equipment.dds` uses `ui_icon_equipment`. The action is unavailable when that source is absent.",
    "Repack uses the open project's system configuration and DLTX choice, then reloads the rebuilt sprite.",
    "Several sections can share one cell, so cell details may list more than one item.",
  ],
  limitations: [
    "Icons cannot be painted here. Paint one in an image editor, then paste it over its slot.",
    "Archived configs and `DLTX` patches cannot be saved into, and a save writes nothing where a config changed since " +
      "it was read. Settings saved into a built game folder are lost with " +
      "the next build, so save them into the configs it is built from.",
    "Repack overwrites the open DDS and has no undo. Use the equipment sprite packer to choose another output path.",
  ],
  relatedTools: [EToolId.SPRITE_EQUIPMENT_PACKER, EToolId.CONFIGS_EXPLORER],
};
