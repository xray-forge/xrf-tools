// Auto-generated rust bindings. Do not edit it manually.

import { DialogProjectMode } from "#/types/xrf-dialog";
import { SessionId } from "#/types/xrf-session";
import { XrayRoots } from "#/types/xrf-vfs";

/** Request to open a dialogs project. */
export type DialogsOpenRequest = {
  sessionId: SessionId;
  /** Trees to search, with the way each is read. */
  roots: XrayRoots;
  /** Dialogs layout to read the project with. */
  mode: DialogProjectMode;
  /** Path prefix of the dialog files, or `None` for all of them. */
  dialogsPrefix: string | null;
  /** Path prefix of the string tables, or `None` for all of them. */
  translationsPrefix: string | null;
};

/** Request to read one dialog of an open project. */
export type DialogsReadRequest = {
  sessionId: SessionId;
  logicalPath: string;
  id: string;
  language: string | null;
};
