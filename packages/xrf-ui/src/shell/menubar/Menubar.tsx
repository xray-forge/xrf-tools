import { Nullable } from "@xrf/types";
import { KeyboardEvent, ReactElement, useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";

import { BaseComponentProps } from "#/element-types";
import { ClickAwayListener } from "#/overlay";
import { cn } from "#/theme";
import { Typography } from "#/typography";

import { IMenubarItem, IMenubarMenu } from "./menubar-menu";
import { MenubarList } from "./MenubarList";
import { MenubarPopup } from "./MenubarPopup";

interface IMenubarOpening {
  index: number;
  /** Whether the menu was opened from the keyboard, which focuses its first row. */
  isFromKeyboard: boolean;
}

interface IMenubarProps extends BaseComponentProps {
  /** Name of the bar for assistive technology. */
  label: string;
  menus: ReadonlyArray<IMenubarMenu>;
  /** Whether the first menu opens as the bar appears, for a bar shown by a click; otherwise it is only marked. */
  isFirstMenuOpen?: boolean;
  /** Hides the bar: on Escape, Tab, a click elsewhere, the window losing focus or a chosen row. */
  onCollapse: () => void;
}

/**
 * Desktop menubar that takes the focus as it appears and closes through `onCollapse`.
 */
export function Menubar({
  "data-testid": dataTestId = "menubar",
  id,
  className,
  label,
  menus,
  isFirstMenuOpen = false,
  onCollapse,
}: IMenubarProps): ReactElement {
  const root = useRef<Nullable<HTMLDivElement>>(null);
  const buttons = useRef<Array<Nullable<HTMLElement>>>([]);
  const returnFocus = useRef<Nullable<Element>>(null);

  const [rawFocusIndex, setFocusIndex] = useState<number>(0);
  const [opening, setOpening] = useState<Nullable<IMenubarOpening>>(null);

  // Clamped because a tool can remove its menu while the bar is open, which would leave no button to focus.
  const focusIndex: number = Math.min(rawFocusIndex, menus.length - 1);
  const openIndex: number = opening && opening.index < menus.length ? opening.index : -1;

  const openMenu: Nullable<IMenubarMenu> = openIndex < 0 ? null : menus[openIndex];
  const anchor: Nullable<HTMLElement> = openIndex < 0 ? null : (buttons.current[openIndex] ?? null);

  /**
   * Hides the bar synchronously, so that a chosen row's action and the restored focus run with the bar and its open
   * menu gone. Shortcuts check for an open menu.
   */
  const collapse = useCallback(
    ({ isFocusReturned }: { isFocusReturned: boolean }) => {
      const target: Nullable<Element> = returnFocus.current;

      flushSync(onCollapse);

      if (isFocusReturned && target instanceof HTMLElement) {
        target.focus();
      }
    },
    [onCollapse]
  );

  const focusButton = useCallback(
    (index: number): number => {
      const wrapped: number = (index + menus.length) % menus.length;

      setFocusIndex(wrapped);
      buttons.current[wrapped]?.focus();

      return wrapped;
    },
    [menus.length]
  );

  const open = useCallback(
    ({ index, isFromKeyboard }: IMenubarOpening) => setOpening({ index: focusButton(index), isFromKeyboard }),
    [focusButton]
  );

  const close = useCallback(() => {
    if (openIndex >= 0) {
      focusButton(openIndex);
    }

    setOpening(null);
  }, [focusButton, openIndex]);

  const onChoose = useCallback(
    (item: IMenubarItem) => {
      // A switch keeps its menu open, so several can be changed in one visit.
      if (item.isChecked === undefined) {
        collapse({ isFocusReturned: false });
      }

      item.onSelect();
    },
    [collapse]
  );

  const onButtonClick = useCallback(
    (index: number) => (index === openIndex ? close() : open({ index, isFromKeyboard: false })),
    [close, open, openIndex]
  );

  // Pointing also moves the focus, so the pointer and the keyboard never mark two menus.
  const onButtonPointerEnter = useCallback(
    (index: number) => {
      if (openIndex < 0) {
        focusButton(index);
      } else if (index !== openIndex) {
        open({ index, isFromKeyboard: false });
      }
    },
    [focusButton, open, openIndex]
  );

  const onButtonKeyDown = useCallback(
    (event: KeyboardEvent<HTMLElement>, index: number) => {
      switch (event.key) {
        case "ArrowRight":
        case "ArrowLeft": {
          const next: number = index + (event.key === "ArrowRight" ? 1 : -1);

          if (openIndex >= 0) {
            open({ index: next, isFromKeyboard: true });
          } else {
            focusButton(next);
          }

          break;
        }
        case "ArrowDown":
          open({ index, isFromKeyboard: true });
          break;
        case "Home":
          focusButton(0);
          break;
        case "End":
          focusButton(menus.length - 1);
          break;
        case "Escape":
        case "Tab":
          collapse({ isFocusReturned: true });
          break;
        default:
          return;
      }

      event.preventDefault();
      // Stops handled keys from also acting as shortcuts.
      event.stopPropagation();
    },
    [collapse, focusButton, menus.length, open, openIndex]
  );

  const onPopupKeyDown = useCallback(
    (event: KeyboardEvent<HTMLElement>) => {
      if (openIndex < 0) {
        return;
      }

      switch (event.key) {
        case "ArrowRight":
          open({ index: openIndex + 1, isFromKeyboard: true });
          break;
        case "ArrowLeft":
          open({ index: openIndex - 1, isFromKeyboard: true });
          break;
        case "Escape":
        case "Tab":
          collapse({ isFocusReturned: true });
          break;
        default:
          // The list moves its own focus, and its keys must not act as shortcuts either.
          event.stopPropagation();

          return;
      }

      event.preventDefault();
      event.stopPropagation();
    },
    [collapse, open, openIndex]
  );

  // Runs once the buttons are mounted, since an open menu is placed under its button.
  useLayoutEffect(() => {
    returnFocus.current = document.activeElement;
    buttons.current[0]?.focus();

    if (isFirstMenuOpen) {
      setOpening({ index: 0, isFromKeyboard: false });
    }
  }, [isFirstMenuOpen]);

  // Returns the focus to the bar when a removed menu took its focused button away; otherwise Escape would not reach the
  // bar.
  useLayoutEffect(() => {
    if (openIndex < 0 && !root.current?.contains(document.activeElement)) {
      buttons.current[focusIndex]?.focus();
    }
  }, [focusIndex, openIndex, menus.length]);

  // Closes the bar when the window loses focus, as a native menu does.
  useEffect(() => {
    function onBlur(): void {
      collapse({ isFocusReturned: false });
    }

    window.addEventListener("blur", onBlur);

    return () => window.removeEventListener("blur", onBlur);
  }, [collapse]);

  return (
    <ClickAwayListener mouseEvent={"onPointerDown"} onClickAway={() => collapse({ isFocusReturned: false })}>
      <div
        ref={root}
        data-testid={dataTestId}
        aria-label={label}
        id={id}
        className={cn("flex h-full shrink-0 items-center gap-0.5", className)}
        role={"menubar"}
      >
        {menus.map((menu: IMenubarMenu, index: number) => {
          const isOpen: boolean = openIndex === index;

          return (
            <Typography
              key={menu.id}
              ref={(element: Nullable<HTMLElement>) => {
                buttons.current[index] = element;
              }}
              aria-expanded={isOpen}
              aria-haspopup={"menu"}
              className={cn(
                "shrink-0 cursor-pointer appearance-none rounded-control border-0 bg-transparent px-2 py-0.5",
                // Marks the current button on `focus` rather than `focus-visible`, since the bar itself moves the
                // focus, also after a click.
                isOpen
                  ? "bg-action-selected text-text-primary"
                  : "text-text-secondary hover:bg-action-hover focus:bg-action-hover focus:text-text-primary",
                "outline-none"
              )}
              component={"button"}
              noWrap={true}
              role={"menuitem"}
              tabIndex={index === focusIndex ? 0 : -1}
              type={"button"}
              variant={"body2"}
              onClick={() => onButtonClick(index)}
              onKeyDown={(event: KeyboardEvent<HTMLElement>) => onButtonKeyDown(event, index)}
              onPointerEnter={() => onButtonPointerEnter(index)}
            >
              {menu.label}
            </Typography>
          );
        })}

        {openMenu && anchor ? (
          <MenubarPopup key={openMenu.id} anchor={anchor} placement={"bottom-start"}>
            <MenubarList
              label={openMenu.label}
              sections={openMenu.getSections()}
              focus={opening?.isFromKeyboard ? "first-row" : "list"}
              onKeyDown={onPopupKeyDown}
              onChoose={onChoose}
            />
          </MenubarPopup>
        ) : null}
      </div>
    </ClickAwayListener>
  );
}
