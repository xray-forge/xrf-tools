import { Nullable, Optional } from "@xrf/types";
import { useCallback, useEffect, useRef } from "react";

/**
 * Function that guesses a path, such as a tool's output directory, or returns null.
 */
export type TPathSeed = () => Promise<Nullable<string>>;

export interface IPathSeedOptions {
  /** Returns the guess; absent when the field has none. */
  seed?: TPathSeed;
  /** Receives a guess that was not superseded. */
  onSeeded: (path: string) => void;
}

export interface IPathSeed {
  /** Requests a guess, superseding any in progress. */
  request: () => void;
  /** Drops the guess in progress, because the field got a better value. */
  supersede: () => void;
}

/**
 * Requests a path guess that can be superseded before it arrives. A failed guess is ignored.
 *
 * @param options - Guess and its receiver.
 * @param options.seed - Returns the guess.
 * @param options.onSeeded - Receives a guess that was not superseded.
 * @returns The actions that request a guess and drop one.
 */
export function usePathSeed({ seed, onSeeded }: IPathSeedOptions): IPathSeed {
  // Refs keep both actions stable while callers pass new functions every render.
  const seedRef = useRef<Optional<TPathSeed>>(seed);
  const onSeededRef = useRef<(path: string) => void>(onSeeded);

  /**
   * Number of the latest guess, increased by anything that makes earlier ones stale.
   */
  const generationRef = useRef<number>(0);

  seedRef.current = seed;
  onSeededRef.current = onSeeded;

  const supersede = useCallback((): void => {
    generationRef.current += 1;
  }, []);

  const request = useCallback((): void => {
    const resolveSeed: Optional<TPathSeed> = seedRef.current;

    if (!resolveSeed) {
      return;
    }

    const generation: number = (generationRef.current += 1);

    resolveSeed()
      .then((guessed: Nullable<string>) => {
        if (guessed && generation === generationRef.current) {
          onSeededRef.current(guessed);
        }
      })
      .catch(() => undefined);
  }, []);

  useEffect(() => supersede, [supersede]);

  return { request, supersede };
}
