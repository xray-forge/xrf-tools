import { ReactElement, ReactNode } from "react";

interface ICaptionGlyphProps {
  children: ReactNode;
}

/**
 * Caption glyph drawn as Windows does, in a 10x10 box with a hairline stroke.
 *
 * Icon sets round the corners and thicken the strokes, which looks unlike a window's own button.
 */
export function CaptionGlyph({ children }: ICaptionGlyphProps): ReactElement {
  return (
    <svg viewBox={"0 0 10 10"} aria-hidden={true} className={"size-2.5 fill-none stroke-current stroke-1"}>
      {children}
    </svg>
  );
}
