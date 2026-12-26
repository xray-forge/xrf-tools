import { beforeEach, describe, expect, it } from "@jest/globals";

import { SettingsService } from "@/core/settings/services/settings.service";
import { clearLocalStorage, getLocalStorageValue, setLocalStorageValue } from "@/core/storage";
import { mockInjectedService } from "@/fixtures/utils/container";

describe("SettingsService", () => {
  beforeEach(() => {
    clearLocalStorage();
  });

  it("takes its first value from the build, which is on under test", () => {
    const { service } = mockInjectedService(SettingsService);

    // Jest runs with `NODE_ENV=test`, so this counts as a development build.
    expect(service.isDevModeEnabled).toBe(true);
  });

  it("lets a stored choice override the build default", () => {
    setLocalStorageValue("xrf.preference.dev-mode", "false");

    const { service } = mockInjectedService(SettingsService);

    expect(service.isDevModeEnabled).toBe(false);
  });

  it("persists what was chosen, which is what makes tracing a release build possible", () => {
    const { service } = mockInjectedService(SettingsService);

    service.setDevModeEnabled(false);

    expect(service.isDevModeEnabled).toBe(false);
    expect(getLocalStorageValue("xrf.preference.dev-mode")).toBe("false");
    expect(service.isDevModeEnabled).toBe(false);
  });

  it("falls back to the dense rows when nothing has chosen a catalog view", () => {
    const { service } = mockInjectedService(SettingsService);

    expect(service.catalogView).toBe("rows");
  });

  it("refuses a catalog view this build does not know, rather than handing it to the home screen", () => {
    // An older build or a hand edit can store an unknown value, which must not break the service's construction.
    setLocalStorageValue("xrf.preference.catalog-view", "spreadsheet");

    const { service } = mockInjectedService(SettingsService);

    expect(service.catalogView).toBe("rows");
  });

  it("gives back the catalog view it was told to keep", () => {
    const { service } = mockInjectedService(SettingsService);

    service.setCatalogView("grid");

    expect(service.catalogView).toBe("grid");
    expect(getLocalStorageValue("xrf.preference.catalog-view")).toBe("grid");
    expect(mockInjectedService(SettingsService).service.catalogView).toBe("grid");
  });
});
