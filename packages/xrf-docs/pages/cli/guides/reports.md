# Use the CLI in scripts

A script needs to know whether a command succeeded, and sometimes what it found. The [exit code](/cli/#exit-codes) tells
the first, and a report the second.

## Stop on a problem

Every `verify` command exits with code 3 if the check fails, and with 0 if it passes. Warnings alone do not fail it. In
PowerShell:

```powershell
xrf-cli xray-gamedata verify ./gamedata --silent
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
```

Code 1 is different from 3: the check could not finish, so its result says nothing about the files.

## Read a report

[`--report`](/cli/shared-options#report) writes a report to a file as JSON, and [`--json`](/cli/shared-options#json)
prints it. The other messages then go to standard error, so the output has nothing but the report:

```powershell
$report = xrf-cli xray-gamedata verify ./gamedata --json | ConvertFrom-Json
$report.result.checks.findings | Group-Object ruleId | Select-Object Count, Name
```

All reports have the same frame:

```json
{
  "build": { "version": "0.1.0", "kind": "release", "commit": "…" },
  "command": ["gamedata", "verify"],
  "duration": 637,
  "execution": { "workers": 32 },
  "exitCode": 3,
  "result": {}
}
```

- `duration` is in milliseconds.
- `result` is what the command found or did, and is different for each command. To see what a command writes, run it
  once.
- If the command fails, `error` says why.

### Reports of `xray-gamedata verify`

`result.status` is the outcome: `passed`, `failed`, or `incomplete` or `error` if a check could not finish.
`result.checks` has one entry for each check, with its own `status` and a list of `findings`:

```json
{
  "ruleId": "ltx.formatting",
  "severity": "failure",
  "subject": "configs/system.ltx",
  "message": "LTX file needs formatting"
}
```

A `severity` of `warning` does not fail the check. `ruleId` is the name of the [rule](/cli/guides/gamedata-rules), and
`subject` the file it concerns. Use these two in scripts, not the message, whose wording can change.

## Limit the load

Commands that do much work use all cores of the processor. To leave some free, such as on a shared build server, set
[`--jobs`](/cli/xray-gamedata/verify#jobs) to a number of cores or a share of them:

```powershell
xrf-cli xray-gamedata verify ./gamedata --jobs 50%
```
