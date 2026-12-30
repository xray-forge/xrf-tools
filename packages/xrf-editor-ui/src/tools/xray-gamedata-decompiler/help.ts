import { EToolId, IToolHelp } from "@/core/routing/tool";

export const XRAY_GAMEDATA_DECOMPILER_HELP: IToolHelp = {
  summary:
    "Turns a whole gamedata into a rawdata tree: models as the objects they are exported from, the particle library " +
    "and spawns as directories of their parts, each level as its scene, and every other file as it is. A record in " +
    "the tree names what each file came from. It is what `xrf-cli xray-gamedata decompile` does.",
  workflow: [
    "Pick the gamedata directory; it is read as its own root, as `xrf-cli xray-gamedata decompile` reads it.",
    "Pick the rawdata directory to write: a new one, or one an earlier decompile wrote.",
    "`Decompile` reports how many files each kind gave, and lists what was left as it is, left out or refused.",
    "Edit the rawdata, then compile it back with the gamedata compiler.",
  ],
  nuances: [
    "Decompiling into a tree an earlier decompile wrote writes only the files that changed, and leaves a file edited " +
      "since as it is; the result counts those.",
    "A file a rule has a form for is kept as it is where its form would not give it back byte for byte; the result " +
      "names each.",
    "Files an earlier decompile wrote that the gamedata no longer gives stay in the tree and are listed as orphans.",
  ],
  limitations: ["Exclusions and forced rewrites are only on the command line: `--exclude` and `--force`."],
  relatedTools: [EToolId.XRAY_GAMEDATA_COMPILER, EToolId.ARCHIVES_UNPACKER, EToolId.XRAY_LEVEL_DECOMPILER],
};
