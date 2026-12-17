import { describe, expect, it } from "@jest/globals";
import { render, RenderResult } from "@testing-library/react";

import { mockEquipmentSprite } from "@/core/sprite-equipment/fixtures/sprite.mocks";

import { EquipmentSpriteIcon } from "./EquipmentSpriteIcon";

describe("EquipmentSpriteIcon", () => {
  it("crops the sheet to the icon's own cells whatever box it is shown in", () => {
    const sheet: HTMLImageElement = new Image(1024, 2048);

    sheet.src = "blob:sheet";

    const { getByRole }: RenderResult = render(
      <EquipmentSpriteIcon sheet={sheet} sprite={mockEquipmentSprite("wpn_pm", { w: 2, x: 3, y: 4 })} />
    );
    const icon: HTMLElement = getByRole("img", { name: "wpn_pm" });

    expect(icon).toHaveAttribute("viewBox", "0 0 100 50");
    expect(icon.querySelector("svg")).toHaveAttribute("viewBox", "150 200 100 50");
  });

  it("keeps the icon's place empty while the sheet is read", () => {
    const { getByRole }: RenderResult = render(
      <EquipmentSpriteIcon sheet={null} sprite={mockEquipmentSprite("bread")} />
    );

    expect(getByRole("img").querySelector("image")).toBeNull();
  });
});
