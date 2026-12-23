# gdtoolkit

**A command-line tool that helps AI agents keep Godot code simple.** It measures the complexity and
size of GDScript (`.gd`) and Godot shader (`.gdshader`, `.gdshaderinc`) code and lists the functions
and files over a limit, worst first. An agent checks the code it wrote, sees what to simplify, and
measures the result again.

It does not need Godot to be installed. It only reads your source code: it never changes or runs it.

## Use it with an agent

1. Install the tool (needs a recent Rust and a C compiler):

   ```bash
   cargo install --locked --git https://github.com/OREBRON/gdtoolkit
   ```

2. Add this to the `AGENTS.md` or `CLAUDE.md` of your project:

   ```markdown
   ## Code complexity

   - Before you use gdtoolkit for the first time, read the output of `gdtoolkit --help-llm`.
   - After you change .gd or .gdshader files, run `gdtoolkit --base main` and simplify what it lists.
   ```

   [`--base main`](#check-only-your-changes) lists only code that is new or got worse since the branch
   left `main`, so the agent does not start to clean up older code. Nothing has to be recorded first,
   also if the project already has violations.

3. If the project is not in git, record a [baseline](#baseline) instead and write the command above as
   `gdtoolkit --baseline complexity.json`.

`gdtoolkit --help-llm` tells the agent how to read the output, how to lower each metric, which
workflow to follow and which rules to keep. Its text is in `src/guide.md`. `--help` is for people.

Decisions made with agents in mind:

- **Short output:** Each finding is one line with only the metrics over their limit. Only the 50
  worst are shown by default, so the context does not fill up.
- **Only its own changes:** `--base` leaves out violations that were there before.
- **Clear result:** The first line starts with `PASS`, `FAIL` or, if a file could not be fully read,
  `INCOMPLETE`.
- **No comment to silence a finding:** Nothing written in the code can hide a violation.
- **A baseline never gets looser:** An existing baseline takes no new violations and no higher scores.

An agent can still change `gdtoolkit.toml` or delete the baseline. The guide forbids it unless you
ask for it, but the tool cannot prevent it, so review changes to these two files before you accept them.

## Commands

```bash
gdtoolkit                          # current folder, 50 worst findings
gdtoolkit player.gd scripts/       # only these files and folders
gdtoolkit --base main              # only what is new or worse than on main
gdtoolkit --all player.gd          # every score, also those within the limits
gdtoolkit --max-cognitive 20       # change a limit for this run
```

Exit code: `0` no limit exceeded (`PASS` or `INCOMPLETE`), `1` at least one limit exceeded, `2` error.
With `--base` or `--baseline`, violations that are not new and did not get worse do not count.
Files covered by `.gitignore`, hidden folders and `addons/` are skipped.

## Output

The default output is a short text that is easy to read for agents and people. The verdict and the
limits come first, then one line per finding, worst first:

```text
FAIL: 120 over the limit, 7 accepted by the baseline, in 90 files. Showing the 50 worst; use --limit 0 for all, or pass a path.
Limits: cognitive 15, cyclomatic 10, function-lines 50, parameters 5, nesting 4, file-lines 500
player.gd:36 _process: cognitive 84, nesting 5
enemy.gd:20 attack: cognitive 53 (baseline 52)
```

| Option | Effect |
|---|---|
| `--base REF` | Checks only [what changed](#check-only-your-changes) since the git revision REF |
| `--limit N` | Shows the N worst findings. Default 50, `0` for all |
| `--all` | Lists everything with all its metrics, also what is within the limits |
| `--exclude PATTERN` | Skips files matching the pattern; can be repeated |
| `--include-addons` | Also checks `addons/` folders, which are skipped by default |
| `--format text` | The default text |
| `--format json` | One JSON document |
| `--format jsonl` | The summary on the first line, then one finding per line |

`--limit` applies to every format. Use `--limit 0` in scripts that need every finding.
The exit code covers all findings, also those that are not shown.

### JSON and JSONL

`--format jsonl`:

```json
{"passed":false,"summary":{"files":90,"functions":800,"failed":120,"accepted":7,"shown":50,"hidden":70,"skipped_addons":0,"excluded":0},"limits":{"cognitive":15,"cyclomatic":10,"function-lines":50,"parameters":5,"nesting":4,"file-lines":500},"syntax_errors":[]}
{"path":"player.gd","line":36,"name":"_process","cognitive":84,"nesting":5}
{"path":"enemy.gd","line":20,"name":"attack","cognitive":53,"baseline":{"cognitive":52}}
```

`--format json` has the same fields in one document, with the findings in the `findings` list.

- A finding only has the metrics over their limit. `baseline` shows the limits raised by the baseline.
- With `--base`, a finding has `base` instead, for example `"base":{"cognitive":12}`: the old scores
  that the text shows as `(was 12)`. It is left out if there are none. `summary.files` then counts the
  changed files and `summary.unchanged` the unchanged ones.
- `--all` adds every metric and a `status` (`ok`, `accepted`, `failed`).
- `syntax_errors` lists the files whose scores may be wrong, each with its `path` and the `line` where
  the parser lost track. If it is not empty, `passed: true` corresponds to `INCOMPLETE`.
  `"in_base": true` marks a mistake in the old version that `--base` compares with; `line` is the line
  there.
- Errors (exit code `2`) are written to stderr as plain text in every format.

## Metrics

| Metric | Option | Default limit | What counts |
|---|---|---|---|
| `cognitive` | `--max-cognitive` | 15 | See [Scoring](#scoring) |
| `cyclomatic` | `--max-cyclomatic` | 10 | See [Scoring](#scoring) |
| `function-lines` | `--max-function-lines` | 50 | Lines of code of the function, with its signature |
| `parameters` | `--max-parameters` | 5 | Parameters of the function |
| `nesting` | `--max-nesting` | 4 | The deepest block inside blocks; `match` arms and ternaries add nothing |
| `file-lines` | `--max-file-lines` | 500 | Lines of code of the file; reported under the name `<file>` |

Blank lines and comments are not counted as lines. A score equal to the limit passes, a higher one
is a violation.

## Project settings

A `gdtoolkit.toml` in the root folder of your project is read on every run. All fields are optional:

```toml
exclude = ["tests", "*_generated.gd"]
include-addons = false

[limits]
cognitive = 20
file-lines = 800
```

- The file is searched from the folder of the first given path upwards; the nearest one is used.
- `exclude` patterns follow the `.gitignore` rules: `tests` skips `tests` folders at every level,
  `/tests` only the one in the root. Patterns in the file are relative to its folder, `--exclude`
  patterns to the current folder. Both apply together.
- No pattern is excluded by default, not even `tests`; only `addons/` is skipped.
- A file or folder given on the command line is checked even if it matches a pattern.
- Limits are taken from the command line, then feature flags, then `gdtoolkit.toml`, then the defaults.
- An unknown field or a wrong value is an error (exit code `2`).

## Check only your changes

In a git repository, `--base` compares your code with an older revision. A function or file fails only
if it is over a limit and is new or scores higher than before:

```bash
gdtoolkit --base main          # everything since your branch left main
gdtoolkit --base origin/main   # the same if you work on main itself and have not pushed yet
gdtoolkit --base HEAD          # only what is not committed yet
```

```text
FAIL: 2 over the limit, 3 accepted by the base, in 4 changed files.
Limits: cognitive 15, cyclomatic 10, function-lines 50, parameters 5, nesting 4, file-lines 500
player.gd:36 _process: cognitive 19 (was 12), nesting 5 (was 3)
player.gd:80 dash: cyclomatic 12
```

- `(was 12)` is the score in the base. `dash` has none because it is new.
- `accepted by the base` counts what was already over a limit and did not get worse.
- Your files count as they are on disk: committed, staged, unstaged and untracked.
- They are compared with the last commit that your branch and REF have in common, so later commits on
  `main` do not count as your changes.
- Unchanged files are not analyzed. Paths, limits, excludes and `--all` work as usual.
- It needs the `git` command and only reads the repository. If git cannot make the comparison, the tool
  ends with an error (exit code `2`) and never with `PASS`.

In GitHub Actions, fetch the whole history. In a pull request, `main` is only known as `origin/main`:

```yaml
- uses: actions/checkout@v7
  with:
    fetch-depth: 0
- run: gdtoolkit --base origin/main
```

This is for pull requests. On a push to `main`, the base is the pushed commit itself, so the check always
passes. Use `gdtoolkit --base ${{ github.event.before }}` there, or a [baseline](#baseline).

Limitations:

- Functions are matched by file and name. One that you rename or move to another file counts as new.
- A moved file is recognized if you did not edit it, or if you moved it with `git mv` and most of it
  stayed the same. After a plain `mv` and an edit, everything in it counts as new until you `git add` it.
- Everything in a copy of a file counts as new. A moved file is a copy, too, if there is a file at its
  old path again.
- Files of a submodule always count as new when you check the repository around it.
- If the old version of a file has a syntax error, its scores may be wrong. Once you fix the error, old
  code can look new or worse. The file then gets a `WARNING`, and `PASS` becomes `INCOMPLETE`.
- A shallow or partial clone can lack the old versions. Nothing is downloaded; the tool ends with an
  error. Fetch the whole history, or clone without `--filter`.
- Only code is compared, not settings: nothing reports that a limit in `gdtoolkit.toml` was raised.

**`--base` or a baseline?** Use `--base` if the project is in git: there is no file to create and keep up
to date. But once a violation is merged into `main`, it is part of the base and accepted from then on.
Use a [baseline](#baseline) if the project is not in git, or if CI should check the whole project and
accept only the violations you recorded. The two cannot be combined.

## Baseline

To record the violations of an existing project and fail only on files and functions that are new or
got worse:

```bash
gdtoolkit --write-baseline complexity.json .   # run once and commit the file
gdtoolkit --baseline complexity.json .         # run in CI
```

- A recorded function passes as long as it does not exceed its recorded score. The normal limits
  apply to all others.
- Functions are matched by file and name, not by line number. A function whose name or file changes
  counts as new.
- Paths are stored relative to the folder of the baseline file; keep it in the root of your project.
- For a metric that is added after recording, the normal limit applies.
- If the file already exists, `--write-baseline` only makes it stricter: it lowers scores that went
  down and removes functions that were fixed and files that were deleted. It adds no violations and
  raises no scores; if there are any, it prints their number and exits with `1`.
- Records of files that were not checked or have syntax errors stay as they are.
- To reset the baseline on purpose, delete the file and create it again.

## Feature flags

Settings are read through [OpenFeature](https://openfeature.dev). The default provider is the
environment; to use flagd, OFREP or another one, change the provider in `src/flags.rs`.
Command-line options win over flags, and flags win over `gdtoolkit.toml`.

| Flag | Environment variable | Default |
|---|---|---|
| `cognitive-threshold` | `GDTOOLKIT_COGNITIVE_THRESHOLD` | `15` |
| `cyclomatic-threshold` | `GDTOOLKIT_CYCLOMATIC_THRESHOLD` | `10` |
| `function-lines-threshold` | `GDTOOLKIT_FUNCTION_LINES_THRESHOLD` | `50` |
| `parameters-threshold` | `GDTOOLKIT_PARAMETERS_THRESHOLD` | `5` |
| `nesting-threshold` | `GDTOOLKIT_NESTING_THRESHOLD` | `4` |
| `file-lines-threshold` | `GDTOOLKIT_FILE_LINES_THRESHOLD` | `500` |
| `shader-analysis` | `GDTOOLKIT_SHADER_ANALYSIS` | `true` |

## Scoring

| Construct | Cognitive | Cyclomatic |
|---|---|---|
| `if`, loop, ternary | 1 + nesting | 1 |
| `elif` / `else if` | 1 | 1 |
| `else` | 1 | 0 |
| `match` / `switch` | 1 + nesting | 0 |
| `match` / `switch` arm (except `_`, `var x`, `default`) | 0 | 1 |
| `when` guard | 0 | 1 |
| `and` / `or` | 1 for each run of the same operator | 1 for each operator |
| Direct recursion | 1 per function | 0 |
| Lambda | only raises the nesting | 0 |

The cognitive rules follow the SonarSource definition, adapted to GDScript for `match`, `when` and
lambdas. Lambdas count toward the function they are in. Indirect recursion and shader `#if` blocks
are not counted.

A file with a mistake (such as a missing `:`) or with syntax that the grammar does not know (such as
`$%Node`) gets a `WARNING` with the line, because its scores may be wrong. The verdict is then
`INCOMPLETE` instead of `PASS`. The exit code stays `0`, because the tool cannot tell whether the code
is valid.

## Development

```bash
cargo run --release -- path/to/project
cargo test
cargo clippy --all-targets
```

The limits for the code of this project are in `clippy.toml`.

## About

- **Version:** 0.1.0
- **Company:** OREBRON
- **Author:** Ozan Yıldız
