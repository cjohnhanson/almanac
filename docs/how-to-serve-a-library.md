<!-- metadata
title: Serve a library to an MCP client
description: Connect a client over standard input and verify that it retrieves the intended skill.
type: how-to
-->

# Serve a library to an MCP client

You need almanac, an existing library containing a known skill, and an MCP client that can launch a local command.
The example uses the skill `writing`; substitute a name from your library.
Use the absolute directory containing `almanac.yml`, not the inner skills directory.
For declared Git libraries, complete `almanac store sync` before connecting.

## 1. Check the intended content

From the library directory, read the skill:

```console
$ almanac show writing
Base directory for this skill: [CWD]/skills/writing

---
name: writing
description: How to write a commit message.
---

Write the subject line in the imperative mood.

```

Save the expected instructions for comparison with the client's result.
A missing skill prints `almanac: skill 'writing' not found` and exits 1; fix that before connecting.

## 2. Configure the client

Set the executable to `almanac` and the arguments to `--root`, your absolute library path, and `serve`.
The client launches this command and communicates over standard input and output.

For Claude Code, replace `/absolute/path/to/library` in `claude mcp add library -- almanac --root /absolute/path/to/library serve` to register the server.
Then run `claude mcp list`.

The list identifies configured servers and their connection status.
If `library` is absent or disconnected, correct the executable and library path before requesting a skill.

## 3. Retrieve the skill

In the client, call `almanac_list_skills` with `{}` and confirm that `writing` appears.
Then call `almanac_get_skill` with `{"name":"writing"}`.
Compare the returned directory and instructions with step 1.
If your library declares others, duplicate names can make CLI `show` and MCP return different skills; see [Which library wins a name](what-is-almanac.md#which-library-wins-a-name).
For a declared Git library, compare the instructions; its response has no local base directory.

A missing name returns `no skill named 'writing'` with `isError: true`.
A connection without the expected content does not establish that the client has the intended library.
The [MCP reference](reference.md#mcp) describes supporting-file retrieval and the other server interfaces.
