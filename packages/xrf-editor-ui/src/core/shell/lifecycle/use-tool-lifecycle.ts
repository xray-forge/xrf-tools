import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { useEffect, useId, useState } from "react";

import { ActiveDocumentService, IToolDocument } from "@/core/editing";
import { ToolLifecycleService } from "@/core/shell/services/tool-lifecycle";

import { CountedDocument, TToolSaver } from "./counted-document";

export interface IToolLifecycle {
  isBusy: boolean;
  dirtyCount: number;
  /** Saves all pending edits; false keeps the tool open. Null offers discard and stay only. */
  save: Nullable<TToolSaver>;
}

/** Publishes the active document's lifecycle from its owner, independently of visible panels. */
export function useToolLifecycle({ isBusy, dirtyCount, save }: IToolLifecycle): void {
  useToolBusy(isBusy);
  useToolDirty(dirtyCount, save);
}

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

/** Publishes the edits of a tool that keeps them itself, and their saver; panels must not own this registration. */
export function useToolDirty(dirtyCount: number, save: Nullable<TToolSaver> = null): void {
  const [document] = useState<CountedDocument>(() => new CountedDocument());

  useEffect(() => document.update(dirtyCount, save), [dirtyCount, document, save]);

  useToolDocument(document);
}

/** Returns whether any tool operation or save-and-leave operation blocks navigation. */
export function useIsToolBusy(): boolean {
  return useInjection(ToolLifecycleService).isBusy;
}

/** Returns the shared leave policy for an action that abandons the active document. */
export function useRequestLeave(): (leave: () => void) => void {
  return useInjection(ToolLifecycleService).requestLeave;
}
