import { IShellStatusDetail } from "@/core/shell/status-bar/shell-status-detail";

/**
 * Status bar segment with details shown on hover.
 */
export interface IShellStatusSegment {
  /** Id of the segment, stable across publications so its hover stays open while its figures change. */
  id: string;
  text: string;
  /** Rows of the hover. */
  details: ReadonlyArray<IShellStatusDetail>;
}

/**
 * Value a tool publishes to the status bar: plain text, or text with details.
 */
export type TShellStatusSegment = string | IShellStatusSegment;

/**
 * Returns whether two segments have the same id, text and details, so publishing one again redraws nothing.
 *
 * @param first - One segment.
 * @param second - The other segment.
 */
export function isSameStatusSegment(first: TShellStatusSegment, second: TShellStatusSegment): boolean {
  if (typeof first === "string" || typeof second === "string") {
    return first === second;
  }

  return (
    first.id === second.id &&
    first.text === second.text &&
    first.details.length === second.details.length &&
    first.details.every((detail: IShellStatusDetail, index: number) => isSameDetail(detail, second.details[index]))
  );
}

function isSameDetail(first: IShellStatusDetail, second: IShellStatusDetail): boolean {
  return (
    first.label === second.label &&
    first.value === second.value &&
    (first.isNested ?? false) === (second.isNested ?? false)
  );
}
