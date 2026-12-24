<!-- metadata
title: What is almanac?
description: Understand skill discovery, revision pins, and which library supplies a name.
type: explanation
-->

# What is almanac?

A skill is a folder with a `SKILL.md` file. Its frontmatter names and
describes the skill; its body gives an agent instructions. A library
groups these folders under an `almanac.yml` manifest.

Almanac manages that collection. It lists skills, retrieves their
instructions, and records the origin of copies installed from upstream
repositories. You can write your own skills in the same library without
adding manifest entries for them.

## Discovery belongs to the agent

Putting a skill in a library does not, by itself, make an agent use it.
Claude Code and Codex discover skills in their documented directories.
A library placed there gives the agent ordinary skill files.
[Use your first skill](getting-started.md) follows that path.

An agent can also retrieve instructions through `almanac show` or an
MCP client. A host can supply `almanac index --md` as context, then let
the agent request a skill by name. Almanac does not decide when that
context is loaded or when the agent follows the instructions.

These routes answer different needs. Native discovery puts the files
where an agent already looks. Retrieval lets an agent read a combined
library without installing each skill in its own discovery directory.

## Vendoring and composition

Vendoring copies a selected skill into your library. The manifest
records its source and content hash, plus its commit for Git sources.
Committing both the manifest and copied files gives a fresh project
clone the same installed skills. The copy does not require upstream
access merely to be read or checked.

Composition declares whole libraries in `stores.yml`. Their skills
remain in their own directories or caches. A Git declaration reads
objects from a bare cache after an explicit `store sync`; it does not
create skill files for native agent discovery.

A fixed Git revision makes a declaration reproducible. Omitting the
revision follows the default branch at synchronization. A fixed outer
library does not fix a nested library whose own declaration follows a
moving branch.

Libraries read their declared dependencies, not the libraries that
depend on them. A personal library can depend on a team library without
exposing its own skills to that team. Shared declarations must use
locations another clone can reach.

## What a pin protects

A Git commit identifies the upstream version. The content hash detects
changes to the installed tree. Together they help reproduce reviewed
content and detect accidental edits or upstream movement.
Changing `rev` by hand does not replace installed files; synchronization
checks the content hash, so it can still report `ok`.

They do not establish that instructions are trustworthy. A malicious
instruction can be pinned as faithfully as a useful one. Someone who
changes both the manifest and its files can replace the content and
its expected hash together.

The scan reports recognizable patterns for review. Its findings do not
block acceptance, and an absence of findings does not certify a skill.
The [scan reference](reference.md#scan-findings) states its scope and known misses.

A `dev:` entry has a snapshot hash but no commit. Changes to the source
folder do not change the installed copy. Its drift state describes that
copy, not whether upstream development has advanced.

Restoration and updating replace installed files. An update preview
shows what upstream supplied at preview time. `update --yes` resolves
upstream again. The [update guide](how-to-update-a-skill.md) installs the
reviewed commit with `remove` and `add --rev`, and covers recovery if
installation fails or you reject the version.

## Which library wins a name

Names identify skills across a composed library. Resolution visits this
library first, then direct declarations in their written order, then
their dependencies breadth first. With declarations `a` and `b`, and
`a` declaring `c`, the order is this library, `a`, `b`, `a/c`.

The first occurrence wins in `list`, `index`, and MCP. The losing copy
remains where it was. `check` reports duplicate names even when the
override was intentional.

CLI `show` has a discrepancy: it searches the local library, declared
`path:` libraries, and `--source` directories before Git-backed libraries.
A local copy can therefore differ from the winner
in the index. Avoid duplicate names when clients must retrieve the same
instructions through both routes.

A `requires:` entry describes a dependency that `check` can verify.
A bare name refers to the skill's own library. A declared alias permits
`alias:name`; an undeclared prefix remains part of a plain name.
These requirements neither install skills nor cause an agent to load
them. See the [file reference](reference.md#skillmd) for their format.
