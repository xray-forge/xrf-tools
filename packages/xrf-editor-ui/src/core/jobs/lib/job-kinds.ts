import {
  ARCHIVES_JOB_COMPARE,
  ARCHIVES_JOB_EXTRACT,
  ARCHIVES_JOB_PACK,
  ARCHIVES_JOB_PATCH,
  ARCHIVES_JOB_UNPACK,
} from "@xrf/ipc/types/xrf-editor-archives";
import { CONFIGS_JOB_CHECK_FORMAT, CONFIGS_JOB_FORMAT, CONFIGS_JOB_VERIFY } from "@xrf/ipc/types/xrf-editor-configs";
import { JobKind } from "@xrf/ipc/types/xrf-editor-core";
import { LEVELS_JOB_BUILD, LEVELS_JOB_CAPTURE_MAP, LEVELS_JOB_DECOMPILE } from "@xrf/ipc/types/xrf-editor-levels";
import { SPRITE_EQUIPMENT_JOB_COMPOSE, SPRITE_EQUIPMENT_JOB_PACK } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import {
  TEXTURES_JOB_BUILD,
  TEXTURES_JOB_COMPARE_ENCODINGS,
  TEXTURES_JOB_MAKE_BUMP,
  TEXTURES_JOB_SAVE,
  TEXTURES_JOB_SAVE_AS,
} from "@xrf/ipc/types/xrf-editor-textures";
import {
  TRANSLATIONS_JOB_BUILD,
  TRANSLATIONS_JOB_CHECK_FORMAT,
  TRANSLATIONS_JOB_FORMAT,
  TRANSLATIONS_JOB_PARSE,
  TRANSLATIONS_JOB_VERIFY,
} from "@xrf/ipc/types/xrf-editor-translations";
import {
  XRAY_GAMEDATA_JOB_COMPILE,
  XRAY_GAMEDATA_JOB_DECOMPILE,
  XRAY_GAMEDATA_JOB_VERIFY,
} from "@xrf/ipc/types/xrf-editor-xray-gamedata";
import { XRAY_SPAWN_JOB_BUILD, XRAY_SPAWN_JOB_PACK, XRAY_SPAWN_JOB_UNPACK } from "@xrf/ipc/types/xrf-editor-xray-spawn";
import { Nullable } from "@xrf/types";

import { EToolId } from "@/core/routing/tool";

/**
 * Display metadata for a backend job kind.
 */
export interface IJobKindDescriptor {
  kind: JobKind;
  /**
   * Tool credited in job notifications.
   */
  source: EToolId;
  /**
   * Display label for the job kind.
   */
  label: string;
}

/**
 * Display metadata of every job kind the backend declares, which a test enforces.
 */
export const JOB_KINDS: Readonly<Record<JobKind, IJobKindDescriptor>> = {
  [ARCHIVES_JOB_COMPARE]: {
    kind: ARCHIVES_JOB_COMPARE,
    source: EToolId.ARCHIVES_PATCHER,
    label: "Archive comparison",
  },
  [ARCHIVES_JOB_PATCH]: {
    kind: ARCHIVES_JOB_PATCH,
    source: EToolId.ARCHIVES_PATCHER,
    label: "Archive patching",
  },
  [XRAY_SPAWN_JOB_BUILD]: {
    kind: XRAY_SPAWN_JOB_BUILD,
    source: EToolId.XRAY_SPAWN_COMPILER,
    label: "Spawn build",
  },
  [XRAY_SPAWN_JOB_PACK]: {
    kind: XRAY_SPAWN_JOB_PACK,
    source: EToolId.XRAY_SPAWN_PACKER,
    label: "Spawn packing",
  },
  [XRAY_SPAWN_JOB_UNPACK]: {
    kind: XRAY_SPAWN_JOB_UNPACK,
    source: EToolId.XRAY_SPAWN_UNPACKER,
    label: "Spawn unpacking",
  },
  [ARCHIVES_JOB_EXTRACT]: {
    kind: ARCHIVES_JOB_EXTRACT,
    source: EToolId.ARCHIVES_EXPLORER,
    label: "Archive extraction",
  },
  [ARCHIVES_JOB_PACK]: {
    kind: ARCHIVES_JOB_PACK,
    source: EToolId.ARCHIVES_PACKER,
    label: "Archive packing",
  },
  [ARCHIVES_JOB_UNPACK]: {
    kind: ARCHIVES_JOB_UNPACK,
    source: EToolId.ARCHIVES_UNPACKER,
    label: "Archive unpacking",
  },
  [CONFIGS_JOB_CHECK_FORMAT]: {
    kind: CONFIGS_JOB_CHECK_FORMAT,
    source: EToolId.CONFIGS_FORMATTER,
    label: "Config format check",
  },
  [CONFIGS_JOB_FORMAT]: {
    kind: CONFIGS_JOB_FORMAT,
    source: EToolId.CONFIGS_FORMATTER,
    label: "Config formatting",
  },
  [CONFIGS_JOB_VERIFY]: {
    kind: CONFIGS_JOB_VERIFY,
    source: EToolId.CONFIGS_VERIFIER,
    label: "Config verification",
  },
  [TRANSLATIONS_JOB_BUILD]: {
    kind: TRANSLATIONS_JOB_BUILD,
    source: EToolId.TRANSLATIONS_BUILDER,
    label: "Translation build",
  },
  [TRANSLATIONS_JOB_CHECK_FORMAT]: {
    kind: TRANSLATIONS_JOB_CHECK_FORMAT,
    source: EToolId.TRANSLATIONS_FORMATTER,
    label: "Translation format check",
  },
  [TRANSLATIONS_JOB_FORMAT]: {
    kind: TRANSLATIONS_JOB_FORMAT,
    source: EToolId.TRANSLATIONS_FORMATTER,
    label: "Translation formatting",
  },
  [TRANSLATIONS_JOB_PARSE]: {
    kind: TRANSLATIONS_JOB_PARSE,
    source: EToolId.TRANSLATIONS_PARSER,
    label: "Translation import",
  },
  [TRANSLATIONS_JOB_VERIFY]: {
    kind: TRANSLATIONS_JOB_VERIFY,
    source: EToolId.TRANSLATIONS_VERIFIER,
    label: "Translation check",
  },
  [SPRITE_EQUIPMENT_JOB_COMPOSE]: {
    kind: SPRITE_EQUIPMENT_JOB_COMPOSE,
    source: EToolId.SPRITE_EQUIPMENT_EDITOR,
    label: "Equipment sheet from models",
  },
  [SPRITE_EQUIPMENT_JOB_PACK]: {
    kind: SPRITE_EQUIPMENT_JOB_PACK,
    source: EToolId.SPRITE_EQUIPMENT_PACKER,
    label: "Equipment sprite packing",
  },
  [XRAY_GAMEDATA_JOB_DECOMPILE]: {
    kind: XRAY_GAMEDATA_JOB_DECOMPILE,
    source: EToolId.XRAY_GAMEDATA_DECOMPILER,
    label: "Gamedata decompile",
  },
  [XRAY_GAMEDATA_JOB_COMPILE]: {
    kind: XRAY_GAMEDATA_JOB_COMPILE,
    source: EToolId.XRAY_GAMEDATA_COMPILER,
    label: "Gamedata compile",
  },
  [XRAY_GAMEDATA_JOB_VERIFY]: {
    kind: XRAY_GAMEDATA_JOB_VERIFY,
    source: EToolId.XRAY_GAMEDATA_VERIFIER,
    label: "Gamedata verification",
  },
  [LEVELS_JOB_CAPTURE_MAP]: {
    kind: LEVELS_JOB_CAPTURE_MAP,
    source: EToolId.LEVEL_VIEWER,
    label: "Level map capture",
  },
  [LEVELS_JOB_DECOMPILE]: {
    kind: LEVELS_JOB_DECOMPILE,
    source: EToolId.XRAY_LEVEL_DECOMPILER,
    label: "Level decompile",
  },
  [LEVELS_JOB_BUILD]: {
    kind: LEVELS_JOB_BUILD,
    source: EToolId.XRAY_LEVEL_COMPILER,
    label: "Level build",
  },
  [TEXTURES_JOB_SAVE]: {
    kind: TEXTURES_JOB_SAVE,
    source: EToolId.TEXTURES_EDITOR,
    label: "Texture save",
  },
  [TEXTURES_JOB_SAVE_AS]: {
    kind: TEXTURES_JOB_SAVE_AS,
    source: EToolId.TEXTURES_EDITOR,
    label: "Texture save as",
  },
  [TEXTURES_JOB_BUILD]: {
    kind: TEXTURES_JOB_BUILD,
    source: EToolId.TEXTURES_EXPLORER,
    label: "Texture build",
  },
  [TEXTURES_JOB_MAKE_BUMP]: {
    kind: TEXTURES_JOB_MAKE_BUMP,
    source: EToolId.TEXTURES_EDITOR,
    label: "Bump pair generation",
  },
  [TEXTURES_JOB_COMPARE_ENCODINGS]: {
    kind: TEXTURES_JOB_COMPARE_ENCODINGS,
    source: EToolId.TEXTURES_EDITOR,
    label: "Texture format comparison",
  },
};

/**
 * Looks up display metadata for a backend job kind.
 *
 * @param kind - Backend job identifier.
 * @returns Metadata, or `null` for an unknown kind.
 */
export function findJobKind(kind: JobKind): Nullable<IJobKindDescriptor> {
  return JOB_KINDS[kind] ?? null;
}
