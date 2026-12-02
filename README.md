# almanac

almanac curates agent skills. A skill is a directory that contains a
`SKILL.md` file. The file holds YAML frontmatter with a name and a
one-line description, then a body of instructions. `almanac list` shows
the available skills. `almanac show <name>` prints the full content of
one skill. An agent sees what it can do without reading every SKILL.md
first.

## Install

The command is `almanac`, whichever package you install.

**[Archives of precompiled binaries are available for macOS and
Linux.](https://github.com/cjohnhanson/almanac/releases)** The Linux
binaries are static executables. Each archive holds the binary, its man
pages, the README and the licence. There is no Windows build.

| Package manager | Package | Command |
| --- | --- | --- |
| [Homebrew](https://brew.sh) | [cjohnhanson/tap/almanac](https://github.com/cjohnhanson/homebrew-tap) | `brew install cjohnhanson/tap/almanac` |
| [Cargo](https://doc.rust-lang.org/cargo/) | [lmnc](https://crates.io/crates/lmnc) | `cargo install --locked lmnc` |
| [uv](https://docs.astral.sh/uv/) | [lmnc](https://pypi.org/project/lmnc/) | `uv tool install lmnc` |
| [npm](https://www.npmjs.com) | [@cjohnhanson/lmnc](https://www.npmjs.com/package/@cjohnhanson/lmnc) | `npm install -g @cjohnhanson/lmnc` |

On Debian or Ubuntu, download the `.deb` from the [releases
page](https://github.com/cjohnhanson/almanac/releases) and install it:

```sh
wget https://github.com/cjohnhanson/almanac/releases/download/v0.2.5/lmnc_0.2.5-1_amd64.deb
sudo dpkg -i lmnc_0.2.5-1_amd64.deb
```

To run it once without installing anything:

```sh
uvx lmnc list
npx @cjohnhanson/lmnc list
```

### Building

almanac is written in Rust, so you need a [Rust
installation](https://www.rust-lang.org/) to compile it. almanac
compiles with Rust 1.88 or newer. A C compiler is needed as well, which
`aws-lc-sys` uses for its cryptography.

To build almanac:

```sh
git clone https://github.com/cjohnhanson/almanac
cd almanac
cargo build --release
./target/release/almanac --version
```

## Usage

`almanac init` makes the working directory a library. Its skills live in
`skills/`:

```console
$ almanac init
initialized almanac.yml (library: skills)

```

```markdown {filename="skills/writing/SKILL.md"}
---
name: writing
description: How to write a commit message.
---

Write the subject line in the imperative mood.
```

`list` prints every skill with its description. `show` prints the skill
directory, then the SKILL.md. `index` prints a JSON index for machines,
and `docs` lists the bundled documentation:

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

$ almanac index
[{"description":"How to write a commit message.","name":"writing","source":{"file":"skills/writing/SKILL.md"}}]

$ almanac docs
  quickstart           Install almanac, create a library with one skill, and inspect it from the terminal.
  cli-reference        Complete command reference for the almanac skill aggregator
  composition          Declaring other libraries, name precedence, and skill requirements.
  curation             The manifest workflow: add, sync, update, drift, and the trust model.
  what-is-almanac      Agent skill aggregation from pluggable sources

```

## How it works

`almanac.yml` governs one library directory. Almanac pins every entry
to a commit and a content hash, and stamps every vendored directory as
managed. `add` trusts a source on first use: it runs a mechanical
red-flag scan, and it needs an explicit `--accept`. `update` shows the
upstream diff and a fresh scan before it re-pins, and `sync --check`
fails when a pinned entry drifts.

```yaml
library: skills
skills:
- name: gaff
  source: github:cjohnhanson/gaff
  path: skills/gaff
  ref: main
  rev: 849b76e2…full sha…
  sha256: sha256-v1:…
```

The index is small enough to inject into agent context. `list` prints
one line per skill. `show` loads the instructions for one skill on
demand. `index --md --max-bytes 4096` prints a markdown skills index
that fits a byte budget. `prime` prints what almanac is and how to
use it, for an agent's context; it depends only on the binary version.

## Sources

- `github:owner/repo` (or bare `owner/repo`): pinned by commit and hash.
- `git:<url>`: any git server over http, https, or git://, or a local
  path. Almanac reads a local repository in place. From a server it
  tries a sha fetch, then the recorded ref, then a full fetch, all
  in-process on gix. No git program runs. An ssh URL is refused,
  because gix would spawn ssh for it.
- `dev:<path>`: a local snapshot of a skill you develop alongside.
  `sync --check` skips it whatever its state. `status` shows its drift,
  and `sync` names the drift and leaves the snapshot as it is. To
  refresh it, run `almanac remove <name>`, then
  `almanac add dev:<path> --accept`.

## Composed libraries

A library can draw on other libraries. Declare them in `stores.yml`,
each under a local alias:

```yaml
format: 2
stores:
  - alias: shared
    path: ../team-skills
  - alias: upstream
    git: https://example.com/org/skills
```

A skill name is the identity, and two libraries can hold the same name.
The nearer library wins: this library first, then each declared library
in declaration order. `list` and `index` give the winner, so the list
shows what an agent loads. `show` first reads the directories on this
machine: this library, each `path:` library, and each `--source`
directory. It reads a `git:` library after them. So when a `git:`
library wins a name that one of those directories also holds, `show`
prints the directory's copy.

A skill that loses a name stays on disk. `almanac check` reports every
shadowed name and the library it came from. It does not read `--source`
directories.

A skill declares the skills it needs:

```yaml
---
name: reviewing
description: My review process.
requires:
  - shared:testing
  - writing
---
```

An entry with no alias names a skill in the same library. `almanac
check` reports an entry that names no skill. An entry whose prefix is
not a declared alias is read as a plain name, and reported the same way.

`almanac store list` shows the libraries and their skill counts.
`almanac store sync` fetches the remote ones into a local cache. Four
commands reach the network: `add`, `update`, `sync`, and `store sync`.
Every other command reads what is already vendored or cached, so an
answer never changes because of a fetch nobody asked for.

## Serving a library

- `almanac serve` speaks MCP on stdin and stdout, for a client that
  starts the process.
- `almanac serve --bind 127.0.0.1:8931` serves over HTTP at
  `http://127.0.0.1:8931/mcp`, for a client that connects.

The server offers the skills extension, readable resources, and tools.
A client cannot be asked which it understands, so the surfaces are
configuration: `--surfaces skills,resources,tools`. The default is
`skills,tools`, because every client can call a tool. A served library
is read-only, and no flag changes that: curating a skill is a decision
a person makes at the command line. It also has no authentication, so
bind it to `127.0.0.1` or put an authenticating proxy in front. `serve`
picks its library as a write does, so it never falls back to the root
library.

Read `almanac docs composition` for the model.

## Documentation

- [Quickstart](docs/quickstart.md): installing almanac, creating a library, writing a skill, and inspecting it with `list` and `show`
- [What is Almanac?](docs/what-is-almanac.md): skill format, sources, design
- [Curation and pinning](docs/curation.md): the manifest workflow and the trust model
- [Composed libraries](docs/composition.md): declaring other libraries, precedence, requirements, and serving
- [CLI reference](docs/cli-reference.md): every command and flag

## Related

Tools that keep their data as plaintext in the repository, where an
agent can read it:

- [tisket](https://github.com/cjohnhanson/tisket): an issue tracker. Markdown issues with YAML frontmatter, in the repository
- [zettel](https://github.com/cjohnhanson/zettel): zettelkasten notes for a repository
- [gaff](https://github.com/cjohnhanson/gaff): a context-lifecycle handler for coding agents
- [missouri](https://github.com/cjohnhanson/missouri): end-to-end tests as directed graphs of filesystem states
- [mdstore](https://github.com/cjohnhanson/mdstore): the frontmattered markdown library almanac indexes skills with

## License

MIT.
