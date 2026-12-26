import { Nullable, Optional } from "@xrf/types";
import {
  CSSProperties,
  MouseEvent,
  MouseEventHandler,
  ReactElement,
  ReactNode,
  useCallback,
  useEffect,
  useId,
  useState,
} from "react";

import { EditorIconAction } from "#/editor/icon-action";
import { BaseComponentProps } from "#/element-types";
import { Popover } from "#/overlay";

import { TEditorPopoverKind } from "./editor-popover-kind";

/**
 * Corner mark of each trigger kind: a triangle when a click opens the popover, a dot when it switches.
 */
const CUE_SX: Readonly<Record<TEditorPopoverKind, CSSProperties>> = {
  popover: {
    width: 0,
    height: 0,
    borderLeft: "4px solid transparent",
    borderBottom: "4px solid currentColor",
  },
  toggle: {
    width: 4,
    height: 4,
    borderRadius: "50%",
    backgroundColor: "currentColor",
  },
};

/**
 * Minimum distance between a popover and the window's edge, in pixels.
 */
const WINDOW_MARGIN: number = 16;

/**
 * Returns the maximum height of a popover in pixels, so a tall one scrolls instead of moving over its trigger.
 *
 * @param anchor - Trigger the popover opens from.
 * @param placement - Side of the trigger the popover opens on.
 * @returns Room between the trigger and the window's margin on that side.
 */
function toPopoverMaxHeight(anchor: HTMLElement, placement: "top" | "bottom"): number {
  const rect: DOMRect = anchor.getBoundingClientRect();

  return Math.max(0, (placement === "top" ? rect.top : window.innerHeight - rect.bottom) - WINDOW_MARGIN);
}

interface IEditorPopoverActionProps extends BaseComponentProps {
  label: string;
  description: string;
  icon: ReactNode;
  isDisabled?: boolean;
  /** Whether the value behind the popover differs from its default, drawn as a toggle that is on. */
  isActive?: boolean;
  /** Side of the trigger on which the popover opens. */
  placement?: "top" | "bottom";
  /** Effect of a click, shown by the corner mark; `toggle` needs an `onClick`. */
  kind?: TEditorPopoverKind;
  /** Replaces opening the popover on a click; a right click still opens it. */
  onClick?: MouseEventHandler<HTMLButtonElement>;
  /** Popover content, or a function that receives a callback closing the popover. */
  children: ReactNode | ((close: () => void) => ReactNode);
}

/**
 * Compact icon trigger that owns a named popover dialog and its open state.
 */
export function EditorPopoverAction({
  "data-testid": dataTestId = "editor-popover-action",
  id,
  className,
  label,
  description,
  icon,
  isDisabled = false,
  isActive = false,
  placement = "bottom",
  kind = "popover",
  onClick,
  children,
}: IEditorPopoverActionProps): ReactElement {
  const [anchor, setAnchor] = useState<Nullable<HTMLButtonElement>>(null);
  const [maxHeight, setMaxHeight] = useState<Optional<number>>(undefined);
  const dialogId: string = useId();
  const isOpen: boolean = anchor !== null && !isDisabled;

  const onOpen = useCallback(
    (event: MouseEvent<HTMLButtonElement>) => {
      setMaxHeight(toPopoverMaxHeight(event.currentTarget, placement));
      setAnchor(event.currentTarget);
    },
    [placement]
  );

  const onContextMenu = useCallback(
    (event: MouseEvent<HTMLButtonElement>) => {
      event.preventDefault();
      onOpen(event);
    },
    [onOpen]
  );

  const onClose = useCallback(() => setAnchor(null), []);

  useEffect(() => {
    if (isDisabled) {
      setAnchor(null);
    }
  }, [isDisabled]);

  // The room beside the trigger changes with the window's size.
  useEffect(() => {
    if (!isOpen || anchor === null) {
      return;
    }

    const opened: HTMLElement = anchor;

    function onResize(): void {
      setMaxHeight(toPopoverMaxHeight(opened, placement));
    }

    window.addEventListener("resize", onResize);

    return () => window.removeEventListener("resize", onResize);
  }, [isOpen, anchor, placement]);

  return (
    <>
      <EditorIconAction
        data-testid={dataTestId}
        aria-haspopup={"dialog"}
        data-cue={kind}
        aria-expanded={isOpen}
        aria-controls={isOpen ? dialogId : undefined}
        id={id}
        className={className}
        label={label}
        description={description}
        title={label}
        icon={icon}
        isActive={isActive}
        isDisabled={isDisabled}
        // Corner mark of the trigger's kind.
        sx={{
          position: "relative",
          "&::after": {
            content: '""',
            position: "absolute",
            right: 2,
            bottom: 2,
            opacity: 0.7,
            ...CUE_SX[kind],
          },
        }}
        onClick={onClick ?? onOpen}
        onContextMenu={onContextMenu}
      />

      <Popover
        anchorEl={anchor}
        open={isOpen}
        anchorOrigin={{ vertical: placement, horizontal: "center" }}
        transformOrigin={{ vertical: placement === "top" ? "bottom" : "top", horizontal: "center" }}
        marginThreshold={WINDOW_MARGIN}
        slotProps={{ paper: { id: dialogId, role: "dialog", "aria-label": label, style: { maxHeight } } }}
        onClose={onClose}
      >
        {typeof children === "function" ? children(onClose) : children}
      </Popover>
    </>
  );
}
