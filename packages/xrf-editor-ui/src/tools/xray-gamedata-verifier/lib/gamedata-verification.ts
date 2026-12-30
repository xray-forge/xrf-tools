import { GamedataVerifyRequest } from "@xrf/ipc/types/xrf-editor-xray-gamedata";

/**
 * Request to verify a whole gamedata root with every check, so without a selection of checks.
 */
export interface IGamedataVerification extends Omit<GamedataVerifyRequest, "checks"> {}
