import { ReactElement, ReactNode } from "react";

import { SessionRootResource } from "@/core/session/lib/session-root-resource";
import { ToolLoader } from "@/core/shell/chrome/ToolLoader";

interface ISessionToolProps<T> {
  /** Root the tool holds open. */
  root: SessionRootResource<T>;
  /** Whether the tool has something open; by default whether the root holds a value. */
  isOpen?: boolean;
  /** Form that opens something, shown while nothing is open. */
  openForm: ReactNode;
  /** Content shown while something is open. */
  workspace: ReactNode;
}

/**
 * Entry of a tool with a session root: a loader until the root is restored, then the open form or the workspace.
 *
 * The loader keeps a reloaded page from showing the open form before the restore finishes.
 */
export function SessionTool<T>({
  root,
  isOpen = root.value !== null,
  openForm,
  workspace,
}: ISessionToolProps<T>): ReactElement {
  if (!root.isRestored) {
    return <ToolLoader />;
  }

  return <>{isOpen ? workspace : openForm}</>;
}
