import { ReactElement } from "react";

import { CaptionGlyph } from "./CaptionGlyph";

/**
 * Restore glyph of two offset squares, as Windows draws it.
 */
export function RestoreGlyph(): ReactElement {
  return (
    <CaptionGlyph>
      <path d={"M2.5 2.5V0.5h7v7h-2"} />
      <rect x={"0.5"} y={"2.5"} width={"7"} height={"7"} />
    </CaptionGlyph>
  );
}
