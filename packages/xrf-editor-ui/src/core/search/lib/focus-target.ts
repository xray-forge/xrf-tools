import { CommandType } from "@wirestate/core";
import { useOnCommand } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { RefObject } from "react";

/**
 * Command bus message that focuses the search field on screen.
 */
export const FOCUS_SEARCH_FIELD_COMMAND: CommandType = Symbol("@/search/focus-field");

/**
 * Makes a field the target of `FOCUS_SEARCH_FIELD_COMMAND` while it is mounted.
 *
 * The newest mounted field handles the command, and `CommandBus.hasHandler` returns whether there is one.
 *
 * @param inputRef - Field to focus and select.
 */
export function useSearchFocusTarget(inputRef: RefObject<Nullable<HTMLInputElement>>): void {
  useOnCommand(FOCUS_SEARCH_FIELD_COMMAND, () => {
    inputRef.current?.focus();
    inputRef.current?.select();
  });
}
