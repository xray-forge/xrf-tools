/**
 * Lighting mode that disables a slider of the console profile.
 */
export enum ELevelConsoleFieldOff {
  /** Linear lighting, whose display transform replaces the engine's tonemap. */
  PHYSICAL_LIGHT = "physicalLight",
  /** Real-world light levels of linear lighting, which replace the game's sun and flat ambient. */
  PHYSICAL_LEVELS = "physicalLevels",
}
