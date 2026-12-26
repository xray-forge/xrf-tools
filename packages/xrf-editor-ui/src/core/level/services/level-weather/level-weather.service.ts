import { EventBus, inject, Injectable, OnDeactivation, OnDeprovision, OnProvision } from "@wirestate/core";
import { BoundAction, comparer, Computed, flowResult, reaction, RefObservable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { call, cancelFlows, LatestFlow, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { SessionPartResource } from "@xrf/ipc/session";
import { EXrayEngine, XrayEngine } from "@xrf/ipc/types/xrf-engine-target";
import { EWeatherCycleKind, WeatherDescriptor } from "@xrf/ipc/types/xrf-environment";
import {
  LEVEL_ENVIRONMENT_PART,
  LEVEL_WEATHER_PART,
  LevelWeatherCycle,
  LevelWeatherDescription,
  SelectedLevelDescription,
} from "@xrf/ipc/types/xrf-level-source";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { EWorldWeatherPlay, EWorldWeatherTransition, WorldWeatherPlay } from "@xrf/ipc/types/xrf-world";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import {
  DEFAULT_LEVEL_MANUAL_WEATHER,
  ILevelManualWeather,
  toLevelManualDescriptor,
  toLevelManualWeather,
} from "@/core/level/lib/weather/level-manual-weather";
import {
  ILevelPersistedWeather,
  readLevelPersistedWeather,
  toLevelPersistedWeatherKey,
  writeLevelPersistedWeather,
} from "@/core/level/lib/weather/level-persisted-weather";
import { ILevelSavedWeather } from "@/core/level/lib/weather/level-saved-weather";
import {
  DEFAULT_LEVEL_SUN_SHAFTS_OPTIONS,
  ILevelSunShaftsOptions,
} from "@/core/level/lib/weather/level-sun-shafts-options";
import { ILevelWeatherSeed } from "@/core/level/lib/weather/level-weather-seed";
import { ELevelWeatherSource } from "@/core/level/lib/weather/level-weather-source";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelWeatherClock } from "@/core/level/services/level-weather/level-weather.service.clock";

/**
 * Service for the open level's weather: the cycle or manual keyframe to play, its options and its clock.
 *
 * The renderer reads and plays the weather; this service chooses it, receives the time back and stores the state of
 * each level. The manual keyframe also lights a level whose weather cannot play.
 *
 * The level's cycles, effects and textures are a session part, read by its own resource.
 */
@Injectable()
export class LevelWeatherService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Weather of the open level, read again after its environment or weather data changes. */
  private readonly described: SessionPartResource<LevelWeatherDescription>;

  /**
   * Cycle that plays, kept while another is read, and failed when the requested one cannot be read.
   */
  @RefObservable()
  public cycle: AsyncState<LevelWeatherCycle> = AsyncState.idle();

  /** Manual keyframe, or null before one is set. */
  @RefObservable()
  public manual: Nullable<ILevelManualWeather> = null;

  /** Descriptor the manual keyframe was seeded from, which supplies the keys it does not set, or null. */
  @RefObservable()
  public base: Nullable<WeatherDescriptor> = null;

  /** Weather the manual keyframe was seeded from, or null when no cycle played. */
  @RefObservable()
  public seed: Nullable<ILevelWeatherSeed> = null;

  /** Whether the manual keyframe was sent to the renderer, once it lights the level or no cycle plays. */
  @RefObservable()
  public isManualPlayed: boolean = false;

  /** Transition to the weather sent to the renderer next. */
  @RefObservable()
  public transition: EWorldWeatherTransition = EWorldWeatherTransition.CUT;

  @RefObservable()
  public source: ELevelWeatherSource = ELevelWeatherSource.WEATHER;

  /** Steps and minimum density of the sun shafts, stored with the level's weather. */
  @RefObservable()
  public sunShafts: ILevelSunShaftsOptions = DEFAULT_LEVEL_SUN_SHAFTS_OPTIONS;

  /** Clock of the weather. */
  public readonly clock: LevelWeatherClock = new LevelWeatherClock(() => this.persist());

  /** Session whose weather is held or being read. */
  private sessionId: Nullable<string> = null;
  /** Storage key of the level's weather. */
  private memoryKey: Nullable<string> = null;
  /** Cycle stored for the level, kept until one plays so that closing the level early does not lose it. */
  private remembered: string = "";
  /** Cycle last requested, which `reading` returns while it is read. */
  @RefObservable()
  private requested: Nullable<string> = null;
  /** Functions that stop following the open level and its weather, empty while not provisioned. */
  private unfollow: Array<() => void> = [];

  public constructor(
    private readonly loadService: LevelLoadService = inject(LevelLoadService),
    eventBus: EventBus = inject(EventBus)
  ) {
    this.described = new SessionPartResource(
      eventBus,
      [LEVEL_ENVIRONMENT_PART, LEVEL_WEATHER_PART],
      levelsCommands.describeWeather
    );
  }

  /**
   * Weather of the open level with its loading state, idle while none is open.
   */
  @Computed()
  public get description(): AsyncState<LevelWeatherDescription> {
    return this.described.state;
  }

  /**
   * Weather the renderer plays, or null before anything is chosen.
   *
   * It is the manual keyframe while that is the source or no cycle plays, and the cycle otherwise.
   */
  @Computed()
  public get weather(): Nullable<WorldWeatherPlay> {
    const manual: Nullable<WorldWeatherPlay> = this.isManualPlayed
      ? {
          keyframe: toLevelManualDescriptor(this.manual ?? DEFAULT_LEVEL_MANUAL_WEATHER, 0, this.base),
          kind: EWorldWeatherPlay.KEYFRAME,
        }
      : null;

    if (this.source === ELevelWeatherSource.MANUAL && manual) {
      return manual;
    }

    return this.cycle.value ? { kind: EWorldWeatherPlay.CYCLE, name: this.cycle.value.name } : manual;
  }

  /**
   * Reason the level's weather or the requested cycle cannot play, or null.
   *
   * A failed repeat read is not reported, since the weather read before keeps playing.
   */
  @Computed()
  public get failure(): Nullable<string> {
    const description: Nullable<Error> = this.description.value ? null : this.description.error;

    return (description ?? this.cycle.error)?.message ?? null;
  }

  /**
   * Name of the cycle being read, or null.
   */
  @Computed()
  public get reading(): Nullable<string> {
    return this.cycle.isLoading ? this.requested : null;
  }

  /**
   * Engine the weather is read for: that of the open level, or vanilla while none is open.
   */
  @Computed()
  public get engine(): XrayEngine {
    return this.selected?.value.engine.engine ?? EXrayEngine.VANILLA;
  }

  /**
   * Current weather as a manual keyframe: the manual one while it lights the level, or the weather's current mix.
   */
  @Computed()
  public get shown(): ILevelManualWeather {
    const current: Maybe<WeatherDescriptor> = this.isManual ? undefined : this.clock.report?.current;

    return current ? toLevelManualWeather(current) : (this.manual ?? DEFAULT_LEVEL_MANUAL_WEATHER);
  }

  /**
   * Whether the manual keyframe lights the level, by choice or because no cycle plays.
   */
  @Computed()
  public get isManual(): boolean {
    return this.source === ELevelWeatherSource.MANUAL || !this.cycle.value;
  }

  /**
   * The level's `weathers` key when it leads to no cycle of the game, or null.
   *
   * This happens when the game's scripts interpret the key themselves; the game's first cycle then plays.
   */
  @Computed()
  public get unfollowed(): Nullable<string> {
    const description: Nullable<LevelWeatherDescription> = this.description.value;

    return description && description.offered.length === 0 ? description.weather.key : null;
  }

  /**
   * Open level, or null.
   */
  private get selected(): Nullable<SessionSnapshot<SelectedLevelDescription>> {
    return this.loadService.level.value?.selected ?? null;
  }

  /**
   * Starts opening the weather of each level that opens, with or without a viewport.
   *
   * The current cycle is read again after each new read of the level's weather.
   */
  @OnProvision()
  public onProvision(): void {
    this.unfollow = [
      this.loadService.followLevel((selected) => void this.open(selected)),
      reaction(
        () => this.described.snapshot,
        (
          read: Nullable<SessionSnapshot<LevelWeatherDescription>>,
          previous: Maybe<Nullable<SessionSnapshot<LevelWeatherDescription>>>
        ) => {
          if (read && previous && read.sessionId === previous.sessionId && read.revision > previous.revision) {
            void this.rereadCycle(read.sessionId);
          }
        }
      ),
    ];
  }

  @OnDeprovision()
  public onDeprovision(): void {
    this.unfollow.forEach((stop: () => void) => stop());
    this.unfollow = [];
  }

  /**
   * Stores the level's weather state, cancels every read and resets the service for the next level.
   */
  @OnDeactivation()
  @BoundAction()
  public clear(): void {
    cancelFlows(this);
    this.persist();
    this.sessionId = null;
    this.memoryKey = null;
    this.remembered = "";
    this.described.detach();
    this.cycle = AsyncState.idle();
    this.requested = null;
    this.manual = null;
    this.base = null;
    this.seed = null;
    this.isManualPlayed = false;
    this.transition = EWorldWeatherTransition.CUT;
    this.source = ELevelWeatherSource.WEATHER;
    this.sunShafts = DEFAULT_LEVEL_SUN_SHAFTS_OPTIONS;
    this.clock.reset();
  }

  /**
   * Fades to another cycle at the current time and makes the weather light the level.
   *
   * A later pick or another opened level cancels it before it changes anything.
   *
   * @param name - Cycle name.
   */
  @LatestFlow("cycle")
  public *selectCycle(name: string): TFlow {
    const sessionId: Nullable<string> = this.sessionId;

    if (!sessionId) {
      return;
    }

    try {
      if (this.cycle.value?.name === name) {
        this.keepCycle(name);
      } else {
        yield* this.play(sessionId, name);
      }

      this.setSource(ELevelWeatherSource.WEATHER);
      this.persist();
    } catch (error: unknown) {
      this.fail(error);
    }
  }

  /**
   * Pauses the clock without storing it, while a capture borrows the weather.
   *
   * @returns The current state, for `release` to restore.
   */
  @BoundAction()
  public hold(): ILevelSavedWeather {
    const held: ILevelSavedWeather = {
      cycle: this.cycle.value?.name ?? this.remembered,
      source: this.source,
      control: this.clock.control,
      time: this.clock.time,
    };

    this.clock.hold();

    return held;
  }

  /**
   * Plays a cycle at once without a fade, lit by the weather, while the weather is held.
   *
   * Nothing is stored for the level.
   *
   * @param name - Cycle name.
   */
  @LatestFlow("cycle")
  public *cutTo(name: string): TFlow {
    const sessionId: Nullable<string> = this.sessionId;

    if (!sessionId) {
      return;
    }

    if (this.cycle.value?.name !== name) {
      yield* this.play(sessionId, name, EWorldWeatherTransition.CUT);
    }

    const shown: Nullable<WorldWeatherPlay> = this.weather;

    this.source = ELevelWeatherSource.WEATHER;
    this.noteShown(shown, EWorldWeatherTransition.CUT);
  }

  /**
   * Restores the state saved by `hold` without a fade: its cycle, source and clock options.
   *
   * The caller seeks to the saved time, since the renderer owns the clock.
   *
   * @param held - State returned by `hold`.
   */
  @LatestFlow("cycle")
  public *release(held: ILevelSavedWeather): TFlow {
    const sessionId: Nullable<string> = this.sessionId;

    if (!sessionId) {
      return;
    }

    try {
      if (held.cycle && this.cycle.value?.name !== held.cycle) {
        yield* this.play(sessionId, held.cycle, EWorldWeatherTransition.CUT);
      }
    } catch (error: unknown) {
      this.fail(error);
    }

    const shown: Nullable<WorldWeatherPlay> = this.weather;

    this.source = held.source;
    this.clock.release(held.control);
    this.noteShown(shown, EWorldWeatherTransition.CUT);
    this.persist();
  }

  /**
   * Fades between the level's weather and the manual keyframe.
   *
   * The first switch to the manual keyframe seeds it from the current weather.
   *
   * @param source - New source.
   */
  @BoundAction()
  public setSource(source: ELevelWeatherSource): void {
    if (source === this.source) {
      return;
    }

    this.transition = EWorldWeatherTransition.FADE;
    this.source = source;

    if (source === ELevelWeatherSource.MANUAL) {
      this.manual ??= this.seedManual();
      this.playManual(EWorldWeatherTransition.FADE);
    }

    this.persist();
  }

  /**
   * Resets keys of the manual keyframe to the weather it was seeded from, or to noon of `default_clear` without a seed.
   *
   * Does nothing while the weather lights the level.
   *
   * @param keys - Keys to reset.
   */
  @BoundAction()
  public resetManual(keys: ReadonlyArray<keyof ILevelManualWeather>): void {
    if (!this.isManual) {
      return;
    }

    const weather: ILevelManualWeather = this.seed?.weather ?? DEFAULT_LEVEL_MANUAL_WEATHER;

    this.editManual(Object.fromEntries(keys.map((key) => [key, weather[key]])));
  }

  /**
   * Returns whether `resetManual(keys)` would change anything.
   *
   * @param keys - Keys to compare with the seeded weather.
   * @returns False also while the weather lights the level.
   */
  public isManualResettable(keys: ReadonlyArray<keyof ILevelManualWeather>): boolean {
    if (!this.isManual) {
      return false;
    }

    const shown: ILevelManualWeather = this.shown;
    const weather: ILevelManualWeather = this.seed?.weather ?? DEFAULT_LEVEL_MANUAL_WEATHER;

    // Every value is a number, a string or a list of numbers, so equal strings mean equal values.
    return keys.some((key: keyof ILevelManualWeather) => String(shown[key]) !== String(weather[key]));
  }

  /**
   * Changes the manual keyframe, which then lights the level.
   *
   * An edit while the weather lights the level first seeds the keyframe from the current weather, so only the changed
   * keys differ.
   *
   * @param patch - Changed keys.
   */
  @BoundAction()
  public editManual(patch: Partial<ILevelManualWeather>): void {
    if (!this.isManual) {
      this.manual = this.seedManual();
      this.source = ELevelWeatherSource.MANUAL;
    }

    const shown: Nullable<WorldWeatherPlay> = this.weather;

    this.manual = { ...(this.manual ?? DEFAULT_LEVEL_MANUAL_WEATHER), ...patch };
    this.isManualPlayed = true;
    this.noteShown(shown, EWorldWeatherTransition.EASE);
    this.persist();
  }

  @BoundAction()
  public setSunShafts(sunShafts: ILevelSunShaftsOptions): void {
    this.sunShafts = sunShafts;
    this.persist();
  }

  /**
   * Opens the weather of a level, once per session: restores its stored state, then reads and plays it.
   *
   * @param selected - Open level, or null for none.
   */
  private async open(selected: Nullable<SessionSnapshot<SelectedLevelDescription>>): Promise<void> {
    const sessionId: Nullable<string> = selected?.sessionId ?? null;

    if (sessionId === this.sessionId) {
      return;
    }

    this.clear();

    if (!selected) {
      return;
    }

    const memoryKey: string = toLevelPersistedWeatherKey(selected.value);
    const memory: Nullable<ILevelPersistedWeather> = readLevelPersistedWeather(memoryKey);

    this.sessionId = selected.sessionId;
    this.memoryKey = memoryKey;

    if (memory) {
      this.restore(memory);
    }

    await flowResult(this.read(selected, memory?.cycle ?? ""));
  }

  /**
   * Reads the level's weather and plays its stored cycle, or else its start cycle.
   *
   * The manual keyframe plays first when it is the source, and also when no cycle can play. Every play shares the
   * `cycle` lane, so a cycle picked meanwhile or another opened level cancels this one.
   *
   * @param selected - Open level.
   * @param remembered - Stored cycle, or an empty string for none.
   */
  @LatestFlow("cycle")
  private *read(selected: SessionSnapshot<SelectedLevelDescription>, remembered: string): TFlow {
    yield* call(this.described.attach(selected.sessionId));

    const description: Nullable<LevelWeatherDescription> = this.described.value;

    // The manual keyframe lights a level whose weather cannot be read.
    if (!description) {
      this.log.warn("The level's weather is not played:", this.described.error?.message);
      this.playManual(EWorldWeatherTransition.CUT);

      return;
    }

    try {
      // The manual keyframe is sent first, so the cycle never shows before it.
      if (this.source === ELevelWeatherSource.MANUAL) {
        this.playManual(EWorldWeatherTransition.CUT);
      }

      // A stored cycle that the game no longer has falls back to the start cycle.
      if (remembered && (yield* this.playRemembered(selected.sessionId, remembered))) {
        return;
      }

      // The start cycle is the game's own when only its scripts can resolve the level's `weathers`.
      if (description.startCycle) {
        yield* this.play(selected.sessionId, description.startCycle);
      } else if (this.source !== ELevelWeatherSource.MANUAL) {
        this.playManual(EWorldWeatherTransition.CUT);
      }
    } catch (error: unknown) {
      this.fail(error);

      // The manual keyframe lights a level whose weather cannot play.
      this.playManual(EWorldWeatherTransition.CUT);
    }
  }

  /**
   * Restores the stored weather state of a level.
   */
  @BoundAction()
  private restore(memory: ILevelPersistedWeather): void {
    this.source = memory.source;
    this.clock.restore(memory);
    this.manual = memory.manual;
    this.base = memory.base;
    this.seed = memory.seed;
    this.sunShafts = memory.sunShafts;
    this.remembered = memory.cycle;
  }

  /**
   * Creates a manual keyframe from the current weather, or from noon of `default_clear` when none is reported.
   *
   * It also sets `base` and `seed`.
   */
  private seedManual(): ILevelManualWeather {
    const current = this.clock.report?.current;
    const weather: ILevelManualWeather = current ? toLevelManualWeather(current) : DEFAULT_LEVEL_MANUAL_WEATHER;

    this.base = current ?? null;
    this.seed = current && this.cycle.value ? { cycle: this.cycle.value.name, time: this.clock.time, weather } : null;

    return weather;
  }

  /**
   * Sends the manual keyframe to the renderer, creating the default one when none is set.
   *
   * @param transition - Transition from the current weather.
   */
  @BoundAction()
  private playManual(transition: EWorldWeatherTransition): void {
    const shown: Nullable<WorldWeatherPlay> = this.weather;

    this.manual ??= DEFAULT_LEVEL_MANUAL_WEATHER;
    this.isManualPlayed = true;
    this.noteShown(shown, transition);
  }

  /**
   * Plays the cycle stored for a level.
   *
   * @param sessionId - Session of the level.
   * @param name - Cycle name.
   * @returns Whether it plays; false when it cannot be read.
   */
  private *playRemembered(sessionId: string, name: string): TFlow<boolean> {
    try {
      yield* this.play(sessionId, name);

      return true;
    } catch (error: unknown) {
      this.log.warn(`The remembered cycle '${name}' is not played:`, transformError(error).message);

      return false;
    }
  }

  /**
   * Requests the current cycle again, after the pick has cancelled the read of another one.
   *
   * @param name - Name of the current cycle.
   */
  @BoundAction()
  private keepCycle(name: string): void {
    this.requested = name;

    if (this.cycle.isLoading) {
      this.cycle = this.cycle.asReady();
    }
  }

  /**
   * Reads a cycle for the panels, then plays it, within the caller's flow on the `cycle` lane.
   *
   * @param sessionId - Session of the level.
   * @param name - Cycle name.
   * @param transition - Transition from the current weather.
   */
  private *play(
    sessionId: string,
    name: string,
    transition: EWorldWeatherTransition = EWorldWeatherTransition.FADE
  ): TFlow {
    this.requested = name;
    this.cycle = this.cycle.asLoading();

    try {
      const cycle: LevelWeatherCycle = yield* this.readCycle(sessionId, name);
      const shown: Nullable<WorldWeatherPlay> = this.weather;

      this.cycle = this.cycle.asReady(cycle);
      this.noteShown(shown, transition);
    } finally {
      // The read failed or was cancelled, so the previous cycle keeps playing. The caller decides whether to report a
      // failure.
      if (this.cycle.isLoading) {
        this.cycle = this.cycle.value ? this.cycle.asReady() : this.cycle.asIdle();
      }
    }
  }

  /**
   * Returns a cycle from the level's weather, or reads it from the game.
   *
   * A cycle older than the level's weather is read again.
   *
   * @param sessionId - Session of the level.
   * @param name - Cycle name.
   * @returns The cycle.
   */
  private *readCycle(sessionId: string, name: string): TFlow<LevelWeatherCycle> {
    const offered: Maybe<LevelWeatherCycle> = this.description.value?.offered.find(
      (it: LevelWeatherCycle) => it.name === name
    );

    if (offered) {
      return offered;
    }

    const read: SessionSnapshot<LevelWeatherCycle> = yield* call(
      levelsCommands.readLevelCycle(sessionId, { kind: EWeatherCycleKind.CYCLE, name })
    );

    const shown: Maybe<number> = this.described.snapshot?.revision;

    return read.revision < (shown ?? read.revision) ? yield* this.readCycle(sessionId, name) : read.value;
  }

  /**
   * Reads the current cycle again after a new read of the level's weather, without changing what plays.
   *
   * It has its own lane, so it never cancels a pick, and its answer is dropped when another cycle plays meanwhile.
   *
   * @param sessionId - Session of the level.
   */
  @LatestFlow()
  private *rereadCycle(sessionId: string): TFlow {
    const name: Maybe<string> = this.cycle.value?.name;

    if (!name) {
      return;
    }

    try {
      const cycle: LevelWeatherCycle = yield* this.readCycle(sessionId, name);

      if (this.cycle.value?.name === name) {
        this.cycle = this.cycle.map(() => cycle);
      }
    } catch (error: unknown) {
      this.log.warn("The level's cycle played was not read again:", transformError(error).message);
    }
  }

  /**
   * Sets the transition when the weather to play has changed; the first weather of a level always cuts in.
   *
   * @param shown - Weather played before the change.
   * @param transition - Transition for any weather after the first.
   */
  private noteShown(shown: Nullable<WorldWeatherPlay>, transition: EWorldWeatherTransition): void {
    if (!comparer.structural(this.weather, shown)) {
      this.transition = shown ? transition : EWorldWeatherTransition.CUT;
    }
  }

  /**
   * Marks the requested cycle as failed; the weather's own read failure is reported by its resource.
   *
   * @param error - Reason for the failure.
   */
  private fail(error: unknown): void {
    const failure: Error = transformError(error);

    this.log.warn("The level's weather is not played:", failure.message);
    this.cycle = this.cycle.asFailed(failure);
  }

  /**
   * Stores the weather state of the open level, once a cycle or a manual keyframe exists.
   */
  private persist(): void {
    const cycle: string = this.cycle.value?.name ?? this.remembered;

    if (this.memoryKey && (cycle || this.manual)) {
      writeLevelPersistedWeather(this.memoryKey, {
        control: this.clock.control,
        cycle,
        base: this.base,
        manual: this.manual,
        seed: this.seed,
        source: this.source,
        sunShafts: this.sunShafts,
        time: this.clock.time,
      });
    }
  }
}
