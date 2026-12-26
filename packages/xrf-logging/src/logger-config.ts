import { Nullable } from "@xrf/types";

import { ILogSink } from "#/logger.types";

/**
 * Settings every logger reads at each line: whether logging is on, and the sink that also receives the lines.
 */
export class LoggerConfig {
  private currentSink: Nullable<ILogSink> = null;
  private isOn: boolean = true;

  /**
   * Returns the sink that also receives every line, or null when none is installed.
   */
  public get sink(): Nullable<ILogSink> {
    return this.currentSink;
  }

  /**
   * Returns whether loggers write anything, to the console or the sink.
   */
  public get isEnabled(): boolean {
    return this.isOn;
  }

  /**
   * Installs the sink that also receives every line, replacing any earlier one.
   *
   * @param sink - Sink to install.
   */
  public install(sink: ILogSink): void {
    this.currentSink = sink;
  }

  /**
   * Removes a sink, unless another one has replaced it.
   *
   * @param sink - Sink its owner installed.
   */
  public release(sink: ILogSink): void {
    if (this.currentSink === sink) {
      this.currentSink = null;
    }
  }

  /**
   * Switches every logger, existing ones included, on or off from the next line.
   *
   * @param isEnabled - Whether loggers write anything.
   */
  public setEnabled(isEnabled: boolean): void {
    this.isOn = isEnabled;
  }

  /**
   * Restores the initial state: logging on, no sink.
   */
  public reset(): void {
    this.currentSink = null;
    this.isOn = true;
  }
}

/**
 * Logger settings shared by the whole page.
 */
export const LOGGER_CONFIG: LoggerConfig = new LoggerConfig();
