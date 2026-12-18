import { describe, expect, it } from "@jest/globals";
import { render, RenderResult } from "@testing-library/react";
import { Rect } from "@xrf/ipc/types/xrf-math";

import { mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";

import { EquipmentSpriteIcon } from "./EquipmentSpriteIcon";

function mockImage(src: string): HTMLImageElement {
  return Object.assign(new Image(8, 8), { src });
}

describe("EquipmentSpriteIcon", () => {
  it("crops the sheet to the icon's own cells whatever box it is shown in", () => {
    const image: HTMLImageElement = new Image(1024, 2048);

    image.src = "blob:sheet";

    const { getByRole }: RenderResult = render(
      <EquipmentSpriteIcon
        sheet={{ cellSize: 128, holes: [], image, layers: [] }}
        cells={mockRect({ width: 2, x: 3, y: 4 })}
        label={"wpn_pm"}
      />
    );
    const icon: HTMLElement = getByRole("img", { name: "wpn_pm" });

    expect(icon).toHaveAttribute("viewBox", "0 0 2 1");
    expect(icon.querySelector("svg")).toHaveAttribute("viewBox", "3 4 2 1");
  });

  it("shows what is laid on the sheet there, and nothing that covers", () => {
    const whole: Rect<number> = mockRect({ width: 2 });
    const { getByRole }: RenderResult = render(
      <EquipmentSpriteIcon
        sheet={{
          cellSize: 8,
          holes: [],
          image: mockImage("blob:ground"),
          layers: [
            { cells: whole, crop: null, image: mockImage("blob:covered") },
            { cells: whole, crop: null, image: mockImage("blob:shown") },
            { cells: mockRect({ x: 1 }), crop: null, image: mockImage("blob:over") },
            { cells: mockRect({ x: 2 }), crop: null, image: mockImage("blob:beside") },
          ],
        }}
        cells={whole}
        label={"wpn_pm"}
      />
    );

    expect([...getByRole("img").querySelectorAll("image")].map((image) => image.getAttribute("href"))).toEqual([
      "blob:shown",
      "blob:over",
    ]);
  });

  it("keeps the icon's place empty while the sheet is read", () => {
    const { getByRole }: RenderResult = render(<EquipmentSpriteIcon sheet={null} cells={mockRect()} label={"bread"} />);

    expect(getByRole("img").querySelector("image")).toBeNull();
  });
});
