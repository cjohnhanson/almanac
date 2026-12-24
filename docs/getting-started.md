<!-- metadata
title: Use your first skill
description: Write a small skill and use it in Claude Code.
type: tutorial
-->

# Use your first skill

You need [almanac](../README.md#installation), Claude Code, and a project directory where you can create a skill.
Start at the project root. If it already has `almanac.yml`, use [Write a skill](how-to-write-a-skill.md).
If `commit-subject` already exists, choose another name in the following paths and commands.

## 1. Create the library

```console
$ almanac init --library .claude/skills
initialized almanac.yml (library: .claude/skills)

```

This creates `almanac.yml` and the folder Claude Code reads for project skills.
Existing skills in that folder stay in place.

## 2. Write the skill

Create `.claude/skills/commit-subject/SKILL.md`:

```markdown {filename=".claude/skills/commit-subject/SKILL.md"}
---
name: commit-subject
description: Write a commit subject.
---

Reply with "Subject: " followed by one imperative commit subject for the requested change.
```

The description tells the agent when to use the skill. The body tells it what to do.

## 3. Check the file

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

Other skills can appear in the list. Check that `commit-subject` appears and that `show` prints the file you wrote.
A missing skill produces `almanac: skill 'commit-subject' not found` and exit 1.
An empty library prints `No skills configured.`; that is not successful discovery.

## 4. Use it in Claude Code

Start Claude Code from this project:

```sh
claude
```

Enter `/commit-subject Add CSV export`. The expected answer is:

```text
Subject: Add CSV export
```

If the skill is unavailable, enter `/reload-skills`, then repeat the request.
An unavailable slash command means Claude Code has not loaded the skill, even if `almanac list` found it.

Try an ordinary request: `Write a commit subject for this change: add CSV export.`
Claude Code can select the skill from its description without a slash command.
