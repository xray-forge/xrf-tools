import { Nullable } from "@xrf/types";
import { FocusEvent, ReactElement, ReactNode, useCallback, useEffect, useState } from "react";

import { ButtonBase } from "#/button";
import { EditorIconAction } from "#/editor/icon-action";
import { BaseComponentProps } from "#/element-types";
import { DeleteOutlinedIcon } from "#/icons/delete-outlined";
import { FolderOpenOutlinedIcon } from "#/icons/folder-open-outlined";
import { LinkIcon } from "#/icons/link";
import { Paper } from "#/layout/card";
import { Tooltip } from "#/overlay";
import { cn } from "#/theme";
import { Typography } from "#/typography";

/**
 * Action of a click on the preview, which also hides the toast.
 */
export interface IFileToastOpening {
  label: string;
  onOpen: () => void;
}

/**
 * Time a toast stays once neither the pointer nor the focus is on it, in milliseconds.
 */
const TOAST_LIFETIME: number = 6000;

/**
 * Style of an armed delete button, so the confirming click is not mistaken for the first.
 */
const ARMED_DELETE_SX = { color: "error.main" } as const;

export interface IFileToastProps extends BaseComponentProps {
  /** Path of the file just written, or null for none; a new path shows the toast again. */
  file: Nullable<string>;
  /** Title of the toast, naming what was written. */
  title: string;
  /** File name; its tooltip shows the path. */
  name: string;
  /** Description of the file's content. */
  details: string;
  /** Whether the details are a warning, as for a recording that dropped frames. */
  isWarned?: boolean;
  /** Preview at the toast's start, in a well of 96 by 56 pixels. */
  preview: ReactNode;
  /** Action of a click on the preview, for a file the application can show. */
  opening?: IFileToastOpening;
  onReveal: () => void;
  onCopyPath: () => void;
  onDelete: () => void;
}

/**
 * Toast for a file just written, in the viewport's corner.
 *
 * It hides after a few seconds unless the pointer or focus is on it, and its delete needs a second click.
 */
export function FileToast({
  "data-testid": dataTestId = "file-toast",
  id,
  className,
  file,
  title,
  name,
  details,
  isWarned = false,
  preview,
  opening,
  onReveal,
  onCopyPath,
  onDelete,
}: IFileToastProps): ReactElement {
  const [shownFile, setShownFile] = useState<Nullable<string>>(null);
  const [isHovered, setHovered] = useState<boolean>(false);
  const [isFocused, setFocused] = useState<boolean>(false);
  const [isDeleteArmed, setDeleteArmed] = useState<boolean>(false);

  const onOpen = useCallback(() => {
    setShownFile(null);
    opening?.onOpen();
  }, [opening]);

  const onDeleteClick = useCallback(() => {
    if (!isDeleteArmed) {
      setDeleteArmed(true);

      return;
    }

    onDelete();
  }, [isDeleteArmed, onDelete]);

  const onEnter = useCallback(() => setHovered(true), []);

  const onLeave = useCallback(() => {
    setHovered(false);
    setDeleteArmed(false);
  }, []);

  // Focus counts as hover: the toast stays while an action has the focus, and losing it disarms the delete.
  const onFocus = useCallback(() => setFocused(true), []);

  const onBlur = useCallback((event: FocusEvent<HTMLElement>) => {
    if (event.currentTarget.contains(event.relatedTarget as Nullable<Node>)) {
      return;
    }

    setFocused(false);
    setDeleteArmed(false);
  }, []);

  useEffect(() => {
    setShownFile(file);
    setDeleteArmed(false);
  }, [file]);

  const isShown: boolean = file !== null && shownFile === file;

  // A toast hidden by its own action gets no leave or blur event, so these states are reset for the next one, which
  // would otherwise never time out.
  useEffect(() => {
    if (!isShown) {
      setHovered(false);
      setFocused(false);
      setDeleteArmed(false);
    }
  }, [isShown]);

  useEffect(() => {
    if (shownFile === null || isHovered || isFocused) {
      return;
    }

    const timeout: ReturnType<typeof setTimeout> = setTimeout(() => setShownFile(null), TOAST_LIFETIME);

    return () => clearTimeout(timeout);
  }, [isFocused, isHovered, shownFile]);

  if (file === null || !isShown) {
    return <></>;
  }

  return (
    <Paper
      data-testid={dataTestId}
      id={id}
      className={cn("absolute bottom-2 left-2 z-20 flex w-96 items-center gap-2 p-1.5", className)}
      elevation={8}
      role={"status"}
      aria-label={title}
      onMouseEnter={onEnter}
      onMouseLeave={onLeave}
      onFocus={onFocus}
      onBlur={onBlur}
    >
      {opening ? (
        <Tooltip title={opening.label}>
          <ButtonBase
            className={"h-14 w-24 shrink-0 overflow-hidden rounded-surface"}
            aria-label={opening.label}
            onClick={onOpen}
          >
            {preview}
          </ButtonBase>
        </Tooltip>
      ) : (
        <div className={"flex h-14 w-24 shrink-0 items-center justify-center rounded-surface bg-inset"}>{preview}</div>
      )}

      <div className={"flex min-w-0 grow flex-col"}>
        <Typography variant={"body2"}>{title}</Typography>
        <Typography className={"monospace truncate text-text-secondary"} variant={"caption"} title={file}>
          {name}
        </Typography>
        <Typography className={isWarned ? "text-warning" : "text-text-secondary"} variant={"caption"}>
          {details}
        </Typography>
      </div>

      <div className={"flex shrink-0"}>
        <EditorIconAction
          label={"Show in folder"}
          description={"Show the file in its folder"}
          icon={<FolderOpenOutlinedIcon />}
          onClick={onReveal}
        />
        <EditorIconAction
          label={"Copy path"}
          description={"Copy the file's path"}
          icon={<LinkIcon />}
          onClick={onCopyPath}
        />
        <EditorIconAction
          label={isDeleteArmed ? "Delete for good" : "Delete"}
          description={isDeleteArmed ? "Click again to delete it for good" : "Delete the file"}
          icon={<DeleteOutlinedIcon />}
          sx={isDeleteArmed ? ARMED_DELETE_SX : undefined}
          onClick={onDeleteClick}
        />
      </div>
    </Paper>
  );
}
