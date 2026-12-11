import { IContainerDefinition } from "@/lib/container/container-definition";
import { GamedataDecompilerService } from "@/tools/gamedata-decompiler/services/gamedata-decompiler.service";

export { GamedataDecompilerTool as Component } from "./GamedataDecompilerTool";

export const container: IContainerDefinition = { bindings: [GamedataDecompilerService] };
