// Auto-generated rust bindings. Do not edit it manually.

import { LevelAiGraphStats } from "#/types/xray-level";
import { JobSpan } from "#/types/xrf-job";
import { RenderGpu } from "#/types/xrf-renderer-core";
import { Report } from "#/types/xrf-report";

/** Covers the AI map compiler computes. */
export enum EAiMapCovers {
  /** Every cover 0, as xrAI's `-draft` leaves them; needs no `build.cform`. */
  NONE = "none",
  /** Corner nodes traced against `build.cform` and the other nodes mixed from them, as xrAI's full run does. */
  FULL = "full",
}

/** Every `EAiMapCovers` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type AiMapCovers = `${EAiMapCovers}`;

/**
 * Origin of the graph identity of a compiled `level.ai`.
 *
 * A level loads only when the game spawn's game graph and cross table carry the same identity. xrAI draws a random one
 * on every run. This compiler keeps the replaced map's while the graph is unchanged, so the existing spawn still loads
 * the level.
 */
export enum EAiMapGuid {
  /** Taken from the replaced map: the same number of nodes, in the same order, cells and links. */
  KEPT = "kept",
  /** Hashed from the compiled graph, when there is no replaced map or its graph differs. */
  DERIVED = "derived",
}

/** Every `EAiMapGuid` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type AiMapGuid = `${EAiMapGuid}`;

/** Number of detail slots by outcome. */
export type DetailSlotCounts = {
  /** Slots that plant nothing. */
  unplanted: number;
  /** Slots that plant something at zero density only, which are cleared. */
  emptied: number;
  /** Planted slots that touch no face of the ray model, which stay unlit. */
  untouched: number;
  lit: number;
};

/** Statistics of a geometry compile. */
export type GeometryLevelStats = {
  /** Number of static visuals. */
  visuals: number;
  /** Triangles of the static visuals at full detail. */
  triangles: number;
  /** Number of progressive visuals, static and multi-use. */
  progressive: number;
  /** Number of multi-use placements. */
  trees: number;
  sectors: number;
};

/** Report of a level's compile. */
export type LevelCompileReport = {
  /** Level's directory, or the name given with sources in memory. */
  level: string;
  /** Steps that ran, in order. */
  steps: Array<LevelCompileStepReport>;
};

/** Request to compile a level's directory. */
export type LevelCompileRequest = {
  /** Level's directory, `<levels>/<level>`, holding what `xray-level build` wrote; the compile writes there too. */
  level: string;
  /** Steps to run, always in [`LevelCompileStep::ALL`]'s order; every step when empty. */
  steps: Array<LevelCompileStep>;
  /** Game data directory (`$game_data$`) holding `shaders_xrlc.xr`. */
  gamedata: string;
  /** Textures roots (`$game_textures$`) searched before the game data's own `textures`, such as a decompile's output. */
  textures: Array<string>;
  /**
   * Whether to replace existing outputs and remove surplus lightmap pages; otherwise an existing output refuses the
   * compile before any step runs.
   */
  isForced: boolean;
  /** Backend that traces the shadow rays of the light and details steps and the corner rays of the AI step. */
  backend: RayBackend;
  /** Path of DXC's `dxcompiler.dll`, which the GPU backend needs for D3D12; it uses Vulkan without it. */
  dxc: string | null;
  /** GPU to trace on, the high-performance one by default. */
  gpu: RenderGpu | null;
  /** Covers the AI step computes. */
  aiCovers: AiMapCovers;
  /** Quality of the light step. It also decides the sun the geometry step writes to `build.lights`. */
  lightQuality: LightQuality;
};

/**
 * Step of a level's compile, in run order.
 *
 * The steps port xrLC's geometry phases, xrLC's light phases, xrDO_Light and xrAI `-f`. The geometry step bakes the
 * light in its own pass, because the lightmap pages decide the visuals.
 */
export enum ELevelCompileStep {
  GEOMETRY = "geometry",
  LIGHT = "light",
  DETAILS = "details",
  AI = "ai",
}

/** Every `ELevelCompileStep` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LevelCompileStep = `${ELevelCompileStep}`;

/** Report of one compile step. */
export type LevelCompileStepReport = {
  step: LevelCompileStep;
  /** Run time of the step. */
  duration: number;
  run: LevelCompileStepRun;
  /** Timed spans of the step's work in start order; parallel spans can add up to more than `duration`. */
  phases: Array<JobSpan>;
};

/** Every `kind` the `LevelCompileStepRun` union is told apart by, so a switch or a comparison names one. */
export enum ELevelCompileStepRun {
  /** Detail lighter (`DetailLighter`), with its slot counts. */
  DETAIL_LIGHTER = "detailLighter",
  /** Geometry compiler (`GeometryLevel`). */
  GEOMETRY_COMPILER = "geometryCompiler",
  /** Light baker (`LightBaker`), run within the geometry compile. */
  LIGHT_BAKER = "lightBaker",
  /** AI map compiler (`AiMapCompiler`), with the origin of the map's identity and the graph check of the written map. */
  AI_MAP_COMPILER = "aiMapCompiler",
}

/** Compiler that ran a step, with its statistics and the device that traced its rays. */
export type LevelCompileStepRun =
  /** Detail lighter (`DetailLighter`), with its slot counts. */
  | { kind: "detailLighter"; slots: DetailSlotCounts; tracedOn: RayTraceDevice }
  /** Geometry compiler (`GeometryLevel`). */
  | { kind: "geometryCompiler"; stats: GeometryLevelStats }
  /** Light baker (`LightBaker`), run within the geometry compile. */
  | { kind: "lightBaker"; stats: LightBakeStats; tracedOn: RayTraceDevice }
  /** AI map compiler (`AiMapCompiler`), with the origin of the map's identity and the graph check of the written map. */
  | {
      kind: "aiMapCompiler";
      covers: AiMapCovers;
      tracedOn: RayTraceDevice | null;
      guid: AiMapGuid;
      stats: LevelAiGraphStats;
      graph: Report;
    };

/** Statistics of a light bake. */
export type LightBakeStats = {
  /** Number of lightmap charts. */
  charts: number;
  /** Number of lightmap pages, each written as `lmap#N_1` and `lmap#N_2`. */
  lightmaps: number;
  /** Number of implicitly lit textures, each written as `<texture>.dds` and `<texture>_lm.dds`. */
  implicitMaps: number;
};

/** Quality of a level's light. */
export enum ELightQuality {
  /** Lights and sample counts of `build.prj`, as the editor generated them. */
  SCENE = "scene",
  /**
   * Quick estimate with the sun regenerated at quality 1 (9 lights), 3 lightmap texels a metre, and one sample for
   * each texel and each multi-use model's vertex.
   *
   * The sky keeps the scene's quality: it costs little beside the lightmaps, and fewer directions darken the grass and
   * low bushes.
   */
  DRAFT = "draft",
}

/** Every `ELightQuality` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LightQuality = `${ELightQuality}`;

/**
 * Backend that traces the compile's rays through the ray model.
 *
 * The CPU is the reference matched against the SDK's runs. The GPU uses hardware ray queries and is several times
 * faster, with each detail slot and cover within one step of the CPU's.
 */
export enum ERayBackend {
  CPU = "cpu",
  /** GPU only; refused when no GPU traces rays. */
  GPU = "gpu",
  /** GPU when it starts and takes the ray scene, or else the CPU. */
  AUTO = "auto",
}

/** Every `ERayBackend` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RayBackend = `${ERayBackend}`;

/** Every `kind` the `RayTraceDevice` union is told apart by, so a switch or a comparison names one. */
export enum ERayTraceDevice {
  GPU = "gpu",
  CPU = "cpu",
}

/** Device that traced a step's rays, for reports. */
export type RayTraceDevice =
  | {
      kind: "gpu";
      /** GPU and graphics API, such as `NVIDIA GeForce RTX 5080 (Vulkan)`. */
      name: string;
    }
  | {
      kind: "cpu";
      /** Reason no GPU traced the rays, absent when the CPU was requested. */
      fallback: string | null;
    };
