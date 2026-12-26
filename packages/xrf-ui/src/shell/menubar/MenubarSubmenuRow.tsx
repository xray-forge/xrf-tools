import { KeyboardEvent, MouseEvent, PointerEventHandler, ReactElement, RefCallback } from "react";

import { ChevronRightIcon } from "#/icons/chevron-right";
import { ListItemText } from "#/list";
import { MenuItem } from "#/menu";
import { cn } from "#/theme";

import { IMenubarSubmenu } from "./menubar-menu";

/**
 * Options of opening a submenu; one opened from the keyboard focuses its first row.
 */
export interface IMenubarSubmenuOpenOptions {
  isFromKeyboard: boolean;
}

interface IMenubarSubmenuRowProps {
  submenu: IMenubarSubmenu;
  /** Receives the row's element, which anchors the submenu and takes the focus back as it closes. */
  rowRef: RefCallback<HTMLLIElement>;
  isOpen: boolean;
  onOpen: (options: IMenubarSubmenuOpenOptions) => void;
  onPointerEnter: PointerEventHandler<HTMLElement>;
}

/**
 * Row that opens a submenu, with an icon, a label and an arrow, marked while the submenu is open.
 */
export function MenubarSubmenuRow({
  submenu,
  rowRef,
  isOpen,
  onOpen,
  onPointerEnter,
}: IMenubarSubmenuRowProps): ReactElement {
  return (
    <MenuItem
      ref={rowRef}
      aria-expanded={isOpen}
      aria-haspopup={"menu"}
      className={cn("mx-1 min-h-7 gap-2 rounded-control px-2 py-0.5", isOpen ? "bg-action-selected" : null)}
      dense={true}
      disabled={submenu.isDisabled}
      role={"menuitem"}
      // Enter and Space also click the row, and such a click has a `detail` of zero.
      onClick={(event: MouseEvent<HTMLElement>) => onOpen({ isFromKeyboard: event.detail === 0 })}
      onKeyDown={(event: KeyboardEvent<HTMLElement>) => {
        if (event.key === "ArrowRight") {
          event.preventDefault();
          event.stopPropagation();
          onOpen({ isFromKeyboard: true });
        }
      }}
      onPointerEnter={onPointerEnter}
    >
      <span aria-hidden={true} className={"flex w-4 shrink-0 justify-center text-text-secondary [&>svg]:text-base"}>
        {submenu.icon}
      </span>

      <ListItemText className={"my-0"} primary={submenu.label} slotProps={{ primary: { variant: "body2" } }} />

      <ChevronRightIcon aria-hidden={true} className={"ml-auto shrink-0 text-base text-text-secondary"} />
    </MenuItem>
  );
}
