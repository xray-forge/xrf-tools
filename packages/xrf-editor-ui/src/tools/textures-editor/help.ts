import { EToolId, IToolHelp } from "@/core/routing/tool";

export const TEXTURES_EDITOR_HELP: IToolHelp = {
  summary:
    "Edit a texture and its `thm` descriptor, compare encoding formats, preview a chosen conversion and generate " +
    "its bump pair. Descriptor changes and a chosen encoding are written on Save; bump generation writes its " +
    "output files immediately.",
  workflow: [
    "Open one `.dds` texture or its `.thm` descriptor. Use `Also search in` when referenced assets live elsewhere.",
    "Edit the `X-Ray descriptor` panel, which offers a new descriptor when the texture has none.",
    "Change what you came to change. `Primary` holds what the engine reads at load time; `Authoring metadata` holds " +
      "everything only the converter reads, which is most of a descriptor.",
    "In `Formats`, use `Weigh formats` to compare candidates, then choose an encoding to preview it beside the original.",
    "Use `Bump` to generate a bump pair from a height map and optional normal and gloss inputs.",
    "Undo and Redo step through every field change and encoding choice, past a save too; the changed field is " +
      "marked in `X-Ray descriptor`. `Save` writes what is unsaved. `Discard` puts every field and the texture back to " +
      "what the files say, as one step Undo takes back.",
    "`Save as…` saves your changes to a copy under a new texture name and opens the copy. The original is not changed.",
  ],
  nuances: [
    "A texture with no `.thm` is the normal case, not an error: most textures have none. Saving one authors it, " +
      "starting from the defaults the SDK begins a new descriptor at.",
    "The form sends the fields you can edit, never the whole file. A save applies them onto the descriptor as it is " +
      "on disk, so the thumbnail and any chunk this reader does not model survive untouched - a descriptor read and " +
      "written back is byte for byte the file it was.",
    "A value no version of the SDK ever named is shown as `Unknown` with its number and can be saved back as it was. " +
      "Dropping it to the first entry of a list is how an editor quietly corrupts somebody else's descriptor.",
    "A flag toggle changes one bit. Bits the SDK never named, which another tool may have written, are left exactly " +
      "as they were.",
    "Width and height are read from the `dds` header and shown read-only. The descriptor carries its own copy, which " +
      "a converter refreshed and a hand-edited file may have wrong; the save copies the header's in.",
    "The save refuses a file that changed on disk since it was read, naming it and asking for a reload. The descriptor " +
      "and the texture are written as one commit, so either both change or neither does.",
    "Undo past a save that re-encoded the texture, then Save, writes back the pixels the texture had before, byte " +
      "for byte, rather than encoding them again: the editor keeps them while a step can still bring them back.",
    "Saving is a job: it survives a reload of the window, and the notification centre records what was written.",
    "Comparing formats and choosing one do not replace the texture. A chosen encoding is held until Save.",
    "A texture changed on disk by another program drops the encoding chosen of its old pixels.",
    "Bump generation writes the `_bump` and `_bump#` files beside the texture, then points the descriptor at them " +
      "as one step. Save to persist that reference; neither Undo nor Discard removes the generated files.",
    "Save as writes the texture, its descriptor, and by default its `_bump` map files, and points the copy at its own " +
      "bump map, so the copy stands alone. Either every file is written or none is.",
    "To have the copy use the original's bump map instead, open `Advanced` in the Save as dialog and choose " +
      "`Share the original's`; no bump map files are copied then.",
    "Save as asks before replacing files that already have the new name.",
  ],
  limitations: [
    "A texture served out of an archive can be read here but not written; its rows say so. Extract it first.",
    // todo: Add source-image import, batch conversion, cubemap authoring and texture synchronization to this editor.
    "Source-image import for the base texture, batch conversion, cubemap authoring and texture synchronization are " +
      "planned extensions of this editor.",
    "The editor keeps up to 1 GiB of pixels and encodes for all open textures together, letting the least recently " +
      "used go first; a save that re-encoded pixels let go cannot be undone back to them, and `Formats` says so.",
    "The `bump` and `detail` names are not checked against the roots yet, so a name that resolves to nothing is " +
      "written as typed.",
  ],
  relatedTools: [EToolId.TEXTURES_EXPLORER, EToolId.XRAY_VISUALS_EXPLORER],
};
