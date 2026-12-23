<!-- metadata
title: "Quickstart"
description: "Install almanac, create a library with one skill, and inspect it from the terminal."
type: tutorial
-->

# Quickstart

almanac curates agent skills. Each skill has a one-line description and a body of instructions. An agent lists the skills to see what it can do without reading the full content of each one.

## Install

Install almanac with one of these commands:

```sh
brew install cjohnhanson/tap/almanac
cargo install --locked lmnc
uv tool install lmnc
npm install -g @cjohnhanson/lmnc
```

The command is `almanac`, whichever package you install. See [other install routes](../README.md#install) in the README.

Verify the installation:

```console
$ almanac --version
almanac 0.2.5

```

## Create a library

Start in an empty directory:

```sh
mkdir my-skills
cd my-skills
```

Make the directory a library:

```console
$ almanac init
initialized almanac.yml (library: skills)

```

`almanac init` creates `almanac.yml`. The library's skills live in `skills/`.

## Write a skill

A skill is a directory that contains a `SKILL.md` file. The file holds YAML frontmatter with a name and a one-line description, then a body of instructions.

Create `skills/writing/SKILL.md`:

```markdown {filename="skills/writing/SKILL.md"}
---
name: writing
description: How to write a commit message.
---

Write the subject line in the imperative mood.
```

## List and show the skill

Run `almanac list` and `almanac show`:

```console
$ almanac list
writing                        How to write a commit message. [file]

$ almanac show writing
Base directory for this skill: [CWD]/skills/writing

---
name: writing
description: How to write a commit message.
---

Write the subject line in the imperative mood.

```

`almanac list` prints each skill with its description. `almanac show` prints the skill directory, then the `SKILL.md`.

## Print context for an agent

Run `almanac prime` to print what almanac is and how to use it for an agent's context:

```console
$ almanac prime
# almanac
Almanac curates agent skills and indexes them for agents to read
A skill is a directory with a SKILL.md: frontmatter with a name and a one-line description, then a body of instructions. A library is a directory with almanac.yml, found upward from the cwd or named by --root. With none, reads use the root library, writes need --home. Each entry is pinned to a commit and a hash. stores.yml may declare other libraries; the nearer wins a name collision.
Commands:
  almanac list
  almanac show <name>
  almanac index [--md] [--max-bytes <n>]
  almanac status
  almanac store list
More: almanac --help; almanac docs

```

## Next steps

- [Curation and pinning](curation.md): the manifest workflow and the trust model
- [Composed libraries](composition.md): declaring other libraries, name precedence, and skill requirements
- [What is Almanac?](what-is-almanac.md): agent skill aggregation from pluggable sources
- [CLI reference](cli-reference.md): every command and flag

