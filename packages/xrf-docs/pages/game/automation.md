# Automation

The game can run from a script: without a window, from a list of commands, or from a recording. A tool can also control a
game that is running.

## Run commands without a window

[`xrf-game console`](/game/command-line/console) reads console lines from a file, or from standard input, and prints
each with its answer:

```text
start all
status
save test
quit
```

```powershell
xrf-game console commands.txt --root C:\Games\xrf\gamedata --saves .\saves --development
```

- Each line waits until the game has loaded and settled.
- The first line that fails ends the run with exit code 1.
- Saves need `--saves` with a directory. Your own saves are not used.
- Commands of the window, such as `screenshot`, are not available.

## Record and replay a game

A recording repeats a game exactly, which helps to find the cause of a bug. Add
[`--record`](/game/command-line/start#record) to a start, and play:

```powershell
xrf-game start all --root C:\Games\xrf\gamedata --record session.jsonl
```

Watch it again, or check without a window that it still plays out the same:

```powershell
xrf-game replay session.jsonl --root C:\Games\xrf\gamedata
xrf-game verify session.jsonl --root C:\Games\xrf\gamedata
```

A recording is meant for the same computer, the same version of the game and the same game files. With any of them
changed, the replay can go differently, which `verify` reports.

## Control a running game

`xrf-game-mcp.exe`, beside the game, is a server of the
[Model Context Protocol](https://modelcontextprotocol.io/). It lets an AI agent or another client start the game, enter
console commands, press keys, take screenshots and [read the state of the game](/game/bridge-reads).

Register it in your client as a server that uses standard input and output. Many clients take this form:

```json
{
  "mcpServers": {
    "xrf-game": { "command": "C:/Tools/xrf/xrf-game-mcp.exe", "args": [] }
  }
}
```

The bridge starts the game itself. To connect it to a game you started, start that game with
[`--listen`](/game/command-line/shared-options#listen).

## Exit codes

| Code | Meaning                                                     |
| ---- | ----------------------------------------------------------- |
| 0    | The run ended as intended, or the check passed              |
| 1    | The run could not start or finish, or a console line failed |
| 2    | A replay went differently from its recording                |
| 3    | A check found game data that the game cannot use            |
| 64   | The command line was invalid, and nothing ran               |
| 101  | The game crashed                                            |
