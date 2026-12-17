import { describe, expect, it } from "@jest/globals";
import { render, RenderResult } from "@testing-library/react";

import { mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";

import { EquipmentSpriteIcon } from "./EquipmentSpriteIcon";

describe("EquipmentSpriteIcon", () => {
  it("crops the sheet to the icon's own cells whatever box it is shown in", () => {
    const sheet: HTMLImageElement = new Image(1024, 2048);

    sheet.src = "blob:sheet";

    const { getByRole }: RenderResult = render(
      <EquipmentSpriteIcon sheet={sheet} cellSize={128} cells={mockRect({ width: 2, x: 3, y: 4 })} label={"wpn_pm"} />
    );
    const icon: HTMLElement = getByRole("img", { name: "wpn_pm" });

    expect(icon).toHaveAttribute("viewBox", "0 0 256 128");
    expect(icon.querySelector("svg")).toHaveAttribute("viewBox", "384 512 256 128");
  });

  it("keeps the icon's place empty while the sheet is read", () => {
    const { getByRole }: RenderResult = render(
      <EquipmentSpriteIcon sheet={null} cellSize={50} cells={mockRect()} label={"bread"} />
    );

    expect(getByRole("img").querySelector("image")).toBeNull();
  });
});
