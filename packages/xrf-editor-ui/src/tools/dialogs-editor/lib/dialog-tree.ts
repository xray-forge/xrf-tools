import { DialogFileDescriptor, DialogProjectDescriptor, DialogSummaryDescriptor } from "@xrf/ipc/types/xrf-dialog";
import { LOGICAL_PATH_SEPARATOR } from "@xrf/path";
import { Nullable } from "@xrf/types";

/**
 * File and id that address the dialog of a tree leaf.
 */
export interface IDialogTreeLeaf {
  logicalPath: string;
  id: string;
}

/**
 * Dialog with its path in the tree.
 */
export interface IDialogTreeEntry {
  path: string;
  payload: IDialogTreeLeaf;
}

/**
 * Lists every dialog of a project with a `<file>\<dialog id>` path.
 *
 * @param project - Open project, or null for none.
 * @returns One entry per dialog, in the project's file order.
 */
export function toDialogTreeEntries(project: Nullable<DialogProjectDescriptor>): Array<IDialogTreeEntry> {
  if (!project) {
    return [];
  }

  const prefix: string = project.dialogsPrefix ? `${project.dialogsPrefix}${LOGICAL_PATH_SEPARATOR}` : "";

  return Object.entries(project.files).flatMap(([logicalPath, file]: [string, DialogFileDescriptor]) =>
    file.dialogs.map((dialog: DialogSummaryDescriptor) => ({
      path: `${toRelativePath(logicalPath, prefix)}${LOGICAL_PATH_SEPARATOR}${dialog.id}`,
      payload: { id: dialog.id, logicalPath },
    }))
  );
}

/**
 * Removes the project's dialogs prefix from a file path, ignoring case as the VFS does.
 */
function toRelativePath(logicalPath: string, prefix: string): string {
  return prefix && logicalPath.toLowerCase().startsWith(prefix.toLowerCase())
    ? logicalPath.slice(prefix.length)
    : logicalPath;
}
