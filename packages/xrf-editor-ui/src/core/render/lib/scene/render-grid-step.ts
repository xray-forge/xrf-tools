/**
 * Mantissas a round step may take.
 */
const STEP_MANTISSAS: ReadonlyArray<number> = [1, 2, 5];

/**
 * Returns a round step near `extent / cells`, in the unit of the extent.
 *
 * @param extent - Distance the grid spans.
 * @param cells - Approximate number of cells.
 * @returns One, two or five times a power of ten, never finer than `extent / cells`; 1 for an extent of zero.
 */
export function toRenderGridStep(extent: number, cells: number): number {
  const wanted: number = Math.abs(extent) / Math.max(cells, 1);

  if (!Number.isFinite(wanted) || wanted <= 0) {
    return 1;
  }

  const magnitude: number = 10 ** Math.floor(Math.log10(wanted));
  const mantissa: number = STEP_MANTISSAS.find((it) => it >= wanted / magnitude) ?? 10;

  return mantissa * magnitude;
}
