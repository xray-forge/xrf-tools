import { BoundAction, Computed, makeObservable, RefObservable } from "@wirestate/mobx";
import { Logger } from "@xrf/logging";

import { getLocalStorageValue, setLocalStorageValueSafe } from "@/core/storage/read-write";
import { IStoredValueCodec } from "@/core/storage/stored-value-codec";

/**
 * Observable setting kept in local storage.
 *
 * It is read once, on construction, and every `set` writes it. A refused write is logged, not thrown. A stored value
 * that cannot be read is replaced by the default, never migrated.
 */
export class StoredValue<T> {
  /**
   * Reads a stored value once, without observing it.
   *
   * @param key - Storage key from `keys.ts`.
   * @param codec - String format of the value.
   * @returns The value, or its default when the stored content cannot be read.
   */
  public static read<T>(key: string, codec: IStoredValueCodec<T>): T {
    try {
      return codec.read(getLocalStorageValue(key));
    } catch (error: unknown) {
      Logger.warn("Discarding unreadable local storage value:", key, error);

      return codec.read(null);
    }
  }

  @RefObservable()
  private current: T;

  /**
   * @param key - Storage key from `keys.ts`.
   * @param codec - String format of the value.
   */
  public constructor(
    private readonly key: string,
    private readonly codec: IStoredValueCodec<T>
  ) {
    this.current = StoredValue.read(key, codec);

    // The container's observable plugin does not activate state composed into a service.
    makeObservable(this);
  }

  @Computed()
  public get value(): T {
    return this.current;
  }

  /**
   * Sets the value and stores it.
   *
   * @param value - New value.
   */
  @BoundAction()
  public set(value: T): void {
    this.current = value;
    setLocalStorageValueSafe(this.key, this.codec.write(value));
  }
}
