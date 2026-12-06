/** What leaves one of the console profile's sliders off: linear lighting, or only its real-world light levels. */
export enum ELevelConsoleFieldOff {
  /** The engine's own tonemap, which linear lighting's display transform replaces. */
  PHYSICAL_LIGHT = "physicalLight",
  /** The game's sun and flat ambient, which linear lighting keeps at its authored levels only. */
  PHYSICAL_LEVELS = "physicalLevels",
}
