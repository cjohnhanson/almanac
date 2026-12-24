# almanac

almanac manages libraries of agent skills. A skill is a folder containing
instructions in `SKILL.md`. Keep your own skills beside reviewed copies
from Git repositories, then let an agent read the skills it needs.

## Highlights

- Review a staged skill before installing it.
- Record Git revisions and content hashes; check copies for drift.
- Combine libraries and retrieve skills through the CLI or MCP.

## Installation

The command is `almanac`. The registry package is `lmnc`, or `@cjohnhanson/lmnc` on npm.

| Package manager | Package | Command |
| --- | --- | --- |
| [Homebrew](https://brew.sh) | [cjohnhanson/tap/almanac](https://github.com/cjohnhanson/homebrew-tap) | `brew install cjohnhanson/tap/almanac` |
| [Cargo](https://doc.rust-lang.org/cargo/) | [lmnc](https://crates.io/crates/lmnc) | `cargo install --locked lmnc` |
| [uv](https://docs.astral.sh/uv/) | [lmnc](https://pypi.org/project/lmnc/) | `uv tool install lmnc` |
| [npm](https://www.npmjs.com) | [@cjohnhanson/lmnc](https://www.npmjs.com/package/@cjohnhanson/lmnc) | `npm install -g @cjohnhanson/lmnc` |

[Release archives](https://github.com/cjohnhanson/almanac/releases) contain
macOS or Linux binaries, man pages, the README, and the licence.
Linux binaries are static; Windows builds are unavailable.

On Debian or Ubuntu, download the `.deb` from that page, then install it:

```sh
sudo dpkg -i lmnc_*_amd64.deb
```

Without installation, substitute `uvx lmnc` or `npx @cjohnhanson/lmnc` for `almanac` below.

## Example

In a directory without `almanac.yml`, initialize a library:

```console
$ almanac init
initialized almanac.yml (library: skills)

```

Create `skills/writing/SKILL.md`:

```markdown {filename="skills/writing/SKILL.md"}
---
name: writing
description: Write a commit message.
---

Write the subject line in the imperative mood.
```

```console
$ almanac list
writing                        Write a commit message. [file]

```

To have an agent use a skill, follow [Use your first skill](docs/getting-started.md).

## Documentation

- [Write a skill](docs/how-to-write-a-skill.md)
- [Review and add a skill](docs/how-to-add-a-skill.md)
- [Update a skill](docs/how-to-update-a-skill.md)
- [Share skills with a team](docs/how-to-share-skills-with-a-team.md)
- [Use skills in every project](docs/how-to-use-skills-in-every-project.md)
- [Serve a library](docs/how-to-serve-a-library.md)
- [Files, output, and messages](docs/reference.md)
- [Command reference](docs/cli-reference.md)
- [What is almanac?](docs/what-is-almanac.md)

`almanac docs` lists the bundled pages; `almanac docs TOPIC` reads one.

## Contributing

Building requires Rust 1.89 or newer and a C compiler for `aws-lc-sys`.

Clone with `git clone https://github.com/cjohnhanson/almanac`, then run `cd almanac`.
Build with `cargo build --release` and check the binary with `./target/release/almanac --version`.
Run the page test with `cargo test --test docs`.

The page test runs console examples and checks generated CLI help.
After changing commands, refresh their help with `SNAPSHOTS=overwrite cargo test --test docs`.

## License

MIT.
