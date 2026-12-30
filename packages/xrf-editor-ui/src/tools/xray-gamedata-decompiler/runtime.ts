import { IContainerDefinition } from "@/lib/container/container-definition";
import { GamedataDecompilerService } from "@/tools/xray-gamedata-decompiler/services/gamedata-decompiler.service";

export { XrayGamedataDecompilerTool as Component } from "./XrayGamedataDecompilerTool";

export const container: IContainerDefinition = { bindings: [GamedataDecompilerService] };
