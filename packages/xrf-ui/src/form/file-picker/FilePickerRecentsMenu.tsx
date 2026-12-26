import { isSamePath, truncatePathHead } from "@xrf/path";
import { Nullable } from "@xrf/types";
import { formatDistanceToNowStrict } from "date-fns";
import { MouseEvent, ReactElement } from "react";

import { IconButton } from "#/button";
import { CheckIcon } from "#/icons/check";
import { CloseIcon } from "#/icons/close";
import { ListItemText } from "#/list";
import { Menu, MenuItem } from "#/menu";
import { Tooltip } from "#/overlay";
import { MONOSPACE_CHARACTER_WIDTH } from "#/theme";
import { Typography } from "#/typography";

import { IPathFieldRecents, IPathRecord } from "./path-field-recents";

/**
 * Row width in pixels taken by everything but the path: the check mark, the age, the forget button and padding.
 */
const ROW_FURNITURE_WIDTH: number = 190;

/**
 * Fewest characters a path is shortened to; in a narrower row the text is clipped.
 */
const MINIMUM_LABEL_LIMIT: number = 16;

/**
 * Menu width in pixels while the field is unmeasured or reports no width.
 */
const FALLBACK_MENU_WIDTH: number = 560;

/**
 * Computes how many characters of a path fit in one row.
 *
 * @param width - Width of the menu, in pixels.
 * @returns The character limit, never below the minimum.
 */
function resolveLabelLimit(width: number): number {
  return Math.max(MINIMUM_LABEL_LIMIT, Math.floor((width - ROW_FURNITURE_WIDTH) / MONOSPACE_CHARACTER_WIDTH));
}

interface IFilePickerRecentsMenuProps {
  isOpen: boolean;
  /**
   * Field the menu opens under and whose width it takes.
   */
  anchor: Nullable<HTMLElement>;
  recents: IPathFieldRecents;
  /** Path now in the field, marked in the list rather than hidden so the rows do not shift. */
  currentPath?: Nullable<string>;
  onClose: () => void;
}

/**
 * Menu of the paths this field used before.
 */
export function FilePickerRecentsMenu({
  isOpen,
  anchor,
  recents,
  currentPath = null,
  onClose,
}: IFilePickerRecentsMenuProps): ReactElement {
  const width: number = anchor?.offsetWidth || FALLBACK_MENU_WIDTH;

  return (
    <Menu
      open={Boolean(isOpen && anchor)}
      anchorEl={anchor}
      anchorOrigin={{ horizontal: "left", vertical: "bottom" }}
      transformOrigin={{ horizontal: "left", vertical: "top" }}
      slotProps={{ paper: { className: "max-w-full", style: { width } } }}
      onClose={onClose}
    >
      {recents.records.map((it: IPathRecord) => {
        const isCurrent: boolean = currentPath !== null && isSamePath(it.path, currentPath);

        return (
          <MenuItem
            key={it.path}
            className={"gap-2"}
            selected={isCurrent}
            onClick={() => {
              recents.pick(it.path);
              onClose();
            }}
          >
            <div className={"flex w-5 shrink-0 justify-center"}>
              {isCurrent ? <CheckIcon fontSize={"small"} color={"primary"} /> : null}
            </div>

            <Tooltip describeChild placement={"top"} title={it.path}>
              <ListItemText
                className={"min-w-0"}
                primary={truncatePathHead(it.path, resolveLabelLimit(width))}
                slotProps={{ primary: { className: "monospace overflow-hidden whitespace-nowrap" } }}
              />
            </Tooltip>

            <Typography className={"shrink-0 text-text-secondary"} variant={"caption"}>
              {formatDistanceToNowStrict(it.at, { addSuffix: true })}
            </Typography>

            <Tooltip describeChild title={"Forget"}>
              <IconButton
                aria-label={`Forget ${it.path}`}
                className={"shrink-0"}
                size={"small"}
                // Keeps the click from the row underneath, which would fill the field with the forgotten path.
                onClick={(event: MouseEvent<HTMLElement>) => {
                  event.stopPropagation();
                  recents.forget(it.path);
                }}
              >
                <CloseIcon fontSize={"inherit"} />
              </IconButton>
            </Tooltip>
          </MenuItem>
        );
      })}
    </Menu>
  );
}
