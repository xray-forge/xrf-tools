import { LevelSource } from "@xrf/ipc/types/xrf-level-source";
import { getPathName } from "@xrf/path";
import { Maybe, Nullable } from "@xrf/types";

import { describeLevelSource } from "@/core/level/lib/source/level-source";

/**
 * Returns the level's name in snapshots and written files: its engine path with forward slashes, or null without a
 * level.
 */
export function toLevelViewerLevelName(source: Maybe<LevelSource>): Nullable<string> {
  return source ? describeLevelSource(source).replaceAll("\\", "/") : null;
}

/**
 * Returns a file name without extension from the level and the moment, which sorts by time within a level.
 *
 * @param level - Level name in snapshots, or null for none.
 * @param at - Time the file is taken at.
 */
export function toLevelViewerFileStem(level: Nullable<string>, at: Date): string {
  const date: string = `${at.getFullYear()}${pad(at.getMonth() + 1)}${pad(at.getDate())}`;
  const time: string = `${pad(at.getHours())}${pad(at.getMinutes())}${pad(at.getSeconds())}`;

  return `${toLevelViewerFileName(level)}-${date}-${time}`;
}

/**
 * Returns the name part of the viewer's files: the level's name without its directories.
 *
 * @param level - Level name in snapshots, or null for none.
 */
export function toLevelViewerFileName(level: Nullable<string>): string {
  return level ? getPathName(level) : "view";
}

function pad(value: number): string {
  return String(value).padStart(2, "0");
}
