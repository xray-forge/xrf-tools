import { describe, expect, it } from "@jest/globals";
import { EXrayEngine } from "@xrf/ipc/types/xrf-engine-target";
import { LevelConsoleDefaults } from "@xrf/ipc/types/xrf-level-source";

import {
  GAMMA_LEVEL_CONSOLE_PROFILE,
  ILevelConsoleProfile,
  MONOLITH_LEVEL_BLOOM,
  NEUTRAL_LEVEL_IMAGE_CORRECTIONS,
  NEUTRAL_LEVEL_LIGHT_SCALES,
  NO_LEVEL_BLOOM,
  OPENXRAY_LEVEL_BLOOM,
  toGameLevelConsoleProfile,
  toSettingsLevelConsoleProfile,
} from "@/core/level/lib/console-profile/level-console-profile";
import {
  DEFAULT_LEVEL_LOOK_CHOICE,
  ELevelConsoleProfileSource,
  resolveLevelConsoleProfile,
  toLevelConsoleProfileChoice,
} from "@/core/level/lib/console-profile/level-console-profile-choice";
import { DEFAULT_RENDER_EXPOSURE_SETTINGS } from "@/core/render/lib/settings/choice/render-feature-defaults";
import { TRenderExposureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/** What Anomaly's `default_controls.ltx` sets. */
const ANOMALY: LevelConsoleDefaults = {
  ambientScale: 1,
  bloomRadius: 1,
  bloomStrength: 0.05,
  bloomThreshold: 0,
  colorGrading: null,
  hemiScale: 1,
  imageExposure: null,
  imageGamma: null,
  imageSaturation: null,
  isShipped: true,
  isTonemapped: true,
  sunScale: 2,
  tonemapAdaptation: 10,
  tonemapAmount: 1,
  tonemapLowLuminance: 0.5,
  tonemapMiddleGray: 1.5,
};

describe("level console profile", () => {
  it("takes what the game ships and leaves the rest to the settings and the engine", () => {
    const consoleProfile: ILevelConsoleProfile = toGameLevelConsoleProfile(
      ANOMALY,
      DEFAULT_RENDER_EXPOSURE_SETTINGS,
      EXrayEngine.EXTENDED
    );

    expect(consoleProfile.bloom).toEqual({ isEnabled: true, radius: 1, strength: 0.05, threshold: 0 });
    expect(consoleProfile.exposure).toEqual({
      adaptation: 10,
      amount: 1,
      compensation: 0,
      isEnabled: true,
      lowLuminance: 0.5,
      middleGray: 1.5,
    });
    expect(consoleProfile.lightScales).toEqual({ ambient: 1, hemi: 1, sun: 2 });
    expect(consoleProfile.corrections).toEqual(NEUTRAL_LEVEL_IMAGE_CORRECTIONS);

    expect(
      toGameLevelConsoleProfile(
        { ...ANOMALY, tonemapMiddleGray: null },
        DEFAULT_RENDER_EXPOSURE_SETTINGS,
        EXrayEngine.EXTENDED
      ).exposure.middleGray
    ).toBe(DEFAULT_RENDER_EXPOSURE_SETTINGS.middleGray);
  });

  it("blooms as the level's engine does where the game sets no bloom, and the settings bloom nothing", () => {
    const unset: LevelConsoleDefaults = { ...ANOMALY, bloomRadius: null, bloomStrength: null, bloomThreshold: null };

    expect(toGameLevelConsoleProfile(unset, DEFAULT_RENDER_EXPOSURE_SETTINGS, EXrayEngine.VANILLA).bloom).toEqual(
      OPENXRAY_LEVEL_BLOOM
    );
    expect(toGameLevelConsoleProfile(unset, DEFAULT_RENDER_EXPOSURE_SETTINGS, EXrayEngine.EXTENDED).bloom).toEqual(
      MONOLITH_LEVEL_BLOOM
    );
    expect(toSettingsLevelConsoleProfile(DEFAULT_RENDER_EXPOSURE_SETTINGS).bloom).toEqual(NO_LEVEL_BLOOM);
  });

  it("draws with the game's console profile, the settings', or its own, falling back where one is missing", () => {
    const game: ILevelConsoleProfile = toGameLevelConsoleProfile(
      ANOMALY,
      DEFAULT_RENDER_EXPOSURE_SETTINGS,
      EXrayEngine.EXTENDED
    );
    const settings: ILevelConsoleProfile = toSettingsLevelConsoleProfile(DEFAULT_RENDER_EXPOSURE_SETTINGS);
    const custom: ILevelConsoleProfile = { ...settings, lightScales: { ...NEUTRAL_LEVEL_LIGHT_SCALES, sun: 3 } };

    expect(resolveLevelConsoleProfile(DEFAULT_LEVEL_LOOK_CHOICE, game, DEFAULT_RENDER_EXPOSURE_SETTINGS)).toBe(game);
    expect(resolveLevelConsoleProfile(DEFAULT_LEVEL_LOOK_CHOICE, null, DEFAULT_RENDER_EXPOSURE_SETTINGS)).toEqual(
      settings
    );
    expect(
      resolveLevelConsoleProfile(
        { ...DEFAULT_LEVEL_LOOK_CHOICE, source: ELevelConsoleProfileSource.SETTINGS },
        game,
        DEFAULT_RENDER_EXPOSURE_SETTINGS
      )
    ).toEqual(settings);
    expect(
      resolveLevelConsoleProfile(
        { ...DEFAULT_LEVEL_LOOK_CHOICE, custom, source: ELevelConsoleProfileSource.CUSTOM },
        game,
        DEFAULT_RENDER_EXPOSURE_SETTINGS
      )
    ).toBe(custom);
    expect(
      resolveLevelConsoleProfile({ ...DEFAULT_LEVEL_LOOK_CHOICE, source: ELevelConsoleProfileSource.GAMMA }, game, {
        ...DEFAULT_RENDER_EXPOSURE_SETTINGS,
        compensation: 1.5,
      })
    ).toEqual({
      ...GAMMA_LEVEL_CONSOLE_PROFILE,
      exposure: { ...GAMMA_LEVEL_CONSOLE_PROFILE.exposure, compensation: 1.5 },
    });
  });

  it("keeps G.A.M.M.A.'s console profile as its installer writes it", () => {
    expect(GAMMA_LEVEL_CONSOLE_PROFILE.lightScales).toEqual({ ambient: 0.25, hemi: 1, sun: 2.2 });
    expect(GAMMA_LEVEL_CONSOLE_PROFILE.exposure.middleGray).toBe(0.7);
    expect(GAMMA_LEVEL_CONSOLE_PROFILE.corrections.saturation).toBe(1.05);
    expect(
      toLevelConsoleProfileChoice({ source: ELevelConsoleProfileSource.GAMMA }, DEFAULT_RENDER_EXPOSURE_SETTINGS).source
    ).toBe(ELevelConsoleProfileSource.GAMMA);
  });

  it("keeps only what is well formed of a stored choice", () => {
    expect(toLevelConsoleProfileChoice("junk", DEFAULT_RENDER_EXPOSURE_SETTINGS)).toBe(DEFAULT_LEVEL_LOOK_CHOICE);
    // A custom console profile without its values cannot be drawn, so it is the game's.
    expect(
      toLevelConsoleProfileChoice({ source: ELevelConsoleProfileSource.CUSTOM }, DEFAULT_RENDER_EXPOSURE_SETTINGS)
        .source
    ).toBe(ELevelConsoleProfileSource.GAME);

    const choice = toLevelConsoleProfileChoice(
      {
        custom: { lightScales: { sun: "bright" } },
        source: ELevelConsoleProfileSource.CUSTOM,
      },
      DEFAULT_RENDER_EXPOSURE_SETTINGS
    );

    expect(choice.source).toBe(ELevelConsoleProfileSource.CUSTOM);
    expect(choice.custom?.lightScales.sun).toBe(1);
    expect(choice.custom?.exposure).toEqual(DEFAULT_RENDER_EXPOSURE_SETTINGS);
    // A console profile kept before the bloom blooms nothing, as it drew.
    expect(choice.custom?.bloom).toEqual(NO_LEVEL_BLOOM);
  });

  it("gives a console profile kept before its exposure compensation the settings', keeping its own exposure", () => {
    const exposure: TRenderExposureSettings = { ...DEFAULT_RENDER_EXPOSURE_SETTINGS, compensation: -0.5 };
    const choice = toLevelConsoleProfileChoice(
      {
        custom: { exposure: { adaptation: 3, isEnabled: false, middleGray: 0.9 } },
        source: ELevelConsoleProfileSource.CUSTOM,
      },
      exposure
    );

    expect(choice.custom?.exposure).toEqual({ ...exposure, adaptation: 3, isEnabled: false, middleGray: 0.9 });
  });
});
