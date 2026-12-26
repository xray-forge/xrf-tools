import { useInjection } from "@wirestate/react";
import { useEffect, useId } from "react";

import { ActiveDocumentService, IToolDocument } from "@/core/editing";
import { ToolLifecycleService } from "@/core/shell/services/tool-lifecycle";

/**
 * Blocks navigation while an operation runs, until the caller unmounts.
 */
export function useToolBusy(isBusy: boolean): void {
  const lifecycle: ToolLifecycleService = useInjection(ToolLifecycleService);
  const owner: string = useId();

  useEffect(() => {
    lifecycle.setBusy(owner, isBusy);

    return () => lifecycle.setBusy(owner, false);
  }, [isBusy, lifecycle, owner]);
}

/**
 * Publishes the document a tool edits while the caller is mounted. A panel must not call it.
 *
 * @param document - Document the shell undoes, saves and asks about.
 */
export function useToolDocument(document: IToolDocument): void {
  const activeDocumentService: ActiveDocumentService = useInjection(ActiveDocumentService);

  useEffect(() => {
    activeDocumentService.publish(document);

    return () => activeDocumentService.release(document);
  }, [activeDocumentService, document]);
}

/**
 * Returns whether a running operation or a save blocks navigation.
 */
export function useIsToolBusy(): boolean {
  return useInjection(ToolLifecycleService).isBusy;
}

/**
 * Returns the guard to run an action through when it abandons the active document.
 */
export function useRequestLeave(): (leave: () => void) => void {
  return useInjection(ToolLifecycleService).requestLeave;
}
