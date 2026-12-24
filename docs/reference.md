<!-- metadata
title: Files, output, and messages
description: Look up library selection, file fields, states, scan findings, and MCP responses.
type: reference
-->

# Files, output, and messages

For command syntax and options, see the [command reference](cli-reference.md).

## Library selection

Without an explicit selection, almanac finds the nearest `almanac.yml` at or above the working directory.
The marker must be a regular file; the walk stops at a directory the invoking user does not own.

| Selection | Behavior |
| --- | --- |
| `--root DIR` | Uses that directory literally, without a walk or fallback. |
| `--home` | Uses the configured root library, including from another library. |
| No nearby library | Reads fall back to the configured root; writes require `--home`. Without a root, reads fail. |
| Reads | `list`, `show`, `index`, `status`, `check`, `store list`. |
| Writes | `add`, `sync` including `--check`, `update`, `remove`, `store sync`. Read-only `serve` uses the same selection rule. |
| No library resolution | `init`, `prime`, `docs`, `store root`. These refuse `--home`. |
| `--source DIR` | Repeatable for `list`, `show`, `index`; disables walking and fallback. Reads from explicit `--root` or the working directory, then additional sources. |

Reads announce an ancestor library or root fallback on stderr. Writes announce targets outside the working directory, except explicit `--root` selections.
Relative `--source` paths use the selected directory; `check` does not inspect these extra sources.
Relative Git sources resolve from the process working directory; run `add`, `update`, and restoring `sync` beside `almanac.yml`.

## almanac.yml

| Field | Type | Requirement and meaning |
| --- | --- | --- |
| `library` | string | Required directory inside the manifest directory; `init` defaults to `skills`. |
| `skills` | entry list | Defaults to `[]`; records vendored skills, not hand-written neighbors. |
| `skills[].name` | string | Required; names the managed directory and must match frontmatter when added. |
| `skills[].source` | string | Required source address. |
| `skills[].path` | string | Optional skill subdirectory within a Git repository; omitted means its root. |
| `skills[].ref` | string | Optional branch or tag; `update` resolves it again. Without one, it resolves the default branch. |
| `skills[].rev` | string | Git revision; absent for `dev:`. Use a full commit when specifying `--rev`. |
| `skills[].sha256` | string | Required `sha256-v1:` tree hash. |

Editing `rev` alone leaves installed files unchanged; `sync` and `sync --check` can still report `ok` because they compare only hashes.

Unknown manifest keys are ignored, so a misspelled `skills` key can hide managed entries from `status`.
The `.almanac-origin` stamp identifies a managed directory and is excluded from its hash.
`remove` refuses a directory without that stamp or a name absent from the manifest.

| Source | Meaning |
| --- | --- |
| `github:cjohnhanson/gaff` | Public GitHub repository; bare `cjohnhanson/gaff` is equivalent. |
| `git:URL` | Git over HTTPS, HTTP, or `git://`; prefer HTTPS for network sources. |
| `git:../upstream` | Local repository, read in place; its path must exist when content needs fetching. |
| `dev:../local-skills/writing` | Copied snapshot; relative to the selected library root, without a commit pin. |

SSH sources are refused.
For a pinned fetch, almanac tries the commit, recorded ref, then a full fetch, in-process without running Git.
`add`, `update`, restoring `sync`, and `store sync` can fetch; other commands read existing content.
`sync --check` needs no source access.

Private HTTPS fetching reads credential-store files, not interactive prompts, Git credential helpers, the macOS keychain, or a `gh` login.
It reads plaintext credentials from `~/.git-credentials`, `~/.config/git/credentials`, or `$XDG_CONFIG_HOME/git/credentials`.
Do not put credentials in source URLs: almanac records the URL in the manifest.
A separately authenticated Git clone can supply a local source; its path is not portable to teammates.

Revision expressions such as `HEAD~1` remain unresolved in the manifest.
Preserve local files before installing a specific reviewed update.
Use `remove NAME`, then `add SOURCE --path DIR --rev FULL_COMMIT --ref BRANCH --accept`.

## stores.yml

Declarations are written by hand beside `almanac.yml`.

| Field | Type | Default or constraint |
| --- | --- | --- |
| `format` | integer | Use `2`; absent means format 1. Newer formats are refused. |
| `name` | string | Optional display name, not identity. |
| `shared` | boolean | Defaults to `false`; `true` makes `check` report declarations other clones cannot follow. |
| `stores` | declaration list | Defaults to `[]`; order controls precedence within a depth. |
| `stores[].alias` | string | Required local name for the declared library. |
| `stores[].path` | string | Local directory; relative to the declaring library. |
| `stores[].git` | string | Git URL or local repository; read through a bare cache. |
| `stores[].rev` | string | Git revision; omitted follows the default branch at synchronization. A full commit fixes the version. |
| `stores[].blob` | string | HTTP(S) object prefix with `index.txt` listing relative file paths; read through a cache. |

A declaration selects one of `path`, `git`, or `blob`; `rev` applies to Git.
Native `s3://` and `gs://` blob transports are unsupported.
For a shared Git declaration, use a network URL; `check` rejects absolute local paths and paths outside the repository.
The same portability requirement applies to nested declarations read from remote libraries.

This local example assumes `../upstream` contains a library with `skills/writing` at the specified commit:

```yaml {filename="stores.yml"}
format: 2
stores:
  - alias: team
    git: ../upstream
    rev: 8c2a240f7c38782fe67fee883fded73966c1211d
```

```console
$ almanac check
? 1
3 problem(s):
  library 'team' is not available
  'library': skipped team: [PARENT]/upstream is not in the cache; run store sync
  'stores.yml': store 'team' unavailable: [PARENT]/upstream is not in the cache; run store sync

$ almanac store sync
team  synced

$ almanac check
no problems found

$ almanac show writing
---
name: writing
description: How to write a commit message.
---

Write the subject line in the imperative mood.

```

`list` silently omits unavailable libraries.
`store list` follows precedence order and shows unavailability, skill counts, and cache age when available.
Git declarations at different revisions share one bare cache per URL. Pin nested Git declarations too for reproducible composition.
These skills remain in Git objects; they are not native agent skill folders.

## User configuration

`almanac store root PATH` records the root library; replacing a different setting requires `--force`.
The file is `~/.config/almanac/config.yml`, using the account's real home, independent of `HOME` and XDG variables.

| Field | Type | Default or constraint |
| --- | --- | --- |
| `format` | integer | Defaults to `1`; values above `1` are refused. |
| `root_store` | path or null | Defaults to unset; requires an absolute path after leading `~` expansion. |

Unknown user-config fields are errors.

## SKILL.md

The [Agent Skills specification](https://agentskills.io/specification) defines the standard fields.

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | string | Required by the specification; 1–64 lowercase letters, digits, or hyphens; matches its folder; no leading, trailing, or doubled hyphens. |
| `description` | string | Required by the specification; 1–1024 characters explaining the skill and when to use it. |
| `license` | string | Optional licence name or reference. |
| `compatibility` | string | Optional environment requirements, 1 to 500 characters. |
| `metadata` | string map | Optional additional metadata. |
| `allowed-tools` | string | Optional space-separated tool names; experimental in the specification. Almanac flags this behavior-controlling field. |
| `requires` | string list | Almanac extension, default `[]`; checked by `check`, without loading or installing dependencies. |

The body contains instructions. Optional `scripts/`, `references/`, and `assets/` hold supporting files.
Almanac preserves extra frontmatter but does not enforce the full specification.
Without frontmatter, a skill is omitted and `check` reports it; a missing name falls back to the folder name during listing.
`add` requires a name; quoted names currently produce incorrectly quoted folder names.
Symlinked skill directories are skipped by almanac's local scan.

## Output and states

`index` returns this complete JSON shape; empty results are `[]`:

```json
[{"description":"How to write a commit message.","name":"writing","source":{"file":"skills/writing/SKILL.md"}}]
```

For a Git library, `source.file` is a repository-relative label, not a local readable path.
Local `show` starts with an absolute base directory and appends available reference filenames.
`show writing/references/example.md` reads one reference. Git-backed `show` has no base-directory line.
`show ALIAS:NAME` cannot select a shadowed skill.

`index --md --max-bytes N` drops descriptions, then entries, to reduce output.
Its header and truncation note can exceed a small limit.
The built-in `prime` text is at most 700 bytes and depends only on the binary version.
Callers decide when to load it. Regenerate a supplied index after synchronization changes the library.

| State or output | Meaning |
| --- | --- |
| `clean` | Installed tree matches the manifest hash, not a safety verdict. |
| `drifted` | Installed tree differs from the hash. |
| `missing` | Installed directory is absent. |
| `unreadable` | Installed tree cannot be hashed. |
| `unmanaged` | Unstamped neighboring directory; `status` prints `-` for pin and state. |
| `status` columns | Name, nine-character commit prefix, state, source; `dev:` has `-` for its commit. |
| `skip` | `sync --check` excludes `dev:` entries, even when drifted. |
| `staged only` | Git skill awaits acceptance outside the library; exit 1. |

Changes in a `dev:` source do not register as drift of its installed copy.
`sync` reports a changed snapshot and leaves it untouched; `update` skips it.
For unexpected instructions, `check` identifies duplicate providers.

| Command or message | Exit | Meaning or action |
| --- | --- | --- |
| `sync --check`: `ok    NAME` | 0 | Pinned copy matches. |
| `sync --check`: `FAIL  NAME (drifted)` | 1 | Preserve edits before `sync` restores the pin. Missing and unreadable entries also fail. |
| `update`: `not applied; run again with --yes to accept` | 0 | Preview only; acceptance resolves upstream again. |
| `update`: `no matching entries` | 1 | No requested name matches; unknown names beside a known name are ignored. |
| `check`: `no problems found` | 0 | No reported composition problems; not an integrity or safety check. |
| `check`: `N problem(s):` | 1 | Missing libraries, dangling requirements, duplicate names, invalid declarations, or unreadable content. Intentional overrides also fail. |
| `check`: `'writing' comes from (this library); also in team` | 1 | Names the winning library and the other providers. |
| `show`: `almanac: skill 'NAME' not found` | 1 | No skill resolved under that name. |
| `init`: `almanac.yml already exists` | 1 | Use the existing manifest. |
| `add`: `no SKILL.md at … (use --path to name the skill directory)` | 1 | Supply the skill subdirectory. |
| `add`: name mismatch, existing entry, unmanaged destination, unknown ref | 1 | Correct the source or use the relevant existing-skill workflow. |
| CLI argument error | 2 | Correct syntax using `--help`. |

## Scan findings

The scan reports findings without blocking `--accept`; `clean` is not a safety statement.

| Finding | Trigger |
| --- | --- |
| Behavior-controlling frontmatter | `allowed-tools`, `disable-model-invocation`, or `context`. |
| Executable bit | A file has an executable permission bit. |
| Payload | Non-Markdown file outside `SKILL.md` and `references/`. |
| Pipe-to-shell | Recognized `curl` and shell-pipe text. |
| Hidden text | Long base64-like text, invisible or bidirectional Unicode, or NUL bytes. |
| Incomplete scan | Symlink, unreadable file or directory, non-regular file, invalid UTF-8, or depth beyond 16. |

Known misses include `wget -qO- URL | sh` and a non-executable Python file inside `references/`.

## MCP

`serve` defaults to standard input/output and surfaces `skills,tools`; `--surfaces skills,resources,tools` also exposes resources.
Select the surfaces your client uses to avoid unnecessary tool definitions in its context.
Enabled tools and resources are advertised as server capabilities.
An unknown surface exits 1.
The server is read-only and has no authentication.
HTTP uses `/mcp` at the `--bind` address; non-loopback binds warn but still listen.
Keep HTTP on loopback unless an authenticating proxy controls access.

| Tool | Arguments | Text content returned |
| --- | --- | --- |
| `almanac_list_skills` | `{}` | JSON array of `name`, `description`, `library`, and `requires`. |
| `almanac_get_skill` | Required string `name`; optional string `file` | Skill text, with local base directory, or the named file's text. |
| `almanac_check` | `{}` | `no problems found` or a JSON array of findings. Findings do not set `isError`. |

Complete result examples, without JSON-RPC envelopes:

```json
{"content":[{"type":"text","text":"[\n  {\n    \"description\": \"How to write a commit message.\",\n    \"library\": \"(this library)\",\n    \"name\": \"writing\",\n    \"requires\": []\n  }\n]"}],"isError":false}
```

```json
{"content":[{"type":"text","text":"no skill named 'absent'"}],"isError":true}
```

```json
[{"subject":"team","detail":"is not available","kind":"unreachable library"}]
```

The last array is the text payload of a check result.
Other finding kinds are `requirement`, `shadowed`, `declaration`, `scan`, and `unreadable file`.

Resources use `skill://NAME/SKILL.md` and `skill://NAME/references/FILE`, plus other published supporting-file paths.
Resource reads return file text without the base-directory prefix.
The skills extension advertises `io.modelcontextprotocol/skills`; `skills/list` returns this shape:

```json
{"skills":[{"uri":"skill://writing/SKILL.md","frontmatter":"name: writing\ndescription: How to write a commit message.","resources":[{"uri":"skill://writing/SKILL.md","digest":"sha256:56bfe16098ef3b16c27a4c6ab8378fd50a1e5f7a786d7970d33357e5a0a681ce"}]}]}
```

`skills/get` takes `{"uri":"skill://writing/SKILL.md"}` and returns the same entry under `skill`:

```json
{"skill":{"uri":"skill://writing/SKILL.md","frontmatter":"name: writing\ndescription: How to write a commit message.","resources":[{"uri":"skill://writing/SKILL.md","digest":"sha256:56bfe16098ef3b16c27a4c6ab8378fd50a1e5f7a786d7970d33357e5a0a681ce"}]}}
```

Each digest covers the resource's file bytes. These per-file digests differ from the manifest's tree hash.
