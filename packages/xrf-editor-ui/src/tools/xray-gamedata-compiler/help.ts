import { EToolId, IToolHelp } from "@/core/routing/tool";

export const XRAY_GAMEDATA_COMPILER_HELP: IToolHelp = {
  summary:
    "Compiles a rawdata tree a decompile wrote into the gamedata the game loads: objects into models, directories " +
    "into the particle library and spawns, scenes into levels, and the game spawn from the levels. It shows how each " +
    "kind and level stands against the last compile, and builds what is chosen. It is what " +
    "`xrf-cli xray-gamedata compile` does.",
  workflow: [
    "Pick the rawdata directory and the gamedata to write: a new directory, or one an earlier compile wrote.",
    "Read the kinds and levels: each says how many of its files are up to date, changed since the last compile, or " +
      "never compiled, and what changed first.",
    "Tick the kinds and levels to build, or none to build everything.",
    "`Compile` reports what it wrote, what it left stale, and what it refused.",
  ],
  nuances: [
    "`Dev` leaves every unit whose sources, rule and output are unchanged as the last compile built it, and lights " +
      "levels quickly; `Release` builds every unit chosen and lights levels in full. A gamedata keeps the profile it " +
      "was first compiled with, so the choice is offered only for a new one.",
    "A unit left out of a targeted compile stays as built and is reported stale where anything it is built from " +
      "changed. A targeted game spawn builds the levels it is made of first.",
    "`Clean` deletes the files of the gamedata no file of the rawdata gives; otherwise they are listed as orphans.",
    "A compile writes nothing until every unit is built, so a stopped compile leaves the gamedata as it was.",
  ],
  limitations: [
    "Levels compile one at a time, each on every core: a full compile of a game's levels takes many minutes.",
    "The state shown is read when the paths change and after each compile; `Read again` after editing the rawdata.",
  ],
  relatedTools: [
    EToolId.XRAY_GAMEDATA_DECOMPILER,
    EToolId.XRAY_GAMEDATA_VERIFIER,
    EToolId.XRAY_LEVEL_COMPILER,
    EToolId.XRAY_SPAWN_COMPILER,
  ],
};
