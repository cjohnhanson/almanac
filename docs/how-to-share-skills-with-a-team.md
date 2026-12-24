<!-- metadata
title: Share skills with a team
description: Commit reviewed skills so project clones and CI use the same files.
type: how-to
-->

# Share skills with a team

You need almanac, a Git project, and a skill commit reviewed through [Review and install a skill](how-to-add-a-skill.md).
Use `.claude/skills` for Claude Code or `.agents/skills` for Codex; these examples use Claude Code.
Start at the project root. If `almanac.yml` exists, skip initialization.
If your library is in `skills`, follow [Move an existing library](#move-an-existing-library).
If the reviewed skill is already installed, continue with the checks in step 2.
For libraries read through `show` or MCP instead of native agent discovery, see [library declarations](reference.md#storesyml).

## 1. Vendor the reviewed skill

```console
$ almanac init --library .claude/skills
initialized almanac.yml (library: .claude/skills)

```

Use your reviewed source, path, full commit, and branch in this command:

```console
$ almanac add git:../upstream --path skills/writing --rev 8c2a240f7c38782fe67fee883fded73966c1211d --ref main --accept
fetched 8c2a240f7c38782fe67fee883fded73966c1211d via local-read
red-flag scan: writing: clean
added writing

```

This example uses an existing sibling clone.
For team updates, use a reachable source address: `git:` followed by the public repository's HTTPS URL.
Fresh clones can verify committed files without fetching that source.

## 2. Commit the library

Compare the manifest revision with the reviewed commit, then verify its files:

```console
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

$ git add almanac.yml .claude/skills/writing

$ git commit -q -m "Add the reviewed writing skill"

```

Commit the entire skill directory, including `.almanac-origin` and supporting files.
A different `rev` is not the reviewed version, even if `sync --check` passes.

## 3. Verify a fresh clone and CI

Choose an unused destination for the clone:

```console
$ git clone -q . ../project-check

$ almanac --root ../project-check sync --check
ok    writing

```

After checkout, add a CI step that runs `uvx lmnc sync --check` from the project root.
This requires uv and runs the check without a separate almanac installation.
Let its exit code fail the job.
Drift prints `FAIL  writing (drifted)` and exit 1; missing files print `FAIL  writing (missing)`.
`skip` identifies a `dev:` entry, which this check does not verify.

Open the fresh clone in the team's agent and invoke the installed skill by name.
For this example, ask `/writing Add CSV export` in Claude Code and check for an imperative commit subject.
For Codex, select `writing` through `/skills` or `$` and make the same request.
An unavailable skill means native discovery failed; a passing CI check proves file integrity, not agent discovery.

## Move an existing library

This example uses `existing-project`, with a committed `writing` skill in `skills`.
Run these commands from its parent directory.
Do not overwrite existing folders with the same name in `.claude/skills`.
Resolve any name conflicts before moving; repeat the move for each skill folder.

```console
$ mkdir -p existing-project/.claude/skills

$ git -C existing-project mv skills/writing .claude/skills/writing

```

In `existing-project/almanac.yml`, change only `library` to `.claude/skills`.
Keep your existing `skills` entries; this example's edited file is:

```yaml {filename="existing-project/almanac.yml"}
library: .claude/skills
skills:
- name: writing
  source: git:../upstream
  path: skills/writing
  ref: main
  rev: 8c2a240f7c38782fe67fee883fded73966c1211d
  sha256: sha256-v1:1b768d649363e68bcc4b337a2d047e5a2bcc1217297a14e5dcf2b5062254b68b
```

Check that the pinned files still match and the skills appear, then commit:

```console
$ almanac --root existing-project sync --check
ok    writing

$ almanac --root existing-project list
writing                        How to write a commit message. [file]

$ git -C existing-project add almanac.yml

$ git -C existing-project commit -q -m "Move skills into Claude Code's project folder"

```
