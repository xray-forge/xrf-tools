// Auto-generated rust bindings. Do not edit it manually.

import {
  SpawnALifeSpawnsChunk,
  SpawnArtefactSpawnsChunk,
  SpawnGraphsChunk,
  SpawnHeaderChunk,
  SpawnPatrolsChunk,
} from "#/types/xray-spawn";
import { GameSpawnOutcome } from "#/types/xray-spawn-builder";
import { JobOutcome } from "#/types/xrf-job";

/** Job that builds a game spawn from a game's levels. */
export const XRAY_SPAWN_JOB_BUILD = "xray-spawn.build" as const;

/** Job that packs a directory of spawn chunks into one file. */
export const XRAY_SPAWN_JOB_PACK = "xray-spawn.pack" as const;

/** Job that unpacks a spawn file into a directory of chunks. */
export const XRAY_SPAWN_JOB_UNPACK = "xray-spawn.unpack" as const;

/** Outcome of a game spawn build, with the written spawn when it completed. */
export type SpawnBuildResult = {
  outcome: JobOutcome;
  spawn: GameSpawnOutcome | null;
};

/** Every `kind` the `SpawnChunk` union is told apart by, so a switch or a comparison names one. */
export enum ESpawnChunk {
  ALIFE_SPAWN = "alifeSpawn",
  ARTEFACT_SPAWN = "artefactSpawn",
  PATROLS = "patrols",
  GRAPHS = "graphs",
}

/** One large chunk of an opened spawn, tagged by the `kind` that [`crate::SpawnChunkKind`] names. */
export type SpawnChunk =
  | ({
      kind: "alifeSpawn";
    } & SpawnALifeSpawnsChunk)
  | ({
      kind: "artefactSpawn";
    } & SpawnArtefactSpawnsChunk)
  | ({
      kind: "patrols";
    } & SpawnPatrolsChunk)
  | ({
      kind: "graphs";
    } & SpawnGraphsChunk);

/** Kind of a large chunk to read from an opened spawn. */
export enum ESpawnChunkKind {
  ALIFE_SPAWN = "alifeSpawn",
  ARTEFACT_SPAWN = "artefactSpawn",
  PATROLS = "patrols",
  GRAPHS = "graphs",
}

/** Every `ESpawnChunkKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type SpawnChunkKind = `${ESpawnChunkKind}`;

/** Direction of a spawn conversion, kept in the result so it survives a window reload. */
export enum ESpawnConversion {
  PACK = "pack",
  UNPACK = "unpack",
}

/** Every `ESpawnConversion` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type SpawnConversion = `${ESpawnConversion}`;

/** Destination and outcome of a spawn conversion. */
export type SpawnConversionResult = {
  operation: SpawnConversion;
  destination: string;
  outcome: JobOutcome;
};

/** Source and output paths of a spawn conversion. */
export type SpawnConvertRequest = {
  source: string;
  destination: string;
  /** Whether the output may replace a file or directory already at `destination`, compared in any letter case. */
  isForced: boolean;
};

/** Path and header of an opened spawn, without its large chunks. */
export type SpawnSessionDescriptor = {
  path: string;
  header: SpawnHeaderChunk;
};
