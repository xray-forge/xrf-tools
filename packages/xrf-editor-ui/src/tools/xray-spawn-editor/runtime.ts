import { IContainerDefinition } from "@/lib/container/container-definition";
import { SpawnEditorService } from "@/tools/xray-spawn-editor/services/spawn-editor.service";

export { XraySpawnEditorTool as Component } from "./XraySpawnEditorTool";

export const container: IContainerDefinition = { bindings: [SpawnEditorService] };
