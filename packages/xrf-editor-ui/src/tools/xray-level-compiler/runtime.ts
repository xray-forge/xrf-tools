import { IContainerDefinition } from "@/lib/container/container-definition";
import { LevelCompilerService } from "@/tools/xray-level-compiler/services/level-compiler.service";

export { XrayLevelCompilerTool as Component } from "./XrayLevelCompilerTool";

export const container: IContainerDefinition = { bindings: [LevelCompilerService] };
