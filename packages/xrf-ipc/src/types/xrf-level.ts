// Auto-generated rust bindings. Do not edit it manually.

import { Vector3d } from "#/types/xrf-math";

/** Counts of a level's AI map and its links. */
export type LevelAiGraphStats = {
  nodes: number;
  /** Links to a node of the map, each direction counted separately. */
  links: number;
  /** Links from a node to itself, which the engine's path search cannot take. */
  selfLinks: number;
  /** Links whose target does not link back across the opposite edge. */
  oneWayLinks: number;
  /** Nodes a one-way link reaches, xrAI `-verify`'s "single linked nodes". */
  oneWayNodes: number;
  /** Disconnected parts of the map, a link joining nodes in either direction. */
  components: number;
  largestComponent: number;
};

/** One local override of the level's weather, `CEnvModifier` (`xrEngine/Environment_misc.cpp`). */
export type LevelEnvModifier = {
  position: Vector3d;
  radius: number | null;
  power: number | null;
  farPlane: number | null;
  fogColor: Vector3d;
  fogDensity: number | null;
  ambient: Vector3d;
  skyColor: Vector3d;
  hemiColor: Vector3d;
  /**
   * Flags of the values the engine mixes in. Absent below version `0x0016`, where the engine mixes in all of them
   * (`use_flags.one()`).
   */
  useFlags: number | null;
};
