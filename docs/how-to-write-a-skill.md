<!-- metadata
title: Make your skill available to an agent
description: Put your own instructions in the project folder your agent reads.
type: how-to
-->

# Make your skill available to an agent

You need almanac and a project with Claude Code or Codex.
Use `.claude/skills` for Claude Code or `.agents/skills` for Codex; the commands below use Claude Code.
For both agents, keep a copy in each documented directory.
Choose a new skill name, or edit your own existing skill.
For a vendored skill, change its upstream source and follow [Update a skill](how-to-update-a-skill.md).

## 1. Select the library

Work beside the project's `almanac.yml`.
If `library` names another directory, move its skill folders into the agent's folder without replacing existing names.
After moving the folders, set `library` to the agent folder in `almanac.yml`.
If no manifest exists, initialize it:

```console
$ almanac init --library .claude/skills
initialized almanac.yml (library: .claude/skills)

```

## 2. Write the instructions

Create `.claude/skills/commit-subject/SKILL.md`, using your chosen name in both the folder and frontmatter:

```markdown {filename=".claude/skills/commit-subject/SKILL.md"}
---
name: commit-subject
description: Write a commit subject.
---

Reply with "Subject: " followed by one imperative commit subject for the requested change.
```

Use an unquoted name containing lowercase letters, digits, and single hyphens between words, up to 64 characters.
Describe when the agent should use the skill, then write the instructions it should follow.
Keep supporting documents in `references/` and link them from the instructions.
The [file reference](reference.md#skillmd) covers other fields and supporting folders.

A hand-written skill needs no `add` command. `status` calls it `unmanaged`; this means almanac has no vendored entry for it.

## 3. Check discovery and use

```console
$ almanac list
commit-subject                 Write a commit subject. [file]

$ almanac show commit-subject
Base directory for this skill: [CWD]/.claude/skills/commit-subject

---
name: commit-subject
description: Write a commit subject.
---

Reply with "Subject: " followed by one imperative commit subject for the requested change.

```

Check the name, base directory, and instructions against your file; other skills can also appear.
If absent, `show` prints `almanac: skill 'commit-subject' not found` with exit 1.
An empty `list` prints `No skills configured.`

In Claude Code, enter `/commit-subject Add CSV export`; expect `Subject: Add CSV export`.
If unavailable, run `/reload-skills` and repeat.
In Codex, select the skill through `/skills` or `$`, then request a commit subject.
If unavailable there, restart Codex and check again.
Discovery in almanac alone does not establish that the agent loaded your skill.
