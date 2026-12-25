# gdtoolkit guide for LLM agents

gdtoolkit measures GDScript (.gd) and Godot shader (.gdshader, .gdshaderinc) code and reports
every function and file over a limit. It only reads code: it never changes or runs it.
Use it to find code that is hard to follow, and to check that your changes keep code simple.

## Commands

    gdtoolkit                      check the current folder
    gdtoolkit --base main          check only what changed since main; best after your own changes
    gdtoolkit player.gd scripts/   check only these files or folders
    gdtoolkit --explain player.gd  the lines that the scores come from
    gdtoolkit --all player.gd      every score, also those within the limits
    gdtoolkit --limit 0            every finding, not only the 50 worst
    gdtoolkit --format json        one JSON document (jsonl: one object per line)

Text is the shortest format. Use JSON only when a program reads the output.
On a large project, pass a path instead of --limit 0 to keep the output small.

## Output

    FAIL: 3 over the limit in 90 files.
    Limits: cognitive 15, cyclomatic 10, function-lines 50, parameters 5, nesting 4, file-lines 500
    player.gd:36 _process: cognitive 84, nesting 5
    enemy.gd:20 attack: cognitive 53 (baseline 52)
    main.gd:1 <file>: file-lines 812

- The first line is the verdict: PASS, FAIL or INCOMPLETE. The Limits line shows the limits in force for this project.
- Findings follow as `path:line function: metric score`, worst first, with only the metrics
  that are over their limit. A score equal to the limit passes.
- `<file>` stands for the whole file.
- `(baseline 52)` means that this function may score up to 52 because it was recorded earlier.
- `(was 12)` appears with --base: the score before the change. A failing function without it counts as new.
- `player.gd:12 WARNING: syntax not understood` means that the scores of that file may be wrong or
  too low. INCOMPLETE means that nothing else is over a limit: do not take it for PASS. Look at that
  line and the one above it for a mistake, such as a missing `:` or `)`. Valid code can cause it
  too, such as `$%Node` or `for x in y: if x: f()` on one line. Do not rewrite valid code only to
  remove the warning; tell the user that the file was not fully measured.
- `player.gd:12 WARNING: syntax of the base version not understood` appears with --base. The mistake
  is in line 12 of the old version, so its scores may be wrong and old code may look new or worse.
  INCOMPLETE can come from this alone. Do not rewrite code that you did not touch; tell the user.

Exit code: 0 no limit exceeded (PASS or INCOMPLETE), 1 over a limit, 2 error (the message is on
stderr).
Exit code 1 is a result, not a crash. It also counts findings that are not shown.

## Explain

`--explain` shows where the points of each finding come from. Use it to decide what to simplify first.

    player.gd:1 attack: cognitive 18, nesting 5
      cognitive:
        2 +1 for
        3 +3 if (nested 1), and
        4 +3 for (nested 2)
        5 +4 if (nested 3)
        6 +6 if (nested 4), or
        8 +1 else
      nesting: 2 for > 3 if > 4 for > 5 if > 6 if

- `4 +3 for (nested 2)`: line 4 costs 3 points, 2 of them because the loop is inside two blocks. Moving
  such code to its own function, or returning early around it, saves the most.
- nesting shows the deepest chain of blocks with their lines.
- cyclomatic only counts each kind, such as `cyclomatic: 6 if, 3 and, 1 for, 1 function`.
- The other metrics are plain counts and have no explanation.
- It shows the 10 worst findings by default, because each takes many lines. Pass a path or `--limit`.
  With --all it shows everything.
- With --base it explains the whole score, not only what your change added.

## Metrics

| Metric | Default limit | Counts | Lower it by |
|---|---|---|---|
| cognitive | 15 | how hard the code is to follow | returning early, extracting functions |
| cyclomatic | 10 | paths through the function | splitting it, replacing branches with a Dictionary |
| function-lines | 50 | lines of code of the function | extracting one step per function |
| parameters | 5 | declared parameters | passing one object or Resource |
| nesting | 4 | deepest block inside blocks | returning early, `continue` in loops |
| file-lines | 500 | lines of code of the file | moving one responsibility to its own script |

Blank lines and comments are not counted, so removing them does not help.

Cognitive: `if`, loops, ternaries and `match`/`switch` cost 1 plus 1 for each block around them.
`elif` and `else` cost 1. A run of the same `and`/`or` costs 1. Direct recursion costs 1.
A lambda costs nothing itself, but the code in it is nested one level deeper.

Cyclomatic: 1, plus 1 for each `if`, `elif`, loop, ternary, `and`, `or`, `when` and `match`/`switch`
arm, except the catch-all arm.

## Example

This scores cognitive 10 and nesting 4:

```gdscript
func hit(target):
	if target:
		if target.alive:
			for shield in target.shields:
				if shield.up:
					return
			target.hp -= 1
```

The same behavior with cognitive 2 and nesting 1:

```gdscript
func hit(target):
	if not target or not target.alive or has_shield(target):
		return
	target.hp -= 1

func has_shield(target):
	return target.shields.any(func(shield): return shield.up)
```

## Workflow

1. After a change, run `gdtoolkit --base main`. Without git, run gdtoolkit on the files you changed.
   For a cleanup, run it on the project to find the worst code.
2. Read the reported function and its callers before you edit it. `--explain` shows its expensive lines.
3. Simplify it without changing its behavior. Work on one function at a time.
4. Run the same command again, then run the project's tests.

Unless the user asked for a cleanup, fix only what your own change made worse or added. Leave older
code alone; you may mention it.

## Rules

- Fix the code, not the measurement. Do not raise a limit, add an exclude, or delete or edit a
  baseline to make the check pass, unless the user asks for it.
- There is no comment that silences a finding. Do not add one.
- Split a function where it has separate steps, and name each part after what it does. Do not cut
  it into parts like `_process_part2` or pack several statements into one line.
- If a function cannot become simpler without getting worse, leave it and tell the user why.

## Base

`--base REF` compares the files on disk, also uncommitted and untracked ones, with the commit where
your branch left REF. It fails only on what is over a limit and is new or got worse.

    FAIL: 1 over the limit, 2 accepted by the base, in 3 changed files.
    Limits: cognitive 15, cyclomatic 10, function-lines 50, parameters 5, nesting 4, file-lines 500
    player.gd:36 _process: cognitive 19 (was 12), nesting 5 (was 3)

- Here your change raised cognitive from 12 to 19. Bring each metric down to its limit, or to the
  old score if that was already over the limit.
- `accepted by the base` counts older violations that did not get worse. Leave them alone.
- REF is any git revision. On main itself, use origin/main for commits that are not pushed,
  or HEAD for uncommitted changes only.
- A function that you renamed or moved to another file counts as new, and so does a copied file.
  If that is all you did to it, tell the user instead of rewriting it.
- Move files with `git mv`. After a plain `mv` and an edit, the whole file counts as new until you
  `git add` it.
- It cannot be combined with --baseline or --write-baseline.
- Exit code 2 means that nothing was compared. The message says what to do.

## Hook

In some projects a hook checks your changes whenever you finish a turn. If it finds something, you are
sent back with a message:

    gdtoolkit: 1 function or file is over a limit and new or worse than before this turn.
    Limits: cognitive 15, cyclomatic 10, function-lines 50, parameters 5, nesting 4, file-lines 500
    player.gd:36 _process: cognitive 19 (was 12)

- `(was 12)` is the score before this turn. A function without it is new.
- If you wrote this code, simplify it now. Then check it yourself with `gdtoolkit player.gd`: the hook
  reports everything only once, also if it is still over the limit.
- If that would make the code worse, leave it and tell the user. Do the same if the change is not yours:
  the user, another agent or a `git pull` can cause the message too.
- Do not install, change or remove the hook (`gdtoolkit hook run` in `.claude/settings.json` and
  `.codex/hooks.json`), unless the user asks for it.

## Baseline

A baseline is a JSON file with the violations that existed when the project started to use
gdtoolkit. If the project has one, check against it in a separate run:

    gdtoolkit --baseline FILE          fails only on what is new or worse
    gdtoolkit --write-baseline FILE    after an improvement, lowers the recorded scores

Writing to an existing baseline never adds a violation or raises a score. Entries are found by
file and function name, so a renamed or moved function counts as new.

## Settings

`gdtoolkit.toml`, in the folder of the first path or the nearest one above it:

```toml
exclude = ["*_generated.gd"]   # patterns as in .gitignore
include-addons = false         # third-party code in addons/ is skipped by default

[limits]
cognitive = 20
```

Options override it for one run: --exclude PATTERN, --include-addons, --max-cognitive N,
--max-cyclomatic N, --max-function-lines N, --max-parameters N, --max-nesting N, --max-file-lines N.
Files in .gitignore and hidden folders are skipped. A path that you pass is always checked.
