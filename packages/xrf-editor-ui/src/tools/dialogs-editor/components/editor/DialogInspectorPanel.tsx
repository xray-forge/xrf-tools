import { useInjection } from "@wirestate/react";
import { DialogDescriptor, DialogElementDescriptor, DialogPhraseDescriptor } from "@xrf/ipc/types/xrf-dialog";
import { Nullable } from "@xrf/types";
import { Chip } from "@xrf/ui/badge";
import { EditorPanelEmpty, EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Stack } from "@xrf/ui/layout/stack";
import { ReactElement, useMemo } from "react";

import { EditorPanel } from "@/core/shell/chrome/EditorPanel";
import { DIALOG_NODE_ID } from "@/tools/dialogs-editor/lib";
import { groupDialogElements, IDialogElementGroup } from "@/tools/dialogs-editor/lib/dialog-elements";
import { DialogViewService } from "@/tools/dialogs-editor/services/dialog-view";

import { DialogInspectorSection } from "./DialogInspectorSection";

/**
 * Panel that shows the text, properties and elements of the inspected node.
 */
export function DialogInspectorPanel({
  "data-testid": dataTestId = "dialog-inspector-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const viewService: DialogViewService = useInjection(DialogViewService);

  const dialog: Nullable<DialogDescriptor> = viewService.dialog.value;
  const nodeId: Nullable<string> = viewService.inspectedNodeId;
  const isDialogRoot: boolean = nodeId === DIALOG_NODE_ID;

  const phrase: Nullable<DialogPhraseDescriptor> = useMemo(
    () => dialog?.phrases.find((it: DialogPhraseDescriptor) => it.id === nodeId) ?? null,
    [dialog, nodeId]
  );

  // Chosen inside the memo, because `?? []` makes a new array on every render.
  const groups: Array<IDialogElementGroup> = useMemo(() => {
    const elements: ReadonlyArray<DialogElementDescriptor> = isDialogRoot
      ? (dialog?.elements ?? [])
      : (phrase?.elements ?? []);

    return groupDialogElements(elements);
  }, [dialog, isDialogRoot, phrase]);

  if (!dialog || !nodeId) {
    return (
      <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Nothing selected"}>
        <EditorPanelEmpty label={"Pick a node on the canvas to see the text and conditions it carries."} />
      </EditorPanel>
    );
  }

  // The canvas keeps its selection when the dialog is read again, and the new answer may lack the node.
  if (!isDialogRoot && !phrase) {
    return (
      <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Phrase is gone"}>
        <EditorPanelEmpty label={`This dialog no longer declares '${nodeId}'.`} />
      </EditorPanel>
    );
  }

  const badges: Array<ReactElement> = [
    ...(isDialogRoot && dialog.priority !== null
      ? [<Chip key={"priority"} size={"small"} variant={"outlined"} label={`priority ${dialog.priority}`} />]
      : []),
    // The engine closes the dialog at a phrase marked `is_final` and at one that leads nowhere, so both get a badge.
    ...(phrase && (phrase.isFinal || !phrase.next.length)
      ? [<Chip key={"terminal"} size={"small"} variant={"outlined"} label={phrase.isFinal ? "final" : "ends here"} />]
      : []),
    ...(phrase?.textKey && !phrase.text
      ? [<Chip key={"untranslated"} size={"small"} color={"warning"} variant={"outlined"} label={"untranslated"} />]
      : []),
  ];

  return (
    <EditorPanel data-testid={dataTestId} id={id} className={className} title={isDialogRoot ? "Dialog" : "Phrase"}>
      <EditorPanelSection title={"Details"}>
        <EditorPanelProperty label={"ID"} value={isDialogRoot ? dialog.id : phrase?.id} isMonospace />

        {isDialogRoot ? (
          <>
            <EditorPanelProperty label={"Phrases"} value={dialog.phrases.length} />
            {dialog.language ? <EditorPanelProperty label={"Language"} value={dialog.language} /> : null}
          </>
        ) : (
          <>
            <EditorPanelProperty label={"Text"} value={phrase?.text ?? "No text for this language."} />

            {phrase?.textKey ? <EditorPanelProperty label={"Text key"} value={phrase.textKey} isMonospace /> : null}
          </>
        )}

        {badges.length ? (
          <Stack className={"mt-2.5 flex-wrap gap-y-1.5"} direction={"row"} spacing={0.75}>
            {badges}
          </Stack>
        ) : null}
      </EditorPanelSection>

      {groups.length ? (
        groups.map((group: IDialogElementGroup) => (
          <DialogInspectorSection
            key={group.id}
            title={group.title}
            caption={group.caption}
            elements={group.elements}
          />
        ))
      ) : (
        <EditorPanelEmpty
          label={isDialogRoot ? "This dialog gates nothing." : "This phrase carries no conditions or effects."}
        />
      )}
    </EditorPanel>
  );
}
