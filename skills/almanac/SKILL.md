---
name: almanac
description: Curate a library of agent skills with almanac. Vendor skills from git or local paths, detect drift, preview update diffs, and print a skills index. Use when adding, checking, or updating a repository's skills.
---

# almanac

`almanac.yml` names the library and records content hashes and Git commits.
Run commands beside it so relative Git sources resolve correctly.

## Rules

- Fix vendored skills upstream; use `dev:` for local iteration.
- Stage Git skills with `add` without `--accept`. Read the staged
  `SKILL.md`, every supporting file, and the scan report. A clean report
  does not establish safety. Accept only that full fetched commit with
  `--rev`, retaining `--ref` for future updates.
- For updates, run `almanac update NAME`, read the diff and scan, and
  record the full commit after `->`; note any changed `name:` for
  verification and undo. Save local edits and added files
  elsewhere before `remove`; ask the person if you cannot preserve them.
  Read `source`, `path`, and `ref` from the manifest entry, then
  `remove NAME` and `add SOURCE --path DIR --ref REF --rev FULL_COMMIT --accept`.
  Omit absent `path` or `ref` flags. For recovery, read
  `almanac docs how-to-update-a-skill` before removal.
- `update` skips `dev:` entries. Before refreshing one, read its source
  files and save installed local edits and added files elsewhere, or ask
  the person. Then `remove NAME` and `add dev:PATH --accept`.
- Run `almanac sync --check` to verify the library. It exits 1 when a
  pinned entry drifts. It skips `dev:` snapshots.
- Run `almanac status` to see the pin and drift state of every entry.
  It also lists unmanaged neighbor directories, which almanac never
  touches.

## Common calls

    almanac add github:owner/repo --path skills/name --ref main
    # Read .almanac-staged/name/SKILL.md and every supporting file.
    # Replace FULL_COMMIT with the full fetched commit you read.
    almanac add github:owner/repo --path skills/name --ref main --rev FULL_COMMIT --accept
    almanac index --md --max-bytes 4096   # the index, for an agent's context
    almanac show <name>
