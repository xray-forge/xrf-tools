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
 * Service that plays the level's weather in the native viewport and reports the clock back to `LevelWeatherService`.
 */
@Injectable()
export class LevelWeatherPlaybackService implements INativeViewportBehavior {
  private viewport: Nullable<NativeViewport> = null;

  /**
   * @param weatherService - Source of the weather to play and of its clock.
   * @param nativeViewportService - Source of what the viewport applied, such as the drawn sun.
   */
  public constructor(
    private readonly weatherService: LevelWeatherService = inject(LevelWeatherService),
    private readonly nativeViewportService: NativeViewportService = inject(NativeViewportService)
  ) {}

  /**
   * `suns.ltx` section of the sun or moon in the sky, or null when neither shows.
   *
   * It is separate from the applied report, which changes with every report while the weather plays.
   */
  @Computed()
  public get drawnSun(): Nullable<string> {
    return this.nativeViewportService.applied?.sun ?? null;
  }

  /**
   * Moves the weather's clock to a time of day.
   *
   * @param time - Seconds since midnight.
   */
  @BoundAction()
  public seek(time: number): void {
    this.weatherService.clock.seekTo(time);
    this.viewport?.seekWeather(time);
  }

  /**
   * Plays a weather effect over the cycle, or ends the current one.
   *
   * @param name - Effect name, or null to end it.
   */
  @BoundAction()
  public playEffect(name: Nullable<string>): void {
    this.viewport?.playWeatherEffect(name);
  }

  /**
   * Plays an ambient effect of the weather near the camera, ending the current one; none plays indoors.
   */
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

          // The renderer's clock starts at noon, so a level's first weather needs its own time.
          if (play && !previous) {
            viewport.seekWeather(weatherService.clock.time);
          }
        },
        { equals: comparer.structural, fireImmediately: true }
      ),
      reaction(
        (): WorldWeatherControl => ({
          ...weatherService.clock.control,
          // The manual keyframe places its sun by its own angles.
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
