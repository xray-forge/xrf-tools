import { Nullable } from "@xrf/types";
import { KeyboardEvent, ReactElement, Ref, RefObject, useRef } from "react";

import { IconButton } from "#/button";
import { BaseComponentProps } from "#/element-types";
import { ClearIcon } from "#/icons/clear";
import { SearchIcon } from "#/icons/search";
import { InputAdornment, TextField } from "#/input";
import { Tooltip } from "#/overlay";
import { useForkRef } from "#/react/fork-ref";

export interface IEditorFilterInputProps extends BaseComponentProps {
  ariaLabel: string;
  /** Ref to the input, for an owner that focuses it. */
  inputRef?: RefObject<Nullable<HTMLInputElement>>;
  query: string;
  placeholder: string;
  /** Keyboard shortcut that focuses the field, shown while it is empty. */
  chord?: string;
  /** Clears the owner's search state; by default the query is set empty. */
  onClear?: () => void;
  /** Receives keys pressed in the input, not on the clear button, to drive a result list. */
  onKeyDown?: (event: KeyboardEvent<HTMLElement>) => void;
  onQueryChange: (query: string) => void;
}

/**
 * Controlled filter field that returns focus to its input after clearing.
 */
export function EditorFilterInput({
  "data-testid": dataTestId = "editor-filter-input",
  id,
  className,
  ariaLabel,
  inputRef,
  query,
  placeholder,
  chord,
  onClear,
  onKeyDown,
  onQueryChange,
}: IEditorFilterInputProps): ReactElement {
  const ownRef = useRef<Nullable<HTMLInputElement>>(null);
  const handleRef: Ref<HTMLInputElement> = useForkRef(ownRef, inputRef);

  function clear(): void {
    if (onClear) {
      onClear();
    } else {
      onQueryChange("");
    }

    ownRef.current?.focus();
  }

  return (
    <TextField
      data-testid={dataTestId}
      id={id}
      className={className}
      inputRef={handleRef}
      fullWidth
      size={"small"}
      value={query}
      placeholder={placeholder}
      slotProps={{
        htmlInput: { "aria-label": ariaLabel, onKeyDown },
        input: {
          startAdornment: (
            <InputAdornment position={"start"}>
              <SearchIcon fontSize={"small"} />
            </InputAdornment>
          ),
          // The shortcut and the clear button share one place, so neither changes the field's width.
          endAdornment: query ? (
            <InputAdornment position={"end"}>
              <Tooltip title={"Clear filter"}>
                <IconButton aria-label={"Clear filter"} edge={"end"} onClick={clear}>
                  <ClearIcon fontSize={"small"} />
                </IconButton>
              </Tooltip>
            </InputAdornment>
          ) : chord ? (
            <InputAdornment position={"end"}>
              <div
                aria-hidden={true}
                className={
                  "rounded-surface border border-divider px-1 text-badge leading-4 whitespace-nowrap text-text-secondary"
                }
              >
                {chord}
              </div>
            </InputAdornment>
          ) : null,
        },
      }}
      onChange={(event) => onQueryChange(event.target.value)}
    />
  );
}
