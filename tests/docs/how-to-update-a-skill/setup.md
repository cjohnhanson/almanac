```markdown {filename="upstream/skills/writing/SKILL.md"}
---
name: writing
description: How to write a commit message.
---

Write the subject line in the imperative mood.
```

```console
$ mv upstream ..

$ git -C ../upstream init -q -b main

$ git -C ../upstream add skills/writing/SKILL.md

$ git -C ../upstream commit -q -m "Add the writing skill"

```
```text {filename="project.txt"}
Existing project file.
```

```markdown {filename="local-skills/notes/SKILL.md"}
---
name: notes
description: Write project notes.
---

Record the decision and its reason.
```

```console
$ mv local-skills ..

$ almanac init --library .claude/skills
initialized almanac.yml (library: .claude/skills)

$ almanac add git:../upstream --path skills/writing --accept
fetched 8c2a240f7c38782fe67fee883fded73966c1211d via local-read
red-flag scan: writing: clean
added writing

$ almanac add dev:../local-skills/notes --accept
red-flag scan: notes: clean
added notes

$ git init -q -b main

$ git add project.txt almanac.yml .claude/skills

$ git commit -q -m "Record the installed library"

```

```markdown {filename="SKILL.md"}
---
name: writing
description: How to write a commit message.
---

Write the subject line in the imperative mood. Keep it under 50
characters.
```

```console
$ mv SKILL.md ../upstream/skills/writing/SKILL.md

$ git -C ../upstream add skills/writing/SKILL.md

$ git -C ../upstream commit -q -m "Limit the subject line"

```
