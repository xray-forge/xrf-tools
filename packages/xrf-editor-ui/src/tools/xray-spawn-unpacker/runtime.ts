import { SpawnConversionService } from "@/core/spawn/services/spawn-conversion.service";
import { IContainerDefinition } from "@/lib/container/container-definition";

export { XraySpawnUnpackerTool as Component } from "./XraySpawnUnpackerTool";

export const container: IContainerDefinition = { bindings: [SpawnConversionService] };
