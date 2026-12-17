// Auto-generated rust bindings. Do not edit it manually.

import { LevelAiGraphStats } from "#/types/xrf-level";
import { RenderGpu } from "#/types/xrf-renderer-core";
import { Report } from "#/types/xrf-report";

/** Which covers the AI map compiler computes. */
export enum EAiMapCovers {
  /** None, as xrAI's `-draft` leaves them: every value 0, and no `build.cform` needed. */
  NONE = "none",
  /** Each corner node traced against `build.cform` and the other nodes mixed from them, as xrAI's full run does. */
  FULL = "full",
}

/** Every `EAiMapCovers` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type AiMapCovers = `${EAiMapCovers}`;

/**
 * Where a compiled `level.ai`'s graph identity came from.
 *
 * xrAI gives every run a new random identity, which the game spawn's game graph and cross table must carry for the
 * level to load. Ours is that of the map it stands in for when the graph a spawn indexes is unchanged, so the existing
 * spawn still loads the level; otherwise one derived from that graph alone, so maps of the same graph take the same
 * identity.
 */
export enum EAiMapGuid {
  /**
   * That of the map it stands in for: its nodes are as many, in the same order, at the same cells and with the same
   * links.
   */
  KEPT = "kept",
  /** Hashed from the compiled graph, there being no such map or its graph having changed. */
  DERIVED = "derived",
}

/** Every `EAiMapGuid` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type AiMapGuid = `${EAiMapGuid}`;

/** How many slots of a level's details the detail lighter met each way. */
export type DetailSlotCounts = {
  /** Planting nothing. */
  unplanted: number;
  /** Planting something, but at no density, and so cleared. */
  emptied: number;
  /** Planted, but touching no face of the ray model, and so left unlit. */
  untouched: number;
  lit: number;
};

/** What a geometry compile made, for its report. */
export type GeometryLevelStats = {
  /** Static visuals. */
  visuals: number;
  /** Their triangles at full detail. */
  triangles: number;
  /** Static and multi-use visuals made progressive. */
  progressive: number;
  /** Multi-use placements. */
  trees: number;
  sectors: number;
};

/** One phase of a compile's step, and how long it ran. */
export type LevelCompilePhase = {
  name: string;
  /** How long it ran. */
  duration: number;
};

/** What a level's compile ran (`LevelCompiler::compile`), as the front-ends report it. */
export type LevelCompileReport = {
  /** The level's directory. */
  level: string;
  /** Each step that ran, in the order it ran. */
  steps: Array<LevelCompileStepReport>;
};

/**
 * A level's compile, as a front-end asks for it: the level's directory the build wrote into, the steps to run, and
 * what they read.
 */
export type LevelCompileRequest = {
  /** The level's directory, `<levels>/<level>`, holding what `level build` wrote; the compile writes beside it. */
  level: string;
  /** The steps to run, each once in [`LevelCompileStep::ALL`]'s order whatever the order given; every step when empty. */
  steps: Array<LevelCompileStep>;
  /** The game data the compilers read their libraries from (`$game_data$`): `gamemtl.xr` and `shaders_xrlc.xr`. */
  gamedata: string;
  /**
   * The textures roots (`$game_textures$`) searched before the game data's own `textures`, such as one a decompile
   * wrote impostor strips into ([`Self::get_textures_roots`]).
   */
  textures: Array<string>;
  /**
   * Whether the compile replaces files its steps write and removes an earlier compile's surplus lightmap pages;
   * unforced, it refuses before any step runs when one is there.
   */
  isForced: boolean;
  /**
   * What traces the rays: the light step's lightmap and implicit map shadow rays, the details step's shadow rays and
   * the AI step's corner rays.
   */
  backend: RayBackend;
  /** DXC's `dxcompiler.dll`, with which the GPU backend traces on D3D12; Vulkan alone without it. */
  dxc: string | null;
  /** The GPU the GPU backend traces on; the high-performance one without it. */
  gpu: RenderGpu | null;
  /** The covers the AI step computes: full ones traced against `build.cform`, or none, needing no `build.cform`. */
  aiCovers: AiMapCovers;
  /**
   * How finely the light step lights the level: `build.prj`'s settings, or a draft with a regenerated sun and fewer
   * samples. It also decides the sun the geometry step writes to `build.lights`.
   */
  lightQuality: LightQuality;
};

/**
 * One step of a level's compile from the files `level build` writes, in run order: the geometry (xrLC's geometry
 * phases), its light (xrLC's light phases, baked in the geometry pass since the lightmap pages decide the visuals),
 * the details' light (xrDO_Light) and the AI map (xrAI's `-f`).
 */
export enum ELevelCompileStep {
  GEOMETRY = "geometry",
  LIGHT = "light",
  DETAILS = "details",
  AI = "ai",
}

/** Every `ELevelCompileStep` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LevelCompileStep = `${ELevelCompileStep}`;

/** One step a compile ran. */
export type LevelCompileStepReport = {
  step: LevelCompileStep;
  /** How long it ran. */
  duration: number;
  run: LevelCompileStepRun;
  /** Its phases in order, where it times them: the geometry's and the light's. */
  phases: Array<LevelCompilePhase>;
};

/** Every `kind` the `LevelCompileStepRun` union is told apart by, so a switch or a comparison names one. */
export enum ELevelCompileStepRun {
  /** The detail lighter (`DetailLighter`) and how it met the slots. */
  DETAIL_LIGHTER = "detailLighter",
  /** The geometry compiler (`GeometryLevel`), and what it made. */
  GEOMETRY_COMPILER = "geometryCompiler",
  /** The light baker (`LightBaker`), run within the geometry compile, and what it made. */
  LIGHT_BAKER = "lightBaker",
  /**
   * The AI map compiler (`AiMapCompiler`): the covers it computed, where the map's identity came from, and the graph
   * check of the map it wrote with what the map held. It traced nothing where it computed no covers.
   */
  AI_MAP_COMPILER = "aiMapCompiler",
}

/** What ran a step of a level's compile, and what it says of the run. `traced_on` is what traced the step's rays. */
export type LevelCompileStepRun =
  /** The detail lighter (`DetailLighter`) and how it met the slots. */
  | { kind: "detailLighter"; slots: DetailSlotCounts; tracedOn: RayTraceDevice }
  /** The geometry compiler (`GeometryLevel`), and what it made. */
  | { kind: "geometryCompiler"; stats: GeometryLevelStats }
  /** The light baker (`LightBaker`), run within the geometry compile, and what it made. */
  | { kind: "lightBaker"; stats: LightBakeStats; tracedOn: RayTraceDevice }
  /**
   * The AI map compiler (`AiMapCompiler`): the covers it computed, where the map's identity came from, and the graph
   * check of the map it wrote with what the map held. It traced nothing where it computed no covers.
   */
  | {
      kind: "aiMapCompiler";
      covers: AiMapCovers;
      tracedOn: RayTraceDevice | null;
      guid: AiMapGuid;
      stats: LevelAiGraphStats;
      graph: Report;
    };

/** What a light bake made, for its report. */
export type LightBakeStats = {
  /** Lightmap charts. */
  charts: number;
  /** Lightmap pages, each written as `lmap#N_1` and `_2`. */
  lightmaps: number;
  /** Textures lit implicitly, such as terrain's, each written as `<texture>.dds` and `<texture>_lm.dds`. */
  implicitMaps: number;
};

/** How finely a level is lit: by `build.prj`'s own settings, or by a cheaper preset that regenerates what it changes. */
export enum ELightQuality {
  /** `build.prj`'s own: its sky and sun lights as the editor generated them, its sample counts. */
  SCENE = "scene",
  /**
   * The cheap estimate: `build.prj`'s own sky, the sun regenerated at quality 1 (9 lights), the lightmaps 3 texels a
   * metre of one sample each, each multi-use model lit from one sample. The sky stays at the scene's quality because
   * it costs little beside the lightmaps' density, and fewer sky directions darken the grass and low bushes.
   */
  DRAFT = "draft",
}

/** Every `ELightQuality` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LightQuality = `${ELightQuality}`;

/**
 * What traces the compile's rays through the ray model: the lightmaps' and implicit maps' shadow rays, the detail
 * lighter's and the AI map's corner rays.
 *
 * The CPU is the reference matched against the SDK's runs. The GPU traces with hardware ray queries, several times
 * faster, each detail slot and cover within one step of the CPU's.
 */
export enum ERayBackend {
  CPU = "cpu",
  /** Refused where the build has no GPU backend or no GPU traces rays. */
  GPU = "gpu",
  /** The GPU where the build has its backend and a GPU traces rays, the CPU otherwise. */
  AUTO = "auto",
}

/** Every `ERayBackend` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RayBackend = `${ERayBackend}`;

/** Every `kind` the `RayTraceDevice` union is told apart by, so a switch or a comparison names one. */
export enum ERayTraceDevice {
  GPU = "gpu",
  CPU = "cpu",
}

/** What traced a step's rays, as its report names it. */
export type RayTraceDevice =
  | {
      kind: "gpu";
      /** The GPU and what it was driven through, such as `NVIDIA GeForce RTX 5080 (Vulkan)`. */
      name: string;
    }
  | {
      kind: "cpu";
      /** Why no GPU traced them where one was looked for; none where the CPU was asked for. */
      fallback: string | null;
    };
