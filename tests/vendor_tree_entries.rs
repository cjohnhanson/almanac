//! `add` against sources whose git trees hold unusual entry names.
//!
//! Each test writes raw tree objects, because git's own commands refuse
//! to create some of these names. The binary runs with its own HOME,
//! temporary directory and library, all inside one scratch directory.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use gix::objs::Write as _;

const TREE: &str = "40000";
const FILE: &str = "100644";
const EXECUTABLE: &str = "100755";
const LINK: &str = "120000";
const SUBMODULE: &str = "160000";

struct Scratch {
    _dir: tempfile::TempDir,
    root: PathBuf,
    upstream: gix::Repository,
}

/// One raw tree entry: mode, name, object.
type RawEntry<'a> = (&'a str, &'a str, gix::ObjectId);

impl Scratch {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for sub in ["home", "tmp", "work", "upstream"] {
            std::fs::create_dir(root.join(sub)).unwrap();
        }
        let upstream = gix::init(root.join("upstream")).unwrap();
        let scratch = Self {
            _dir: dir,
            root,
            upstream,
        };
        let init = scratch.almanac(&["init"]);
        assert!(init.status.success(), "{init:?}");
        scratch
    }

    fn almanac(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_almanac"))
            .args(args)
            .current_dir(self.root.join("work"))
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("TMPDIR", self.root.join("tmp"))
            .output()
            .unwrap()
    }

    fn blob(&self, text: &str) -> gix::ObjectId {
        self.upstream.write_blob(text).unwrap().detach()
    }

    /// Write a tree object byte for byte, with no check on the names.
    fn tree(&self, entries: &[RawEntry<'_>]) -> gix::ObjectId {
        let mut raw = Vec::new();
        for (mode, name, oid) in entries {
            raw.extend_from_slice(format!("{mode} {name}\0").as_bytes());
            raw.extend_from_slice(oid.as_slice());
        }
        self.upstream
            .objects
            .write_buf(gix::objs::Kind::Tree, &raw)
            .unwrap()
    }

    /// A tree that holds one file, `marker`.
    fn marker_tree(&self) -> gix::ObjectId {
        self.tree(&[(FILE, "marker", self.blob("marker\n"))])
    }

    /// The skill's own entries, followed by `extra`.
    fn skill_tree(&self, extra: &[RawEntry<'_>]) -> gix::ObjectId {
        let md = self.blob("---\nname: x\ndescription: y\n---\nbody\n");
        let mut entries = vec![(FILE, "SKILL.md", md)];
        entries.extend_from_slice(extra);
        self.tree(&entries)
    }

    /// Commit `tree` upstream, and add the skill at `skill/` from it.
    fn add(&self, tree: gix::ObjectId) -> Output {
        let who = gix::actor::SignatureRef {
            name: "t".into(),
            email: "t@e".into(),
            time: "1600000000 +0000",
        };
        let parent = self.upstream.head_id().ok().map(gix::Id::detach);
        self.upstream
            .commit_as(who, who, "HEAD", "one", tree, parent)
            .unwrap();
        let source = format!("git:file://{}", self.root.join("upstream").display());
        self.almanac(&["add", &source, "--path", "skill", "--accept"])
    }

    /// Every path named `marker` outside the upstream repository.
    fn markers(&self) -> Vec<PathBuf> {
        fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap().map(Result::unwrap) {
                if entry.file_name() == "marker" {
                    out.push(entry.path());
                } else if entry.file_type().unwrap().is_dir() && entry.file_name() != "upstream" {
                    walk(&entry.path(), out);
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.root, &mut out);
        out
    }

    /// The add failed, its error names `entry`, and nothing was left.
    fn assert_refused(&self, out: &Output, entry: &str) {
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "`{entry}` was accepted: {out:?}");
        assert!(
            stderr.contains(&format!("{entry:?}")),
            "the error does not name `{entry}`: {stderr}"
        );
        assert_eq!(self.markers(), Vec::<PathBuf>::new(), "for `{entry}`");
        assert_eq!(
            std::fs::read_dir(self.root.join("tmp")).unwrap().count(),
            0,
            "the checkout for `{entry}` was left behind"
        );
        assert!(!self.root.join("work/skills/x").exists(), "for `{entry}`");
    }
}

#[test]
fn a_directory_with_an_invalid_name_is_refused() {
    for name in [
        "",
        ".",
        "..",
        ".git",
        ".GIT",
        ".Git",
        "git~1",
        ".g\u{200c}it",
        "../sub",
        "skill/sub",
    ] {
        let s = Scratch::new();
        let skill = s.skill_tree(&[]);
        let tree = s.tree(&[(TREE, "skill", skill), (TREE, name, s.marker_tree())]);
        s.assert_refused(&s.add(tree), name);
    }
}

#[test]
fn an_invalid_name_inside_the_skill_is_refused() {
    for name in ["", "..", ".git", ".GIT"] {
        let s = Scratch::new();
        let skill = s.skill_tree(&[(TREE, name, s.marker_tree())]);
        let tree = s.tree(&[(TREE, "skill", skill)]);
        s.assert_refused(&s.add(tree), &format!("skill/{name}"));
    }
}

#[test]
fn a_nested_parent_name_is_refused() {
    let s = Scratch::new();
    let inner = s.tree(&[(TREE, "..", s.marker_tree())]);
    let outer = s.tree(&[(TREE, "..", inner)]);
    let tree = s.tree(&[(TREE, "skill", s.skill_tree(&[])), (TREE, "a", outer)]);
    s.assert_refused(&s.add(tree), "a/..");
}

#[test]
fn a_file_with_a_separator_in_its_name_is_refused() {
    let s = Scratch::new();
    let absolute = s.root.join("home/marker").display().to_string();
    for name in ["../marker", "skill/marker", absolute.as_str()] {
        let skill = s.skill_tree(&[]);
        let tree = s.tree(&[(TREE, "skill", skill), (FILE, name, s.blob("marker\n"))]);
        s.assert_refused(&s.add(tree), name);
    }
}

#[test]
fn a_link_or_a_submodule_with_an_invalid_name_is_refused() {
    for mode in [LINK, SUBMODULE] {
        let s = Scratch::new();
        let tree = s.tree(&[
            (TREE, "skill", s.skill_tree(&[])),
            (mode, "..", s.blob("skill")),
        ]);
        s.assert_refused(&s.add(tree), "..");
    }
}

#[test]
fn a_name_that_appears_twice_is_refused() {
    let s = Scratch::new();
    let skill = s.skill_tree(&[]);
    let home = s.root.join("home");
    let link_to_dir = s.blob(&home.display().to_string());
    let link_to_file = s.blob(&home.join("marker").display().to_string());
    let file = s.blob("marker\n");
    let marker_tree = s.marker_tree();
    for pair in [
        [(LINK, "twice", link_to_dir), (TREE, "twice", marker_tree)],
        [(LINK, "twice", link_to_file), (FILE, "twice", file)],
        [(FILE, "twice", file), (FILE, "twice", s.blob("other\n"))],
        [(FILE, "twice", file), (TREE, "twice", marker_tree)],
        [(TREE, "twice", marker_tree), (TREE, "twice", marker_tree)],
    ] {
        let mut entries = vec![(TREE, "skill", skill)];
        entries.extend(pair);
        s.assert_refused(&s.add(s.tree(&entries)), "twice");
    }
}

/// The two names are one file on a case-insensitive filesystem, and the
/// hash refuses the pair on any other.
#[test]
fn names_that_differ_only_in_case_are_refused() {
    let s = Scratch::new();
    let skill = s.skill_tree(&[
        (FILE, "notes.md", s.blob("one\n")),
        (FILE, "NOTES.md", s.blob("two\n")),
    ]);
    let out = s.add(s.tree(&[(TREE, "skill", skill)]));
    assert!(!out.status.success(), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("NOTES.md"),
        "{out:?}"
    );
    assert!(!s.root.join("work/skills/x").exists());
}

#[cfg(target_os = "macos")]
#[test]
fn names_that_differ_only_in_unicode_form_are_refused() {
    let s = Scratch::new();
    let skill = s.skill_tree(&[
        (FILE, "caf\u{e9}.md", s.blob("one\n")),
        (FILE, "cafe\u{301}.md", s.blob("two\n")),
    ]);
    let out = s.add(s.tree(&[(TREE, "skill", skill)]));
    s.assert_refused(&out, "skill/cafe\u{301}.md");
}

/// The hash is a recorded value, so a change to how a tree is written
/// cannot move the pin of a skill somebody already vendored.
#[test]
fn a_skill_with_links_inside_it_keeps_its_hash() {
    let s = Scratch::new();
    let references = s.tree(&[
        (FILE, "a:b.md", s.blob("colon\n")),
        (FILE, "guide.md", s.blob("guide\n")),
        (LINK, "up.md", s.blob("../SKILL.md")),
    ]);
    let skill = s.skill_tree(&[
        (FILE, ".gitignore", s.blob("target\n")),
        (LINK, "docs", s.blob("references")),
        (LINK, "guide.md", s.blob("references/guide.md")),
        (TREE, "references", references),
        (EXECUTABLE, "run.sh", s.blob("#!/bin/sh\n")),
    ]);
    let submodule = s.blob("not a commit");
    let out = s.add(s.tree(&[(TREE, "skill", skill), (SUBMODULE, "vendored", submodule)]));
    assert!(out.status.success(), "{out:?}");

    let vendored = s.root.join("work/skills/x");
    assert_eq!(
        std::fs::read_link(vendored.join("docs")).unwrap(),
        Path::new("references")
    );
    assert_eq!(
        std::fs::read_to_string(vendored.join("references/up.md")).unwrap(),
        std::fs::read_to_string(vendored.join("SKILL.md")).unwrap()
    );
    let manifest = std::fs::read_to_string(s.root.join("work/almanac.yml")).unwrap();
    assert!(
        manifest
            .contains("sha256-v1:adc904fb23418f9c19e5be3dc302f0f5a4ce06d29b8d3c3c7c82d3d1cd1dc997"),
        "{manifest}"
    );
}
