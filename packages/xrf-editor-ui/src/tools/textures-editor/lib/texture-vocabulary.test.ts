import { describe, expect, it } from "@jest/globals";

import { toVocabularyOptions } from "./texture-vocabulary";

const FORMATS = [
  { label: "tfDXT1", value: 0 },
  { label: "tfDXT5", value: 4 },
];

describe("toVocabularyOptions", () => {
  it("should offer only the named values when the stored one is among them", () => {
    expect(toVocabularyOptions(FORMATS, 4)).toEqual(FORMATS);
  });

  it("should keep a value the sdk never named visible rather than dropping to the first entry", () => {
    // A newer converter or a hand edit can store such a value, and the label names its number.
    expect(toVocabularyOptions(FORMATS, 7)).toEqual([...FORMATS, { label: "Unknown (7)", value: 7 }]);
  });
});
