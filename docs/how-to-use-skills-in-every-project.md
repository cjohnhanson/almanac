<!-- metadata
title: Use skills in every project
description: Keep a personal skill library in the folder your agent reads across projects.
type: how-to
-->

# Use skills in every project

You need almanac and Claude Code or Codex on this machine.
For Claude Code, use `~/.claude/skills`; for Codex, use `$HOME/.agents/skills`.
The commands below start in your home directory and use `.claude`; substitute `.agents` for Codex.
If that directory already has `almanac.yml`, skip initialization.
If its `library` is not `skills`, move its skill folders into `skills` without replacing existing names.
After moving the folders, set that manifest's `library` to `skills`.
Choose a name absent from both your personal library and the projects where you want to use it.
If `commit-subject` exists, substitute your chosen name in the following paths and commands.

## 1. Write the personal skill

```console
$ almanac --root .claude init --library skills
initialized almanac.yml (library: skills)

```

Create `.claude/skills/commit-subject/SKILL.md` under your home directory:

```markdown {filename=".claude/skills/commit-subject/SKILL.md"}
---
name: commit-subject
description: Write a commit subject.
---

Reply with "Subject: " followed by one imperative commit subject for the requested change.
```

## 2. Set almanac's root library

To manage this library from any folder, set it as almanac's root library.
The agent finds personal skills without this setting; skip to step 3 if you do not need it.
If another root is already set, the command refuses to replace it.
Adding `--force` replaces that setting with this library.

```console
$ almanac store root .claude
almanac: note: [CWD]/.claude has no tisket.yml; the other tools will not treat it as their root
almanac: note: [CWD]/.claude has no zettel.yml; the other tools will not treat it as their root
root_store: [CWD]/.claude ([PARENT]/home/.config/almanac/config.yml)

$ almanac --home list
commit-subject                 Write a commit subject. [file]

$ almanac --home show commit-subject
Base directory for this skill: [CWD]/.claude/skills/commit-subject

---
name: commit-subject
description: Write a commit subject.
---

Reply with "Subject: " followed by one imperative commit subject for the requested change.

```

The config path in the line starting with `root_store:` belongs to your account's home directory.
Use `--home` to address this library explicitly from a project with its own manifest.
Writes outside a library require `--home`; setting a root does not make implicit writes use it.

Check that `show` prints the personal skill's directory and intended instructions.
If absent, it prints `almanac: skill 'commit-subject' not found` and exits 1.
An empty library prints `No skills configured.`

## 3. Use it from two projects

Open Claude Code in each of two unrelated projects and enter `/commit-subject Add CSV export`.
Expect `Subject: Add CSV export` from the personal instructions in both projects.
If unavailable, enter `/reload-skills` and repeat.

For Codex, select `commit-subject` through `/skills` or `$` in each project, then make the same request.
Restart Codex if it has not detected the file.
An unavailable skill or a response following another skill's instructions fails this check.
