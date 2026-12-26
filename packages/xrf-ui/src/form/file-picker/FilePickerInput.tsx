import { Nullable, Optional } from "@xrf/types";
import { ChangeEvent, ReactElement, useId, useState } from "react";

import { IconButton } from "#/button";
import { BaseComponentProps } from "#/element-types";
import { ClearIcon } from "#/icons/clear";
import { FolderOpenIcon } from "#/icons/folder-open";
import { HistoryIcon } from "#/icons/history";
import { TextField } from "#/input";
import { Tooltip } from "#/overlay";
import { POPOVER_INPUT_SX } from "#/theme/sx";

import { FilePickerRecentsMenu } from "./FilePickerRecentsMenu";
import { IPathFieldRecents } from "./path-field-recents";

export interface IFilePickerInputProps extends BaseComponentProps {
  /** Ids of the description and validation message rendered by the enclosing row. */
  "aria-describedby"?: string;
  placeholder?: string;
  value?: Nullable<string>;
  isDisabled?: boolean;
  isInvalid?: boolean;
  /** Whether the field and its buttons take the height of a popover or panel row. */
  isCompact?: boolean;
  onSelect: () => void;
  /** Enables typing and pasting; without it the field only shows the path the dialog returned. */
  onChange?: (value: string) => void;
  onClear?: () => void;
  /** Paths used before; when absent or empty, the history button is hidden. */
  recents?: IPathFieldRecents;
}

/**
 * Path field with clear, recent paths and browse buttons, in monospace.
 */
export function FilePickerInput({
  "data-testid": dataTestId,
  "aria-describedby": describedBy,
  id,
  className,
  placeholder = "Not selected",
  value,
  isDisabled,
  isInvalid,
  isCompact = false,
  onSelect,
  onChange,
  onClear,
  recents,
}: IFilePickerInputProps): ReactElement {
  // A compact field is lower than the default buttons, so its buttons shrink to fit.
  const buttonClassName: Optional<string> = isCompact ? "p-0.5 [&>svg]:text-base" : undefined;

  const generatedId: string = useId();
  const controlId: string = id ?? generatedId;

  // The history menu is anchored to the field, whose width it takes, not to the button that opens it.
  const [field, setField] = useState<Nullable<HTMLElement>>(null);
  const [isRecentsOpen, setRecentsOpen] = useState<boolean>(false);

  // The history button is hidden while there is nothing to show.
  const hasRecents: boolean = Boolean(recents?.records.length);

  const control: ReactElement = (
    <TextField
      ref={setField}
      data-testid={dataTestId}
      id={controlId}
      className={className}
      fullWidth
      size={"small"}
      placeholder={placeholder}
      disabled={isDisabled}
      error={isInvalid}
      value={value ?? ""}
      slotProps={{
        htmlInput: {
          "aria-describedby": describedBy,
          className: "monospace",
          spellCheck: false,
          autoComplete: "off",
        },
        input: {
          readOnly: !onChange,
          sx: isCompact ? POPOVER_INPUT_SX : undefined,
          endAdornment: (
            <div className={"flex shrink-0"}>
              {value && onClear ? (
                <Tooltip describeChild title={"Clear"}>
                  <span>
                    <IconButton
                      className={buttonClassName}
                      aria-label={"Clear"}
                      disabled={isDisabled}
                      onClick={onClear}
                    >
                      <ClearIcon fontSize={"small"} />
                    </IconButton>
                  </span>
                </Tooltip>
              ) : null}

              {hasRecents ? (
                <Tooltip describeChild title={"Recent paths"}>
                  <span>
                    <IconButton
                      className={buttonClassName}
                      aria-label={"Recent paths"}
                      disabled={isDisabled}
                      onClick={() => setRecentsOpen(true)}
                    >
                      <HistoryIcon fontSize={"small"} />
                    </IconButton>
                  </span>
                </Tooltip>
              ) : null}

              <Tooltip describeChild title={"Browse"}>
                <span>
                  <IconButton
                    className={buttonClassName}
                    aria-label={"Browse"}
                    disabled={isDisabled}
                    onClick={onSelect}
                  >
                    <FolderOpenIcon fontSize={"small"} />
                  </IconButton>
                </span>
              </Tooltip>
            </div>
          ),
        },
      }}
      onChange={(event: ChangeEvent<HTMLInputElement>) => onChange?.(event.target.value)}
    />
  );

  // The menu is kept out of the field's adornment, where its focus trap would sit inside the input.
  return (
    <>
      {control}

      {recents && hasRecents ? (
        <FilePickerRecentsMenu
          isOpen={isRecentsOpen}
          anchor={field}
          recents={recents}
          currentPath={value}
          onClose={() => setRecentsOpen(false)}
        />
      ) : null}
    </>
  );
}
