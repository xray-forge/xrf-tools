import { SpawnConversionService } from "@/core/spawn/services/spawn-conversion.service";
import { IContainerDefinition } from "@/lib/container/container-definition";

export { XraySpawnPackerTool as Component } from "./XraySpawnPackerTool";

export const container: IContainerDefinition = { bindings: [SpawnConversionService] };
