import { ELogLevel } from "#/logger.types";

/**
 * Verbosity of each level. A line is kept when its rank is at most the rank of the level set.
 */
export const LOG_LEVEL_RANK: Readonly<Record<ELogLevel, number>> = {
  [ELogLevel.ERROR]: 0,
  [ELogLevel.WARN]: 1,
  [ELogLevel.INFO]: 2,
  [ELogLevel.DEBUG]: 3,
};
