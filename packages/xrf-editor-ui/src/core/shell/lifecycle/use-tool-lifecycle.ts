import { useInjection } from "@wirestate/react";
import { useEffect, useId } from "react";

import { ActiveDocumentService, IToolDocument } from "@/core/editing";
import { ToolLifecycleService } from "@/core/shell/services/tool-lifecycle";

/** Registers one navigation-blocking operation until its owner unmounts. */
export function useToolBusy(isBusy: boolean): void {
  const lifecycle: ToolLifecycleService = useInjection(ToolLifecycleService);
  const owner: string = useId();

  useEffect(() => {
    lifecycle.setBusy(owner, isBusy);

    return () => lifecycle.setBusy(owner, false);
  }, [isBusy, lifecycle, owner]);
}

/**
 * Publishes the document the tool edits for as long as its owner is mounted; panels must not own this registration.
 *
 * @param document - The document the shell undoes, saves and asks about.
 */
export function useToolDocument(document: IToolDocument): void {
  const activeDocumentService: ActiveDocumentService = useInjection(ActiveDocumentService);

  useEffect(() => {
    activeDocumentService.publish(document);

    return () => activeDocumentService.release(document);
  }, [activeDocumentService, document]);
}

/** Returns whether any tool operation or save-and-leave operation blocks navigation. */
export function useIsToolBusy(): boolean {
  return useInjection(ToolLifecycleService).isBusy;
}

/** Returns the shared leave policy for an action that abandons the active document. */
export function useRequestLeave(): (leave: () => void) => void {
  return useInjection(ToolLifecycleService).requestLeave;
}
