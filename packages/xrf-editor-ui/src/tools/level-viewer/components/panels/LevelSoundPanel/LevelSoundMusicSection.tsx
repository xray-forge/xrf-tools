import { WorldMusicCommand, WorldSoundMusicReport } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";
import { EditorPanelProperty, EditorPanelSection, EditorPanelSectionEmpty } from "@xrf/ui/editor/panel";
import { EditorPopoverSelectRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Slider } from "@xrf/ui/form/control";
import { MenuItem } from "@xrf/ui/menu";
import { ReactElement, RefObject, useCallback, useEffect, useRef, useState } from "react";

import { formatLevelSoundSeconds, formatLevelSoundTrackTime } from "@/tools/level-viewer/lib/sound/level-sound-format";

/**
 * Seek whose position the slider keeps until a later report confirms it.
 */
interface ILevelSoundSeek {
  position: number;
  track: Nullable<string>;
  /** Set once the world answers: the report shown then and the number of reports since. */
  answered: Nullable<{ last: Nullable<WorldSoundMusicReport>; reports: number }>;
}

/**
 * Select value for the game's own schedule.
 */
const BY_SCHEDULE: string = "";

/**
 * One second in milliseconds, the slider's step.
 */
const SECOND_MS: number = 1000;

/**
 * Largest distance from the sought position at which a report confirms the seek, in milliseconds.
 */
const SEEK_REACHED_MS: number = 2000;

/**
 * Number of reports after the answer at which the slider follows them regardless.
 */
const SEEK_REPORTS_MOST: number = 2;

interface ILevelSoundMusicSectionProps extends BaseComponentProps {
  /** State of the level's music, or null when the level has none. */
  music: Nullable<WorldSoundMusicReport>;
  /** Sends a command to the world, resolving once it answers. */
  onCommand: (command: WorldMusicCommand) => Promise<unknown>;
}

/**
 * Level music: the track by schedule or by choice, and a slider to seek in it.
 */
export function LevelSoundMusicSection({
  "data-testid": dataTestId = "level-sound-music-section",
  id,
  className,
  music,
  onCommand,
}: ILevelSoundMusicSectionProps): ReactElement {
  // Also kept in a ref, since a key press sends its change and release in one event, before the state renders. The
  // music seeks only on release.
  const [dragged, setDragged] = useState<Nullable<number>>(null);
  const held: RefObject<Nullable<number>> = useRef<Nullable<number>>(null);
  // A report requested before the seek can arrive after it. The slider keeps the sought position until a report
  // confirms it, the track changes, or `SEEK_REPORTS_MOST` reports arrive.
  const [seek, setSeek] = useState<Nullable<ILevelSoundSeek>>(null);
  const shown: RefObject<Nullable<WorldSoundMusicReport>> = useRef<Nullable<WorldSoundMusicReport>>(music);

  const onTrack = useCallback(
    (track: string) => void onCommand(track === BY_SCHEDULE ? { kind: "schedule" } : { kind: "play", track }),
    [onCommand]
  );

  const onDrag = useCallback((_: Event, value: number | ReadonlyArray<number>) => {
    held.current = typeof value === "number" ? value : (value[0] ?? 0);
    setDragged(held.current);
  }, []);

  const onRelease = useCallback(() => {
    if (held.current !== null) {
      const position: number = Math.round(held.current);

      setSeek({ position, track: shown.current?.track ?? null, answered: null });
      // A later seek replaces this one, so its answer is ignored.
      void onCommand({ kind: "seek", position }).finally(() =>
        setSeek((current) =>
          current?.position === position && current.answered === null
            ? { ...current, answered: { last: shown.current, reports: 0 } }
            : current
        )
      );
    }

    held.current = null;
    setDragged(null);
  }, [onCommand]);

  useEffect(() => {
    shown.current = music;
  }, [music]);

  useEffect(() => {
    if (!seek?.answered || music === seek.answered.last) {
      return;
    }

    const reports: number = seek.answered.reports + 1;
    const isReached: boolean =
      !music || music.track !== seek.track || Math.abs(music.position - seek.position) < SEEK_REACHED_MS;

    setSeek(isReached || reports >= SEEK_REPORTS_MOST ? null : { ...seek, answered: { last: music, reports } });
  }, [music, seek]);

  if (!music || music.tracks.length === 0) {
    return (
      <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Music"}>
        <EditorPanelSectionEmpty label={"The level names no music."} />
      </EditorPanelSection>
    );
  }

  const position: number = dragged ?? seek?.position ?? music.position;

  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Music"}>
      <EditorPopoverSelectRow
        label={"Track"}
        description={"Plays the level's music by the game's schedule, or one track chosen by hand."}
        value={music.chosen ?? BY_SCHEDULE}
        renderValue={(value: string) => value || "By schedule"}
        onChange={onTrack}
      >
        <MenuItem dense value={BY_SCHEDULE}>
          By schedule
        </MenuItem>
        {music.tracks.map((track: string) => (
          <MenuItem key={track} dense value={track}>
            {track}
          </MenuItem>
        ))}
      </EditorPopoverSelectRow>

      {music.track ? (
        <>
          <EditorPanelProperty
            label={music.track}
            value={`${formatLevelSoundTrackTime(position)} / ${formatLevelSoundTrackTime(music.length)}`}
          />
          <Slider
            size={"small"}
            min={0}
            max={Math.max(music.length, SECOND_MS)}
            step={SECOND_MS}
            value={Math.min(position, music.length)}
            aria-label={"Play the track from"}
            getAriaValueText={formatLevelSoundTrackTime}
            onChange={onDrag}
            onChangeCommitted={onRelease}
          />
        </>
      ) : (
        <EditorPanelProperty label={"Next"} value={`In ${formatLevelSoundSeconds(music.wait)}`} />
      )}
    </EditorPanelSection>
  );
}
