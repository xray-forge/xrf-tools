import { describe, expect, it } from "@jest/globals";

import { LevelViewportService } from "@/core/level/services/level-viewport/level-viewport.service";
import { mockInjectedService } from "@/fixtures/utils/container";

describe("LevelViewportService", () => {
  it("shuts the go-to field with the level", () => {
    const { service } = mockInjectedService(LevelViewportService);

    service.openGoTo();
    expect(service.isGoingTo).toBe(true);

    service.clear();
    expect(service.isGoingTo).toBe(false);
  });
});
