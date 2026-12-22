---
title: sync discards local edits to vendored skills without showing what it overwrites
status: todo
priority: '2'
assignee: null
due_date: null
labels:
- bug
depends_on: []
created: 2026-12-22T19:51:40Z
updated: 2026-12-22T19:51:40Z
---

`almanac sync` replaces local edits inside a skill vendored from a git source with the pinned content, without showing a diff or naming the edits. The local text is lost even though `almanac status` can report drift for the entry.

## Cause

At `94e314f`, sync restores pinned content for entries from git sources without the protection documented for `dev:` snapshots. docs/curation.md says that `sync` writes every pinned entry back to disk at its pin. docs/cli-reference.md says a `dev:` snapshot that is not clean prints `skip` and is left as it is; that protection does not cover entries from git sources.

## Reproduction

Edit a file inside a skill vendored from a git source. Run `almanac status` to see the entry's drift, then run `almanac sync`. The file returns to its pinned content, and sync neither shows a diff nor names the discarded edit.

## Decision

This issue waits for the maintainer to decide whether sync should show a diff before overwriting, refuse local edits without an explicit flag, or keep overwriting and document that local edits are discarded.

## Acceptance

- Record the chosen behavior for locally edited entries from git sources. If it changes sync, first add a failing test that demonstrates the missing diff or overwrite protection, then verify the chosen behavior.
- docs/curation.md and docs/cli-reference.md describe the same behavior and distinguish entries from git sources from `dev:` snapshots. If overwriting remains unchanged, both documents explicitly say that sync discards local edits.
- Verify that an unclean `dev:` snapshot still prints `skip` and remains unchanged, and that `almanac status` still reports drift for a locally edited entry.
