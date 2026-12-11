import { IContainerDefinition } from "@/lib/container/container-definition";
import { GamedataCompilerService } from "@/tools/gamedata-compiler/services/gamedata-compiler.service";

export { GamedataCompilerTool as Component } from "./GamedataCompilerTool";

export const container: IContainerDefinition = { bindings: [GamedataCompilerService] };
