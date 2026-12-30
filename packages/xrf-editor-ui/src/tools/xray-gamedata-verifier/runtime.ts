import { IContainerDefinition } from "@/lib/container/container-definition";
import { GamedataVerifierService } from "@/tools/xray-gamedata-verifier/services/gamedata-verifier.service";

export { XrayGamedataVerifierTool as Component } from "./XrayGamedataVerifierTool";

export const container: IContainerDefinition = { bindings: [GamedataVerifierService] };
