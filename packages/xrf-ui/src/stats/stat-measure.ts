/**
 * Measurement a breakdown is ordered and drawn by.
 *
 * File count and size often rank the same rows differently, so a view must say which one its bars show.
 */
export enum EStatMeasure {
  BYTES = "bytes",
  COUNT = "count",
}
