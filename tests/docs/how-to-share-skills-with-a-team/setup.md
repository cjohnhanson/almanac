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

```console
$ git init -q -b main

$ git add project.txt

$ git commit -q -m "Create project"

```

```console
$ mkdir existing-project

$ git -C existing-project init -q -b main

$ almanac --root existing-project init
initialized almanac.yml (library: skills)

$ almanac --root existing-project add git:../upstream --path skills/writing --rev 8c2a240f7c38782fe67fee883fded73966c1211d --ref main --accept
fetched 8c2a240f7c38782fe67fee883fded73966c1211d via local-read
red-flag scan: writing: clean
added writing

$ git -C existing-project add almanac.yml skills/writing

$ git -C existing-project commit -q -m "Add the existing library"

```
