import { beforeEach, describe, expect, it } from "@jest/globals";
import { EXrayEngineChoice } from "@xrf/ipc/types/xrf-engine-target";

import {
  clearLocalStorage,
  ENGINE_CHOICES_STORAGE_KEY,
  getLocalStorageValue,
  setLocalStorageValue,
} from "@/core/storage";

import { readEngineChoice, toEngineChoiceMemoryKey, writeEngineChoice } from "./engine-choice-memory";

describe("engine choice memory", () => {
  beforeEach(() => {
    clearLocalStorage();
  });

  it("leaves a root it was never told about to detection", () => {
    expect(readEngineChoice("C:\\Games\\Stalker")).toBe(EXrayEngineChoice.AUTO);
    expect(readEngineChoice(null)).toBe(EXrayEngineChoice.AUTO);
  });

  it("remembers an override per root, whatever case or trailing separator it is named with", () => {
    writeEngineChoice("C:\\Games\\Stalker\\", EXrayEngineChoice.VANILLA);

    expect(readEngineChoice("c:\\games\\stalker")).toBe(EXrayEngineChoice.VANILLA);
    expect(readEngineChoice("C:\\Games\\CoP")).toBe(EXrayEngineChoice.AUTO);
    expect(toEngineChoiceMemoryKey("C:/Games/Stalker//")).toBe("c:/games/stalker");
  });

  it("forgets the override once the root is left to detection again", () => {
    writeEngineChoice("C:\\Games\\Stalker", EXrayEngineChoice.EXTENDED);
    writeEngineChoice("C:\\Games\\Stalker", EXrayEngineChoice.AUTO);

    expect(readEngineChoice("C:\\Games\\Stalker")).toBe(EXrayEngineChoice.AUTO);
    expect(getLocalStorageValue(ENGINE_CHOICES_STORAGE_KEY)).toBe("{}");
  });

  it("lets the least recently told root go past its limit", () => {
    for (let index: number = 0; index <= 32; index += 1) {
      writeEngineChoice(`C:\\Games\\${index}`, EXrayEngineChoice.EXTENDED);
    }

    expect(readEngineChoice("C:\\Games\\0")).toBe(EXrayEngineChoice.AUTO);
    expect(readEngineChoice("C:\\Games\\32")).toBe(EXrayEngineChoice.EXTENDED);
  });

  it("reads a memory it cannot parse as none", () => {
    setLocalStorageValue(ENGINE_CHOICES_STORAGE_KEY, "not json");

    expect(readEngineChoice("C:\\Games\\Stalker")).toBe(EXrayEngineChoice.AUTO);

    setLocalStorageValue(ENGINE_CHOICES_STORAGE_KEY, JSON.stringify({ "c:\\games\\stalker": "stalker" }));

    expect(readEngineChoice("C:\\Games\\Stalker")).toBe(EXrayEngineChoice.AUTO);
  });
});
