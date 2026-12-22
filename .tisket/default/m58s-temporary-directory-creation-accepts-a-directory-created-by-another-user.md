---
title: temporary directory creation accepts a directory created by another user
status: todo
priority: '2'
assignee: null
due_date: null
labels:
- bug
- security
depends_on: []
created: 2026-12-22T19:51:40Z
updated: 2026-12-22T19:51:40Z
---

Almanac's fetch and resolve paths accept an existing directory at a predictable temporary path. On a system with a shared temporary directory, such as `/tmp` on Linux, another local user can create that directory first and have almanac use it. Cleanup then calls `remove_dir_all` on the same path.

## Cause

At `94e314f`, `tempdir::create` (src/vendor.rs:452) joins `std::env::temp_dir()` with `{tag}-{pid}-{counter}` and calls `std::fs::create_dir_all`. That call succeeds when the directory already exists, so creation does not establish that almanac owns the directory.

The fetch and resolve callers are at src/vendor.rs:207, 221 and 276, with the tags `almanac-fetch`, `almanac-fetch-objects` and `almanac-resolve`. `TempDirHandle` calls `remove_dir_all` on the path when dropped.

## Reproduction

In an isolated test, create a directory at the path that `tempdir::create` will request, then call the function with the matching tag, process ID and counter. The function accepts the existing directory instead of refusing it. Dropping the returned handle calls `remove_dir_all` on that path.

## Decision

This issue waits for the maintainer to decide whether to make `tempfile` a normal dependency or keep the existing function and make it refuse an existing directory.

Cargo.toml already lists `tempfile = "3.26.0"` as a dev-dependency. It creates directories with unpredictable names and fails on an existing one.

## Acceptance

- A failing test first: a directory created before temporary directory allocation is neither accepted for use nor removed by cleanup.
- Apply the maintainer's chosen approach to all fetch and resolve callers.
- Verify that a newly allocated directory remains usable for the operation and that cleanup removes only the directory allocated by that operation.
