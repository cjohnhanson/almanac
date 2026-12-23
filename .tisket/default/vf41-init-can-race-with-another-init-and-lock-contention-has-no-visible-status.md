---
title: init can race with another init, and lock contention has no visible status
status: todo
priority: '3'
assignee: null
due_date: null
labels: []
depends_on: []
created: 2026-12-23T10:50:57Z
updated: 2026-12-23T10:50:57Z
---

These independent follow-ups cover initialization and lock status after the write lock was added. Almanac references are to main at `d15ac8e`; mdstore references are to main at `f88a699`.

## Init checks and saves without the lock

`init` in `src/ops.rs:41` checks for `almanac.yml`, creates the library directory, then saves a manifest. It does not use the lock helper in `src/ops.rs:35`, which protects add, update, and remove. Two initializations can both pass the existence check. Take the same store lock before checking for the manifest and hold it through the save, including when initialization must first create the store directory.

## Lock contention produces no status message

The helper in `src/ops.rs:35` calls `StoreDir::lock()` without printing a status message. The mdstore doc comment at `src/confined.rs:238` states that the call blocks until the lock is free. A command blocked there looks hung. Show a lock status message before it blocks.

## Acceptance

- A concurrent-init test produces one successful initialization and one existing-manifest error, with the first manifest preserved.
- With another process holding the store lock, a command displays a lock status message before that lock is released, then completes after release.
