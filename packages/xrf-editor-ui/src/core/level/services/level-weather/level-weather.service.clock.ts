import { BoundAction, comparer, makeObservable, RefObservable } from "@wirestate/mobx";
import { WorldWeatherReport } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

import { ILevelPersistedWeather } from "@/core/level/lib/weather/level-persisted-weather";
import {
  DEFAULT_LEVEL_WEATHER_CONTROL,
  ILevelWeatherControl,
  LEVEL_WEATHER_NOON,
  toLevelWeatherFactor,
} from "@/core/level/lib/weather/level-weather-control";

/**
 * Clock of the level's weather, as requested and as the renderer last reported it.
 *
 * The renderer owns the running clock.
 */
export class LevelWeatherClock {
  @RefObservable()
  public control: ILevelWeatherControl = DEFAULT_LEVEL_WEATHER_CONTROL;

  /** Time of day in seconds since midnight, as requested or last reported. */
  @RefObservable()
  public time: number = LEVEL_WEATHER_NOON;

  /** Last weather report of the renderer, or null before the first one. */
  @RefObservable()
  public report: Nullable<WorldWeatherReport> = null;

  /**
   * @param persist - Stores the level's weather; called after each change the user makes.
   */
  public constructor(private readonly persist: () => void) {
    // Composed objects are not activated by the container's observable plugin.
    makeObservable(this);
  }

  @BoundAction()
  public setPlaying(isPlaying: boolean): void {
    this.control = { ...this.control, isPaused: !isPlaying };
    this.persist();
  }

  /**
   * Sets the clock's speed.
   *
   * @param factor - Game seconds per real second, limited to the engine's range.
   */
  @BoundAction()
  public setFactor(factor: number): void {
    this.control = { ...this.control, factor: toLevelWeatherFactor(factor) };
    this.persist();
  }

  @BoundAction()
  public setDynamicSun(isDynamicSun: boolean): void {
    this.control = { ...this.control, isDynamicSun };
    this.persist();
  }

  /**
   * Sets the time of day until the renderer reports another.
   *
   * @param time - Seconds since midnight.
   */
  @BoundAction()
  public seekTo(time: number): void {
    this.time = time;
    this.persist();
  }

  /**
   * Stores a weather report and its time.
   *
   * An unchanged report is dropped, so a paused clock causes no redraw.
   *
   * @param report - Weather report of the renderer, or null while nothing plays.
   */
  @BoundAction()
  public noteReport(report: Nullable<WorldWeatherReport>): void {
    if (!comparer.structural(report, this.report)) {
      this.report = report;
    }

    const time: Nullable<number> = report?.time ?? null;

    if (time !== null && time !== this.time) {
      this.time = time;
    }
  }

  /**
   * Pauses the clock without storing it, while a capture borrows the weather.
   */
  @BoundAction()
  public hold(): void {
    this.control = { ...this.control, isPaused: true };
  }

  /**
   * Restores the clock options from before `hold`; the caller seeks to the time.
   *
   * @param control - Clock options to restore.
   */
  @BoundAction()
  public release(control: ILevelWeatherControl): void {
    this.control = control;
  }

  /**
   * Restores the clock options and time stored with a level's weather.
   */
  @BoundAction()
  public restore(memory: Pick<ILevelPersistedWeather, "control" | "time">): void {
    this.control = memory.control;
    this.time = memory.time;
  }

  /**
   * Resets the clock for the next level.
   */
  @BoundAction()
  public reset(): void {
    this.report = null;
    this.control = DEFAULT_LEVEL_WEATHER_CONTROL;
    this.time = LEVEL_WEATHER_NOON;
  }
}
