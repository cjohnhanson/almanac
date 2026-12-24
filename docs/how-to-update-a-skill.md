<!-- metadata
title: Take a newer skill version
description: Review an update, install that commit, and recover if installation fails or you reject the version.
type: how-to
-->

# Take a newer skill version

You need almanac, a vendored skill, and a committed `almanac.yml` recording the version you want to preserve.
Start beside that manifest, with no unrelated manifest edits.
The example updates `writing` from an existing repository at `../upstream`.
Save local skill edits and added files elsewhere before removal; `remove` deletes the whole installed directory without a question.

## 1. Preview the update

```console
$ almanac update writing
== writing 8c2a240f7c38782fe67fee883fded73966c1211d -> bb5d4e7e34c75882d882256a7937bea45a84bf40
red-flag scan: writing: clean
 SKILL.md | +2 -1
 1 file(s) changed
--- a/SKILL.md
+++ b/SKILL.md
@@ -3,4 +3,5 @@
 description: How to write a commit message.
 ---
 
-Write the subject line in the imperative mood.
+Write the subject line in the imperative mood. Keep it under 50
+characters.
not applied; run again with --yes to accept

```

Read the diff and scan; record the full commit after `->`.
If the diff changes `name:`, `add` installs under the new name; use that name for the checks below.
The diff compares upstream with your files on disk, including local edits.
If it deletes the whole skill and reports `unreadable directory`, stop: upstream moved or deleted the skill.
A preview exits 0 without installing anything. `up-to-date writing` means the recorded revision already matches upstream.

## 2. Install the reviewed commit

Read the skill's entry in `almanac.yml` before removing it.
Use its `source`, `path`, and `ref` for `add`; omit `--path` or `--ref` if that field is absent.
This example has no `ref`.
Replace the example revision with the full commit you reviewed.
The skill is unavailable between removal and installation.

```console
$ almanac remove writing
removed writing

$ almanac add git:../upstream --path skills/writing --rev bb5d4e7e34c75882d882256a7937bea45a84bf40 --accept
fetched bb5d4e7e34c75882d882256a7937bea45a84bf40 via local-read
red-flag scan: writing: clean
added writing

```

If `add` fails, follow [Undo the update](#undo-the-update) to restore the missing skill.
`almanac update NAME --yes` installs whatever upstream has at that moment, which can differ from the preview.

## 3. Verify and commit

```console
$ almanac sync --check
skip  notes (dev snapshot; outside the check contract)
ok    writing

$ almanac show writing
Base directory for this skill: [CWD]/.claude/skills/writing

---
name: writing
description: How to write a commit message.
---

Write the subject line in the imperative mood. Keep it under 50
characters.

```

Check that `show` contains the accepted instructions, including the new 50-character limit in this example.
Pinned drift prints `FAIL  writing (drifted)` and exit 1; missing content prints `FAIL  writing (missing)`.
If both checks pass and you accept the version, commit `almanac.yml` and the complete skill directory, including `.almanac-origin`.
Then skip the undo section.

## Undo the update

Before committing, use this section if you reject the version or `add` failed after removal.
Restoration requires the old commit to remain available upstream.
`sync` overwrites local changes and removes files added by the update.
If you installed a changed name, run `almanac remove NEW_NAME` before restoring the manifest, or the new folder remains discoverable.
Restore the committed manifest and synchronize:

```console
$ git restore --staged --worktree almanac.yml

$ almanac sync
synced writing (via local-read)
ok    notes

```

Check the restored files and instructions:

```console
$ almanac sync --check
ok    writing
skip  notes (dev snapshot; outside the check contract)

$ almanac show writing
Base directory for this skill: [CWD]/.claude/skills/writing

---
name: writing
description: How to write a commit message.
---

Write the subject line in the imperative mood.

```

The restored version has no 50-character limit.

## Refresh a `dev:` snapshot

Removal deletes local edits and added files without a question. Save them elsewhere before refreshing the snapshot.
For a `dev:` entry, replace the copy from its source folder:

```console
$ almanac remove notes
removed notes

$ almanac add dev:../local-skills/notes --accept
red-flag scan: notes: clean
added notes

$ almanac show notes
Base directory for this skill: [CWD]/.claude/skills/notes

---
name: notes
description: Write project notes.
---

Record the decision and its reason.

```

Compare `show` with the source folder's instructions; `sync --check` skips `dev:` entries and verifies nothing about them.
