import { Nullable, Optional } from "@xrf/types";

import { LOG_LEVEL_RANK } from "#/log-level-rank";
import { ELogLevel } from "#/logger.types";

/**
 * Filter of the levels kept: all of them until a level is set, then that level and the more severe ones, or none.
 */
export class LogLevelFilter {
  /** Most verbose level kept: undefined until set, null when nothing is kept. */
  private level: Optional<Nullable<ELogLevel>> = undefined;

  /**
   * Returns whether a level was set.
   */
  public get isKnown(): boolean {
    return this.level !== undefined;
  }

  /**
   * Sets the most verbose level kept.
   *
   * @param level - Most verbose level kept, or null to keep nothing.
   */
  public set(level: Nullable<ELogLevel>): void {
    this.level = level;
  }

  /**
   * Returns whether a line at a level is kept.
   *
   * @param level - Severity of the line.
   */
  public passes(level: ELogLevel): boolean {
    if (this.level === undefined) {
      return true;
    }

    return this.level !== null && LOG_LEVEL_RANK[level] <= LOG_LEVEL_RANK[this.level];
  }
}
