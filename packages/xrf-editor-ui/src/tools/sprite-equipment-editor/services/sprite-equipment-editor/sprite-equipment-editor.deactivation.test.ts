import { beforeEach, describe, expect, it } from "@jest/globals";
import { ESessionsCommand } from "@xrf/ipc/commands/sessions";
import { ESpriteEquipmentCommand } from "@xrf/ipc/commands/sprite-equipment";
import { mockInvoke, mockIpcCommands } from "@xrf/ipc/testing";

import { SpriteEquipmentPackerService } from "@/core/sprite-equipment/services/sprite-equipment-packer.service";
import { mockInjectedService } from "@/fixtures/utils/container";
import { mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";

import { SpriteEquipmentEditorService } from "./sprite-equipment-editor.service";

function closeCalls(): number {
  return mockInvoke.mock.calls.filter(([command]) => command === ESessionsCommand.RELEASE_SCOPE).length;
}

function hasClosedItself(): boolean {
  return mockInvoke.mock.calls.some(([command]) => command === ESpriteEquipmentCommand.CLOSE_SPRITE);
}

function showSprite(service: SpriteEquipmentEditorService): void {
  mockShownEquipmentSprite(service);
}

describe("SpriteEquipmentEditorService deactivation", () => {
  beforeEach(() => {
    mockIpcCommands({});
  });

  it("does not release on deprovision alone, which strict mode reaches on every mount", async () => {
    const { container } = mockInjectedService(SpriteEquipmentEditorService, [SpriteEquipmentPackerService]);

    await container.provision();

    showSprite(container.get(SpriteEquipmentEditorService));

    container.deprovision();

    // A strict mode remount cancels the pending `unbindAll`, so releasing here would close a sheet that is still shown.
    expect(closeCalls()).toBe(0);
  });

  it("releases once the container is actually unbound", async () => {
    const { container } = mockInjectedService(SpriteEquipmentEditorService, [SpriteEquipmentPackerService]);

    await container.provision();

    showSprite(container.get(SpriteEquipmentEditorService));

    container.deprovision();
    container.unbindAll();

    expect(closeCalls()).toBe(1);
    expect(hasClosedItself()).toBe(false);
  });

  it("survives a strict mode style remount without releasing", async () => {
    const { container } = mockInjectedService(SpriteEquipmentEditorService, [SpriteEquipmentPackerService]);

    await container.provision();

    showSprite(container.get(SpriteEquipmentEditorService));

    // Strict mode's mount, unmount and remount, where the provider cancels `unbindAll`.
    container.deprovision();

    await container.provision();

    showSprite(container.get(SpriteEquipmentEditorService));

    expect(closeCalls()).toBe(0);

    // The real unmount.
    container.deprovision();
    container.unbindAll();

    expect(closeCalls()).toBe(1);
  });
});
