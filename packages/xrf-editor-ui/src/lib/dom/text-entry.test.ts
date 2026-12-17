import { describe, expect, it } from "@jest/globals";

import { isTextEntryTarget } from "./text-entry";

function create(markup: string): HTMLElement {
  const host: HTMLElement = document.createElement("div");

  host.innerHTML = markup;

  return host.firstElementChild as HTMLElement;
}

describe("isTextEntryTarget", () => {
  it.each([["<input>"], ['<input type="text">'], ['<input type="search">'], ['<input type="number">'], ["<textarea>"]])(
    "takes %s for text",
    (markup) => {
      expect(isTextEntryTarget(create(markup))).toBe(true);
    }
  );

  it.each([
    ['<input type="range">'],
    ['<input type="checkbox">'],
    ['<input type="radio">'],
    ["<button></button>"],
    ["<select></select>"],
    ['<div role="combobox" tabindex="0"></div>'],
  ])("takes %s for a control, where a chord is a shortcut", (markup) => {
    expect(isTextEntryTarget(create(markup))).toBe(false);
  });

  it("takes what is no element for no text", () => {
    expect(isTextEntryTarget(window)).toBe(false);
    expect(isTextEntryTarget(null)).toBe(false);
  });
});
