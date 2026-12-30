import { IContainerDefinition } from "@/lib/container/container-definition";
import { SpawnCompilerService } from "@/tools/xray-spawn-compiler/services/spawn-compiler.service";

export { XraySpawnCompilerTool as Component } from "./XraySpawnCompilerTool";

export const container: IContainerDefinition = { bindings: [SpawnCompilerService] };
