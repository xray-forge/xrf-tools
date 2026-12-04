import { inject, Injectable } from "@wirestate/core";
import { BoundAction, comparer, Computed, reaction } from "@wirestate/mobx";
import { EWorldWeatherPlay, WorldWeatherControl, WorldWeatherPlay, WorldWeatherReport } from "@xrf/ipc/types/xrf-world";
import { Maybe, Nullable } from "@xrf/types";

import { LevelWeatherService } from "@/core/level/services/level-weather";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import {
  INativeViewportBehavior,
  INativeViewportHost,
  NativeViewportService,
} from "@/core/render/services/native-viewport";

/**
 * The level's weather as its viewport plays it: what plays, how its clock runs, the effects played over it, and where
 * it stands, heard back into the weather's clock.
 */
@Injectable()
export class LevelWeatherPlaybackService implements INativeViewportBehavior {
  private viewport: Nullable<NativeViewport> = null;

  /**
   * @param weatherService - The weather asked for, and where it stands.
   * @param nativeViewportService - What the viewport applied, whose sky draws the sun.
   */
  public constructor(
    private readonly weatherService: LevelWeatherService = inject(LevelWeatherService),
    private readonly nativeViewportService: NativeViewportService = inject(NativeViewportService)
  ) {}

  /**
   * The sun or moon the sky draws now, by its `suns.ltx` section, or null for neither: apart from the rest of what the
   * renderer applied, which changes with every report while the weather plays.
   */
  @Computed()
  public get drawnSun(): Nullable<string> {
    return this.nativeViewportService.applied?.sun ?? null;
  }

  /**
   * Plays the level's weather on from a time of day, which is where its clock stands from then on.
   *
   * @param time - Seconds since midnight.
   */
  @BoundAction()
  public seek(time: number): void {
    this.weatherService.clock.seekTo(time);
    this.viewport?.seekWeather(time);
  }

  /**
   * @param name - The weather effect to play over the cycle from the clock's time, or null to end the one playing.
   */
  @BoundAction()
  public playEffect(name: Nullable<string>): void {
    this.viewport?.playWeatherEffect(name);
  }

  /** Plays a weather ambient effect near the camera at once, ending the one playing; none plays indoors. */
  @BoundAction()
  public playAmbientEffect(): void {
    this.viewport?.playAmbientEffect();
  }

  public attach(viewport: NativeViewport, host: INativeViewportHost): Array<() => void> {
    const { weatherService } = this;

    this.viewport = viewport;

    return [
      reaction(
        () => weatherService.weather,
        (play: Nullable<WorldWeatherPlay>, previous: Maybe<Nullable<WorldWeatherPlay>>) => {
          viewport.playWeather(play ?? { kind: EWorldWeatherPlay.NONE }, weatherService.transition);

          // The renderer's clock starts at noon: a level's first weather plays on from where its own clock stands.
          if (play && !previous) {
            viewport.seekWeather(weatherService.clock.time);
          }
        },
        { equals: comparer.structural, fireImmediately: true }
      ),
      reaction(
        (): WorldWeatherControl => ({
          ...weatherService.clock.control,
          // The keyframe set by hand stands its sun by its own angles.
          isDynamicSun: weatherService.clock.control.isDynamicSun && !weatherService.isManual,
        }),
        (control: WorldWeatherControl) => viewport.setWeatherControl(control),
        { equals: comparer.structural, fireImmediately: true }
      ),
      reaction(
        () => host.weather,
        (report: Nullable<WorldWeatherReport>) => weatherService.clock.noteReport(report)
      ),
      () => this.release(),
    ];
  }

  private release(): void {
    this.viewport = null;
  }
}
