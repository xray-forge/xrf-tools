/**
 * Dialect used to resolve a configuration tree; the same files can give different values in each.
 */
export enum EConfigsDialect {
  LTX = "ltx",
  DLTX = "dltx",
}

export const DIALECT_IDS: ReadonlyArray<EConfigsDialect> = [EConfigsDialect.LTX, EConfigsDialect.DLTX];
