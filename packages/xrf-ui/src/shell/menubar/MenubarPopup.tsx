import { PointerEventHandler, ReactElement, ReactNode, useMemo } from "react";

import { Paper } from "#/layout/card";
import { Popper } from "#/overlay";

/**
 * Placement of an open menu: under its menubar button, or beside its row for a submenu.
 */
export type TMenubarPopupPlacement = "bottom-start" | "right-start";

/**
 * Gap between an open menu and the window's edges, in pixels.
 */
const POPUP_EDGE_GAP: number = 8;

/**
 * Gap between a menu and its menubar button, in pixels.
 */
const POPUP_MENU_OFFSET: number = 4;

/**
 * Popper modifier that shifts a menu to keep it inside the window.
 */
const POPUP_OVERFLOW_MODIFIER = { name: "preventOverflow", options: { padding: POPUP_EDGE_GAP } } as const;

/**
 * Popper modifiers of each placement.
 *
 * A submenu's offset cancels the list's padding and the surface's border, so its first row aligns with the row opening
 * it.
 */
const POPUP_MODIFIERS: Record<TMenubarPopupPlacement, Array<{ name: string; options: object }>> = {
  "bottom-start": [{ name: "offset", options: { offset: [0, POPUP_MENU_OFFSET] } }, POPUP_OVERFLOW_MODIFIER],
  "right-start": [{ name: "offset", options: { offset: [-5, 2] } }, POPUP_OVERFLOW_MODIFIER],
};

interface IMenubarPopupProps {
  anchor: HTMLElement;
  placement: TMenubarPopupPlacement;
  children: ReactNode;
  onPointerEnter?: PointerEventHandler<HTMLElement>;
}

/**
 * Surface of an open menu, placed beside its opener above everything else.
 *
 * A menu taller than the window scrolls. Each submenu has a surface of its own, so the scrolling never clips it.
 */
export function MenubarPopup({ anchor, placement, children, onPointerEnter }: IMenubarPopupProps): ReactElement {
  // Largest height before the menu scrolls: down to the window's bottom for a menubar's menu, which cannot move above
  // its button, or the window's height for a submenu. Measured once, since the opener does not move.
  const maxHeight: string = useMemo(() => {
    const top: number =
      placement === "bottom-start" ? anchor.getBoundingClientRect().bottom + POPUP_MENU_OFFSET : POPUP_EDGE_GAP;

    return `calc(100vh - ${top + POPUP_EDGE_GAP}px)`;
  }, [anchor, placement]);

  return (
    <Popper
      // The list inside has the menu role; without this the popper would be announced as a tooltip.
      role={"presentation"}
      open={true}
      anchorEl={anchor}
      placement={placement}
      modifiers={POPUP_MODIFIERS[placement]}
      sx={{ zIndex: "modal" }}
    >
      <Paper
        className={"overflow-y-auto rounded-surface border border-divider"}
        elevation={8}
        style={{ maxHeight }}
        onPointerEnter={onPointerEnter}
      >
        {children}
      </Paper>
    </Popper>
  );
}
