import {
  AiMapCovers,
  ELevelCompileStep,
  LevelCompileRequest,
  LevelCompileStep,
  LightQuality,
  RayBackend,
} from "@xrf/ipc/types/xray-level-compiler";
import { RenderGpu } from "@xrf/ipc/types/xrf-renderer-core";
import { Nullable } from "@xrf/types";

import { ELevelCompilerField } from "@/core/level/lib/compiler/level-compiler-field";

/**
 * Compile options chosen in the form.
 */
export interface ICompileChoice {
  steps: ReadonlySet<LevelCompileStep>;
  /** Game materials that the build writes `build.prj` from, which every step reads. */
  gameMaterials: Nullable<string>;
  /** Game data that holds `gamemtl.xr` and `shaders_xrlc.xr`. */
  gamedata: Nullable<string>;
  /**
   * Textures root read before the one of the game data, such as a decompile's impostor strips, or null for the game
   * data only.
   *
   * Together they must hold a `.thm` for every texture that `build.prj` names.
   */
  textures: Nullable<string>;
  /** Device that traces the light, details and AI cover rays. */
  rayBackend: RayBackend;
  /** GPU that traces the rays, or null for the automatic choice. */
  rayGpu: Nullable<RenderGpu>;
  /** AI map covers: traced against `build.cform`, or none. */
  aiCovers: AiMapCovers;
  /** Light step quality: the sky and sun of `build.prj`, or a cheap draft. */
  lightQuality: LightQuality;
}

/**
 * Steps of the form, in run order.
 */
export const COMPILE_STEPS: ReadonlyArray<LevelCompileStep> = [
  ELevelCompileStep.GEOMETRY,
  ELevelCompileStep.LIGHT,
  ELevelCompileStep.DETAILS,
  ELevelCompileStep.AI,
];

/**
 * Returns the chosen steps after one step's checkbox changes.
 *
 * The light is baked in the geometry's pass, so ticking or unticking the geometry does the same to the light. The
 * result never holds the light without the geometry.
 */
export function toggleCompileStep(
  steps: ReadonlySet<LevelCompileStep>,
  step: LevelCompileStep,
  isChecked: boolean
): ReadonlySet<LevelCompileStep> {
  const next: Set<LevelCompileStep> = new Set(steps);

  if (isChecked) {
    next.add(step);

    if (step === ELevelCompileStep.GEOMETRY) {
      next.add(ELevelCompileStep.LIGHT);
    }
  } else {
    next.delete(step);

    if (step === ELevelCompileStep.GEOMETRY) {
      next.delete(ELevelCompileStep.LIGHT);
    }
  }

  if (!next.has(ELevelCompileStep.GEOMETRY)) {
    next.delete(ELevelCompileStep.LIGHT);
  }

  return next;
}

/**
 * Returns the ticked steps that apply to the scene.
 *
 * The details step is dropped for a scene without details, since it may have been ticked for another scene.
 *
 * @param steps - Ticked steps.
 * @param hasDetails - Whether the scene holds details, or null while unknown, which keeps the step.
 */
export function getOfferedSteps(
  steps: ReadonlySet<LevelCompileStep>,
  hasDetails: Nullable<boolean>
): ReadonlySet<LevelCompileStep> {
  if (hasDetails !== false || !steps.has(ELevelCompileStep.DETAILS)) {
    return steps;
  }

  const offered: Set<LevelCompileStep> = new Set(steps);

  offered.delete(ELevelCompileStep.DETAILS);

  return offered;
}

/**
 * Reason why a compile cannot run, with the form field that fixes it.
 */
export interface ICompileFinding {
  /** Path field to fill, or null when the chosen steps are the problem. */
  field: Nullable<ELevelCompilerField>;
  message: string;
}

/**
 * Finds the reason why a compile cannot run: light without geometry, or missing game materials or game data.
 *
 * @returns The reason, or null when it can run or no step is chosen.
 */
export function getCompileFinding(choice: ICompileChoice): Nullable<ICompileFinding> {
  if (choice.steps.size === 0) {
    return null;
  }

  if (choice.steps.has(ELevelCompileStep.LIGHT) && !choice.steps.has(ELevelCompileStep.GEOMETRY)) {
    return { field: null, message: "The light is baked with the geometry; tick the geometry to light the level" };
  }

  if (!choice.gameMaterials) {
    return {
      field: ELevelCompilerField.GAME_MATERIALS,
      message: "Name the game materials: the compile reads the build.prj the build writes from them",
    };
  }

  if (!choice.gamedata) {
    return {
      field: ELevelCompilerField.GAMEDATA,
      message: "Name the game data the compilers read their libraries and textures from",
    };
  }

  return null;
}

/**
 * Returns the compile request for the chosen steps, which runs on the directory the build writes.
 *
 * @returns The request, or null to build only: no step is chosen, or {@link getCompileFinding} finds a problem.
 */
export function toCompileRequest(choice: ICompileChoice): Nullable<LevelCompileRequest> {
  if (choice.steps.size === 0 || getCompileFinding(choice) || !choice.gamedata) {
    return null;
  }

  return {
    // The backend fills in the level and forcing from the build and the DXC bundled with the editor, and reads the game
    // data's textures after these roots.
    level: "",
    steps: COMPILE_STEPS.filter((step: LevelCompileStep) => choice.steps.has(step)),
    gamedata: choice.gamedata,
    textures: choice.textures ? [choice.textures] : [],
    isForced: false,
    backend: choice.rayBackend,
    dxc: null,
    gpu: choice.rayGpu,
    aiCovers: choice.aiCovers,
    lightQuality: choice.lightQuality,
  };
}
