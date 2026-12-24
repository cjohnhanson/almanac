<!-- metadata
title: Review and install a skill
description: Inspect an upstream skill and install the commit you reviewed.
type: how-to
-->

# Review and install a skill

You need almanac, an upstream repository, its branch, and the skill's path within it.
The example uses an existing clone at `../upstream`, branch `main`, with `skills/writing`.
For a public repository, use `git:` before its HTTPS URL, or `github:cjohnhanson/gaff` with path `skills/gaff`.
Use `.claude/skills` for Claude Code or `.agents/skills` for Codex; the example uses Claude Code.
If the name is already installed, use [Update a skill](how-to-update-a-skill.md).
If an unmanaged folder owns the name, choose another skill; `add` refuses to overwrite it.

## 1. Prepare the project

Work beside `almanac.yml`.
If `library` names another directory, move its skill folders into the agent's folder without replacing existing names.
After moving the folders, set `library` to the agent folder in `almanac.yml`.
If it does not exist, initialize it:

```console
$ almanac init --library .claude/skills
initialized almanac.yml (library: .claude/skills)

```

## 2. Stage and read the skill

```console
$ almanac add git:../upstream --path skills/writing --ref main
? 1
fetched 8c2a240f7c38782fe67fee883fded73966c1211d via local-read
red-flag scan: writing: clean
staged only; inspect [CWD]/.almanac-staged/writing and run again with --accept
remove [CWD]/.almanac-staged/writing to discard it
almanac: not accepted

$ cat .almanac-staged/writing/SKILL.md
---
name: writing
description: How to write a commit message.
---

Write the subject line in the imperative mood.

```

Record the full fetched commit. Read the staged `SKILL.md` and every supporting file, including scripts and referenced instructions.
Require an unquoted `name` matching the intended folder before accepting.
The staging directory is outside the agent's skill folder.
Exit 1 here means nothing was installed; `clean` means the scan found no patterns, not that the skill is safe.

## 3. Install that commit

Replace the example revision with the full commit you reviewed; retain the upstream branch in `--ref`.

```console
$ almanac add git:../upstream --path skills/writing --rev 8c2a240f7c38782fe67fee883fded73966c1211d --ref main --accept
fetched 8c2a240f7c38782fe67fee883fded73966c1211d via local-read
red-flag scan: writing: clean
added writing

$ cat almanac.yml
library: .claude/skills
skills:
- name: writing
  source: git:../upstream
  path: skills/writing
  ref: main
  rev: 8c2a240f7c38782fe67fee883fded73966c1211d
  sha256: sha256-v1:1b768d649363e68bcc4b337a2d047e5a2bcc1217297a14e5dcf2b5062254b68b

$ almanac sync --check
ok    writing

```

Confirm the entry's `rev` equals the reviewed commit. A different revision means a different version was installed.
Drift prints `FAIL  writing (drifted)` and exits 1; missing content prints `FAIL  writing (missing)`.
The earlier staging folder remains until you delete it.

## Remove the installed copy

Before removal, save any local changes and added files elsewhere: `remove` deletes the whole vendored folder without a question.

```console
$ almanac remove writing
removed writing

```

This removes the manifest entry and managed folder. A declared library can still supply the same name.
