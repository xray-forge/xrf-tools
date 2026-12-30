import { IContainerDefinition } from "@/lib/container/container-definition";
import { LevelDecompilerService } from "@/tools/xray-level-decompiler/services/level-decompiler.service";

export { XrayLevelDecompilerTool as Component } from "./XrayLevelDecompilerTool";

export const container: IContainerDefinition = { bindings: [LevelDecompilerService] };
