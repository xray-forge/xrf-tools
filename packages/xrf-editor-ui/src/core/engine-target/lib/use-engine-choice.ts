import { assetsCommands } from "@xrf/ipc/commands/assets";
import { EXrayEngineChoice, XrayEngineResolution } from "@xrf/ipc/types/xrf-engine-target";
import { Nullable } from "@xrf/types";
import { useCallback, useEffect, useState } from "react";

import { createRoots } from "@/core/assets/lib/roots";

import { readEngineChoice, writeEngineChoice } from "./engine-choice-memory";

interface IRootValue<T> {
  root: Nullable<string>;
  value: T;
}

/**
 * Engine choice of a game root, and what Auto resolves to.
 */
export interface IEngineChoice {
  /** Engine remembered for the root, or Auto. */
  choice: EXrayEngineChoice;
  /** Detected engine, or null with no root, before detection answers or after it fails. */
  detection: Nullable<XrayEngineResolution>;
  /** Whether detection is still running for the root. */
  isDetecting: boolean;
  /** Sets the choice and remembers it for the root. */
  setChoice: (choice: EXrayEngineChoice) => void;
}

/**
 * Reads the engine remembered for a game root and detects the one Auto would use.
 *
 * A failed detection is not reported, since Auto still resolves when the root is opened.
 *
 * @param field - Game root; null or empty while none is picked.
 */
export function useEngineChoice(field: Nullable<string>): IEngineChoice {
  const root: Nullable<string> = field === "" ? null : field;
  const [chosen, setChosen] = useState<IRootValue<EXrayEngineChoice>>(() => ({ root, value: readEngineChoice(root) }));
  const [detected, setDetected] = useState<IRootValue<Nullable<XrayEngineResolution>>>({ root: null, value: null });

  const setChoice = useCallback(
    (choice: EXrayEngineChoice): void => {
      if (root !== null) {
        writeEngineChoice(root, choice);
      }

      setChosen({ root, value: choice });
    },
    [root]
  );

  useEffect(() => {
    if (root === null) {
      return;
    }

    let isCurrent: boolean = true;

    assetsCommands
      .detectEngine(createRoots([root]))
      .then((detection: Nullable<XrayEngineResolution>) => {
        if (isCurrent) {
          setDetected({ root, value: detection ?? null });
        }
      })
      .catch(() => {
        if (isCurrent) {
          setDetected({ root, value: null });
        }
      });

    return () => {
      isCurrent = false;
    };
  }, [root]);

  return {
    choice: chosen.root === root ? chosen.value : readEngineChoice(root),
    detection: detected.root === root ? detected.value : null,
    isDetecting: root !== null && detected.root !== root,
    setChoice,
  };
}
