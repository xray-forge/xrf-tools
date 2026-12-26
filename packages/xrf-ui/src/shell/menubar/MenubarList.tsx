import { Nullable } from "@xrf/types";
import { FocusEvent, KeyboardEvent, ReactElement, useCallback, useEffect, useRef, useState } from "react";

import { Divider } from "#/layout/stack";
import { MenuList } from "#/menu";

import { IMenubarItem, IMenubarSubmenu, isMenubarSubmenu, TMenubarEntry } from "./menubar-menu";
import { MenubarPopup } from "./MenubarPopup";
import { MenubarRow } from "./MenubarRow";
import { IMenubarSubmenuOpenOptions, MenubarSubmenuRow } from "./MenubarSubmenuRow";

/**
 * Focus a list takes as it appears: the list itself, its first row or none.
 */
export type TMenubarListFocus = "list" | "first-row" | "none";

interface ISubmenuOpening extends IMenubarSubmenuOpenOptions {
  id: string;
}

/**
 * Time the pointer rests on a row before its submenu opens or the open one closes, in milliseconds.
 *
 * The delay lets the pointer cross other rows on the way into an open submenu.
 */
const SUBMENU_HOVER_DELAY_MS: number = 200;

/**
 * Finds a submenu row by id.
 *
 * @param sections - Sections of the list.
 * @param id - Id of the submenu row.
 * @returns The row, or null when the list no longer holds it.
 */
function findSubmenu(sections: ReadonlyArray<ReadonlyArray<TMenubarEntry>>, id: string): Nullable<IMenubarSubmenu> {
  for (const entries of sections) {
    for (const entry of entries) {
      if (isMenubarSubmenu(entry) && entry.id === id) {
        return entry;
      }
    }
  }

  return null;
}

interface IMenubarListProps {
  /** Name of the list for assistive technology. */
  label: string;
  sections: ReadonlyArray<ReadonlyArray<TMenubarEntry>>;
  focus: TMenubarListFocus;
  /** Closes this list and returns the focus to the row that opened it; unset for a menubar's own menu. */
  onClose?: () => void;
  /** Receives the keys the list leaves to its menubar: Left, Right, Escape and Tab. */
  onKeyDown?: (event: KeyboardEvent<HTMLElement>) => void;
  onChoose: (item: IMenubarItem) => void;
}

/**
 * Rows of an open menu, with dividers between sections and an open submenu beside its row.
 *
 * A submenu opens when the pointer rests on its row, on a click or on the right arrow. It closes on the left arrow or
 * Escape.
 */
export function MenubarList({ label, sections, focus, onClose, onKeyDown, onChoose }: IMenubarListProps): ReactElement {
  const list = useRef<Nullable<HTMLUListElement>>(null);
  const rows = useRef<Map<string, HTMLElement>>(new Map());
  const hoverTimer = useRef<Nullable<ReturnType<typeof setTimeout>>>(null);

  const [opening, setOpening] = useState<Nullable<ISubmenuOpening>>(null);

  const isSubmenu: boolean = onClose !== undefined;
  const submenu: Nullable<IMenubarSubmenu> = opening ? findSubmenu(sections, opening.id) : null;
  const anchor: Nullable<HTMLElement> = submenu ? (rows.current.get(submenu.id) ?? null) : null;

  const cancelHover = useCallback(() => {
    if (hoverTimer.current !== null) {
      clearTimeout(hoverTimer.current);
      hoverTimer.current = null;
    }
  }, []);

  const openSubmenu = useCallback(
    (next: ISubmenuOpening) => {
      cancelHover();
      setOpening(next);
    },
    [cancelHover]
  );

  const closeSubmenu = useCallback(() => {
    cancelHover();
    setOpening(null);

    if (opening) {
      rows.current.get(opening.id)?.focus();
    }
  }, [cancelHover, opening]);

  const onRowPointerEnter = useCallback(
    (id: Nullable<string>) => {
      cancelHover();

      if ((opening?.id ?? null) !== id) {
        hoverTimer.current = setTimeout(
          () => setOpening(id === null ? null : { id, isFromKeyboard: false }),
          SUBMENU_HOVER_DELAY_MS
        );
      }
    },
    [cancelHover, opening]
  );

  // Closes the submenu when the focus moves to another row of this list.
  const onFocus = useCallback(
    (event: FocusEvent<HTMLElement>) => {
      if (opening && list.current?.contains(event.target) && event.target !== rows.current.get(opening.id)) {
        cancelHover();
        setOpening(null);
      }
    },
    [cancelHover, opening]
  );

  const onListKeyDown = useCallback(
    (event: KeyboardEvent<HTMLElement>) => {
      // A key from a submenu bubbles here through the React tree, already handled or passed on by that submenu.
      if (!list.current?.contains(event.target as Node)) {
        onKeyDown?.(event);

        return;
      }

      if (isSubmenu && (event.key === "ArrowLeft" || event.key === "Escape")) {
        event.preventDefault();
        event.stopPropagation();
        onClose?.();

        return;
      }

      // The right arrow still opens the menubar's next menu, and Tab still hides the bar. Any other key stays in this
      // submenu, so the parent list neither moves its focus nor searches its rows.
      if (isSubmenu && event.key !== "ArrowRight" && event.key !== "Tab") {
        event.stopPropagation();

        return;
      }

      onKeyDown?.(event);
    },
    [isSubmenu, onClose, onKeyDown]
  );

  // `MenuList` looks for the row to focus among its direct children and does not accept fragments.
  const children: Array<ReactElement> = sections.flatMap((entries: ReadonlyArray<TMenubarEntry>, index: number) => [
    ...(index > 0 ? [<Divider key={`divider-${index}`} className={"my-1"} />] : []),
    ...entries.map((entry: TMenubarEntry) =>
      isMenubarSubmenu(entry) ? (
        <MenubarSubmenuRow
          key={entry.id}
          submenu={entry}
          rowRef={(element: Nullable<HTMLLIElement>) => {
            if (element) {
              rows.current.set(entry.id, element);
            } else {
              rows.current.delete(entry.id);
            }
          }}
          isOpen={opening?.id === entry.id}
          onOpen={(options: IMenubarSubmenuOpenOptions) => openSubmenu({ id: entry.id, ...options })}
          onPointerEnter={() => onRowPointerEnter(entry.id)}
        />
      ) : (
        <MenubarRow key={entry.id} item={entry} onChoose={onChoose} onPointerEnter={() => onRowPointerEnter(null)} />
      )
    ),
  ]);

  useEffect(() => cancelHover, [cancelHover]);

  return (
    <MenuList
      ref={list}
      // The list takes the focus to receive keys when a menu is opened by pointing, so it draws no focus ring.
      className={"min-w-44 py-1 outline-none"}
      aria-label={label}
      autoFocus={focus === "list"}
      autoFocusItem={focus === "first-row"}
      dense={true}
      variant={"menu"}
      onFocus={onFocus}
      onKeyDown={onListKeyDown}
    >
      {children}

      {submenu && anchor ? (
        <MenubarPopup key={submenu.id} anchor={anchor} placement={"right-start"} onPointerEnter={cancelHover}>
          <MenubarList
            label={submenu.label}
            sections={submenu.sections}
            focus={opening?.isFromKeyboard ? "first-row" : "none"}
            onClose={closeSubmenu}
            onChoose={onChoose}
          />
        </MenubarPopup>
      ) : null}
    </MenuList>
  );
}
