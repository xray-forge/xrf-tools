import { IContainerDefinition } from "@/lib/container/container-definition";
import { DialogViewService } from "@/tools/dialogs-editor/services/dialog-view";
import { DialogsService } from "@/tools/dialogs-editor/services/dialogs";

export { DialogsEditorTool as Component } from "./DialogsEditorTool";

// The first owns the open project, the second the dialog shown from it.
export const container: IContainerDefinition = { bindings: [DialogsService, DialogViewService] };
