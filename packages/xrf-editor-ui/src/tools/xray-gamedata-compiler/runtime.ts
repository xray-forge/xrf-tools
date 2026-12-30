import { IContainerDefinition } from "@/lib/container/container-definition";
import { GamedataCompilerService } from "@/tools/xray-gamedata-compiler/services/gamedata-compiler.service";

export { XrayGamedataCompilerTool as Component } from "./XrayGamedataCompilerTool";

export const container: IContainerDefinition = { bindings: [GamedataCompilerService] };
