import { XrfApplicationError } from "@xrf/errors";
import { BuildInfo } from "@xrf/ipc/types/xrf-build-info";
import { isRecord, Nullable } from "@xrf/types";

import { toLevelCameraOptions } from "@/core/level/lib/camera/level-camera-options";
import {
  ELevelConsoleProfileSource,
  toLevelConsoleProfileChoice,
} from "@/core/level/lib/console-profile/level-console-profile-choice";
import { toLevelFeatureOptions } from "@/core/level/lib/features/level-feature-options";
import {
  DEFAULT_LEVEL_HELPER_OPTIONS,
  ILevelHelperOptions,
  toLevelHelperOptions,
} from "@/core/level/lib/objects/level-helper-options";
import { toWeatherTimeOfDay } from "@/core/level/lib/weather/weather-day";
import { TRenderExposureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { flattenDottedRecord } from "@/lib/object/dotted-record";

/**
 * Format name in a snapshot file, so other JSON files are refused.
 */
export const LEVEL_VIEWER_SNAPSHOT_FORMAT: string = "xrf-level-view";

/**
 * Decimals of the camera's place in a file: a millimetre and a thousandth of a degree.
 */
export const LEVEL_VIEWER_SNAPSHOT_CAMERA_DECIMALS: number = 3;

/**
 * Part of the view in a snapshot, as an object of values.
 */
export type TLevelViewerSnapshotPart = Record<string, unknown>;

/**
 * Level view as a plain JSON file: fields that describe the file, then an object for each part of the view.
 *
 * `settings` holds every renderer setting as the view draws it. A file is not trusted when it is read, so each part is
 * an unchecked record until an import compares it with the view.
 */
export interface ILevelViewerSnapshot {
  format: string;
  /** Build that took the snapshot, when known. */
  build?: BuildInfo;
  exportedAt?: string;
  /** Level of the snapshot, or null when none was open. */
  level?: Nullable<string>;
  camera?: TLevelViewerSnapshotPart;
  weather?: TLevelViewerSnapshotPart;
  look?: TLevelViewerSnapshotPart;
  output?: TLevelViewerSnapshotPart;
  options?: TLevelViewerSnapshotPart;
  /** Helpers that the view draws over its level objects, with their options. */
  helpers?: TLevelViewerSnapshotPart;
  settings?: TLevelViewerSnapshotPart;
}

/**
 * Effect of importing a value of a snapshot.
 */
export enum ELevelViewerSnapshotStatus {
  /** Value that the view already has. */
  SAME = "same",
  /** Value that the view takes, as it is in the file or limited by this build. */
  CHANGE = "change",
  /** Value that the view does not take, with the cause in `reason`. */
  SKIP = "skip",
}

/**
 * Value of a snapshot, compared with the view it would be applied to.
 */
export interface ILevelViewerSnapshotEntry {
  /** Dotted path in the file: `settings.shadows.contact.steps`. */
  key: string;
  /** Part of the view that the import offers as a whole: `camera`, `settings.shadows`. */
  group: string;
  /** Value in the file. */
  value: unknown;
  /** Value that the view would take, or undefined when it takes none. */
  applied: unknown;
  /** Current value of the view, or undefined when it has none. */
  current: unknown;
  status: ELevelViewerSnapshotStatus;
  reason?: string;
}

/**
 * Result of an import: keys of the applied values, and the failed ones with their reasons.
 */
export interface ILevelViewerSnapshotApplied {
  applied: Array<string>;
  failed: Array<{ key: string; reason: string }>;
}

/**
 * Snapshot read for import, with its entries compared with the view at that time.
 */
export interface ILevelViewerImport {
  fileName: string;
  snapshot: ILevelViewerSnapshot;
  entries: Array<ILevelViewerSnapshotEntry>;
}

/**
 * Context of a comparison besides the view: the open level, and values that complete a partial console profile.
 */
export interface ILevelViewerSnapshotContext {
  level: Nullable<string>;
  exposure: TRenderExposureSettings;
}

/**
 * Keys that describe a file rather than hold a part of the view.
 *
 * `screenshot`, `frame` and `device` come from the report of a screenshot.
 */
const META_KEYS: ReadonlyArray<string> = ["format", "build", "exportedAt", "level", "screenshot", "frame", "device"];

/**
 * Example of the camera's place, for the type of each value.
 */
const CAMERA_PLACE: Readonly<TLevelViewerSnapshotPart> = { heading: 0, pitch: 0, x: 0, y: 0, z: 0 };

/**
 * Example of the weather, for the type of each value.
 */
const WEATHER: Readonly<TLevelViewerSnapshotPart> = { cycle: "", isPlaying: false, time: 0 };

/**
 * Example of the helper options without their kinds, for the type of each value.
 */
const HELPERS: Readonly<TLevelViewerSnapshotPart> = Object.fromEntries(
  Object.entries(DEFAULT_LEVEL_HELPER_OPTIONS).filter(([key]: [string, unknown]) => key !== "kinds")
);

/**
 * Parses the text of a snapshot file.
 *
 * @throws {XrfApplicationError} When the text is not JSON, not an object, or not a level view.
 */
export function parseLevelViewerSnapshot(text: string): ILevelViewerSnapshot {
  let parsed: unknown;

  try {
    parsed = JSON.parse(text);
  } catch (error: unknown) {
    throw new XrfApplicationError(`The file is not JSON: ${error instanceof Error ? error.message : String(error)}`);
  }

  if (!isRecord(parsed) || parsed.format !== LEVEL_VIEWER_SNAPSHOT_FORMAT) {
    throw new XrfApplicationError(`The file is not a level view: its format is not "${LEVEL_VIEWER_SNAPSHOT_FORMAT}".`);
  }

  return parsed as unknown as ILevelViewerSnapshot;
}

/**
 * Formats a snapshot as the text of its file.
 */
export function serializeLevelViewerSnapshot(snapshot: ILevelViewerSnapshot): string {
  return `${JSON.stringify(snapshot, null, 2)}\n`;
}

/**
 * Compares every value of a file with the current view and with what the view would take of it.
 *
 * @param file - Snapshot to import.
 * @param current - Snapshot of the current view.
 * @param context - Open level, and values that complete a partial console profile.
 * @returns Every value of the file: unchanged, changed (limited by this build when needed), or skipped with a reason.
 */
export function compareLevelViewerSnapshot(
  file: ILevelViewerSnapshot,
  current: ILevelViewerSnapshot,
  context: ILevelViewerSnapshotContext
): Array<ILevelViewerSnapshotEntry> {
  const taken: Record<string, unknown> = flattenDottedRecord(takeLevelViewerSnapshot(file, current, context));
  const now: Record<string, unknown> = flattenDottedRecord(withoutMeta(current));

  return Object.entries(flattenDottedRecord(withoutMeta(file))).map(([key, value]: [string, unknown]) => {
    const parts: Array<string> = key.split(".");
    const entry: Omit<ILevelViewerSnapshotEntry, "status"> = {
      applied: taken[key],
      current: now[key],
      group: parts[0] === "settings" && parts.length > 2 ? `settings.${parts[1]}` : parts[0],
      key,
      value,
    };

    if (isSameValue(entry.applied ?? value, entry.current)) {
      return { ...entry, status: ELevelViewerSnapshotStatus.SAME };
    }

    return entry.applied === undefined
      ? { ...entry, reason: toSkipReason(parts, file, context), status: ELevelViewerSnapshotStatus.SKIP }
      : { ...entry, status: ELevelViewerSnapshotStatus.CHANGE };
  });
}

/**
 * Returns the parts of a file as the view would hold them, read by the parsers of the view's stored state.
 *
 * Settings and output are read as stored features, the lens as stored camera options, and the console profile and
 * helpers as their stored forms. Other values are checked by type. The camera's place is kept only on the level it was
 * taken on.
 */
function takeLevelViewerSnapshot(
  file: ILevelViewerSnapshot,
  current: ILevelViewerSnapshot,
  { level, exposure }: ILevelViewerSnapshotContext
): Record<string, TLevelViewerSnapshotPart> {
  const { output, antialiasing, ...settings } = toLevelFeatureOptions({ ...file.settings, output: file.output });
  const camera: TLevelViewerSnapshotPart = file.camera ?? {};
  const look: TLevelViewerSnapshotPart = file.look ?? {};
  const weather: TLevelViewerSnapshotPart = pickLike(file.weather, WEATHER);

  return {
    camera: {
      ...(level !== null && file.level === level ? pickLike(camera, CAMERA_PLACE) : {}),
      ...(typeof camera.fieldOfView === "number"
        ? { fieldOfView: toLevelCameraOptions({ fieldOfView: camera.fieldOfView }).fieldOfView }
        : {}),
    },
    look: {
      ...(Object.values(ELevelConsoleProfileSource).includes(look.source as ELevelConsoleProfileSource)
        ? { source: look.source }
        : {}),
      ...(isRecord(look.custom)
        ? {
            custom: toLevelConsoleProfileChoice(
              { custom: look.custom, source: ELevelConsoleProfileSource.CUSTOM },
              exposure
            ).custom,
          }
        : {}),
    },
    options: pickLike(file.options, current.options ?? {}),
    helpers: takeHelpers(file.helpers),
    output,
    settings: { ...settings, ...(antialiasing ? { antialiasing } : {}) },
    weather: {
      ...weather,
      ...(typeof weather.time === "number" ? { time: toWeatherTimeOfDay(weather.time) } : {}),
    },
  };
}

/**
 * Returns the helpers of a file as the view stores them: values of the expected type within their limits, and the
 * switches of known kinds.
 */
function takeHelpers(part: unknown): TLevelViewerSnapshotPart {
  const read: ILevelHelperOptions = toLevelHelperOptions(part);
  const kept: TLevelViewerSnapshotPart = pickLike(part, HELPERS);

  return {
    ...Object.fromEntries(Object.keys(kept).map((key: string) => [key, read[key as keyof ILevelHelperOptions]])),
    ...(Object.keys(read.kinds).length ? { kinds: read.kinds } : {}),
  };
}

/**
 * Returns the reason why a value is skipped: a place on another level, a setting the view cannot set, or an unknown
 * value.
 */
function toSkipReason(
  parts: ReadonlyArray<string>,
  file: ILevelViewerSnapshot,
  context: ILevelViewerSnapshotContext
): string {
  if (parts[0] === "camera" && parts[1] in CAMERA_PLACE && file.level !== context.level) {
    return `taken on ${typeof file.level === "string" ? file.level : "a level the file does not name"}`;
  }

  return parts[0] === "settings" ? "not a setting the view sets for itself" : "not a value this build takes";
}

/**
 * Returns the values of a part whose type matches the example at the same key.
 */
function pickLike(part: unknown, example: Readonly<TLevelViewerSnapshotPart>): TLevelViewerSnapshotPart {
  return Object.fromEntries(
    Object.entries(isRecord(part) ? part : {}).filter(
      ([key, value]: [string, unknown]) =>
        key in example && typeof value === typeof example[key] && (typeof value !== "number" || Number.isFinite(value))
    )
  );
}

function withoutMeta(snapshot: ILevelViewerSnapshot): Record<string, unknown> {
  return Object.fromEntries(Object.entries(snapshot).filter(([key]: [string, unknown]) => !META_KEYS.includes(key)));
}

/**
 * Returns whether two values have the same JSON, which is how a file stores them.
 */
function isSameValue(a: unknown, b: unknown): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}
