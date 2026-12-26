import { describe, expect, it } from "@jest/globals";

import { HOME_HELP } from "@/core/home/help";
import { ShellToolService } from "@/core/routing/services/shell-tool.service";
import { mockInjectedService } from "@/fixtures/utils/container";
import { ARCHIVES_EXPLORER_TOOL } from "@/tools/archives-explorer";
import { LEVEL_VIEWER_TOOL } from "@/tools/level-viewer";

import { HelpService } from "./help.service";

function leave(): void {}

describe("HelpService", () => {
  it("describes the open tool, the home screen, or nothing on a route nothing answers", () => {
    const { container, service } = mockInjectedService(HelpService);
    const shellToolService: ShellToolService = container.get(ShellToolService);

    shellToolService.follow(ARCHIVES_EXPLORER_TOOL, false, leave);

    expect(service.help).toBe(ARCHIVES_EXPLORER_TOOL.help);

    shellToolService.follow(null, true, leave);

    expect(service.help).toBe(HOME_HELP);

    shellToolService.follow(null, false, leave);

    expect(service.hasHelp).toBe(false);
  });

  it("closes as the screen it was opened on goes, and stays closed on coming back", () => {
    const { container, service } = mockInjectedService(HelpService);
    const shellToolService: ShellToolService = container.get(ShellToolService);

    // The service follows the screen once provisioned, as in the root container.
    container.provision();
    shellToolService.follow(ARCHIVES_EXPLORER_TOOL, false, leave);
    service.open();

    expect(service.isOpen).toBe(true);

    shellToolService.follow(LEVEL_VIEWER_TOOL, false, leave);

    expect(service.isOpen).toBe(false);

    shellToolService.follow(ARCHIVES_EXPLORER_TOOL, false, leave);

    expect(service.isOpen).toBe(false);

    container.deprovision();
  });
});
