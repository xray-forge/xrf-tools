import { useInjection } from "@wirestate/react";
import { formatCount } from "@xrf/format";
import { assertExhaustive, Nullable } from "@xrf/types";
import { ConfirmDialog } from "@xrf/ui/dialog/confirm";
import { UnsavedChangesDialog } from "@xrf/ui/dialog/unsaved-changes";
import { ReactElement } from "react";

import { ActiveDocumentService, IToolDocument } from "@/core/editing";
import { ToolLifecycleService } from "@/core/shell/services/tool-lifecycle";

/** Renders the root lifecycle service's pending leave decision, and an exit asked while work still runs. */
export function ToolLeaveDialog(): ReactElement {
  const lifecycle: ToolLifecycleService = useInjection(ToolLifecycleService);
  const document: Nullable<IToolDocument> = useInjection(ActiveDocumentService).document;
  const unsaved: string = document ? describeUnsaved(document) : "";

  return (
    <>
      <UnsavedChangesDialog
        isOpen={lifecycle.isLeavePending}
        isSaving={lifecycle.isSaving}
        description={`${unsaved} Leaving discards them.`}
        onSave={lifecycle.canSave ? lifecycle.saveAndLeave : null}
        onDiscard={lifecycle.discardAndLeave}
        onClose={lifecycle.stay}
      />

      <ConfirmDialog
        isOpen={lifecycle.isExitPending}
        isDestructive={true}
        title={"Exit while working?"}
        description={
          "An operation is still running, and exiting stops it before it finishes." +
          (lifecycle.dirtyCount > 0 ? ` ${unsaved} Exiting discards them.` : "")
        }
        confirmLabel={"Exit anyway"}
        cancelLabel={"Stay"}
        onConfirm={lifecycle.exitAnyway}
        onClose={lifecycle.stay}
      />
    </>
  );
}

function describeUnsaved({ unsavedCount, unsavedUnit }: IToolDocument): string {
  const count: string = formatCount(unsavedCount);

  switch (unsavedUnit) {
    case "change":
      return `${count} ${unsavedCount === 1 ? "change is" : "changes are"} not written to disk.`;
    case "file":
      return `${count} ${unsavedCount === 1 ? "file has" : "files have"} edits that are not written to disk.`;
    default:
      return assertExhaustive(unsavedUnit);
  }
}
