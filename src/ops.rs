//! Manifest operations: init, add, sync, update, list, remove, index-md.
//!
//! `add` trusts a source on first use. It shows the red-flag report and
//! the staged tree, and nothing lands without `--accept`. Almanac then
//! pins the content, and every later change arrives through an `update`
//! that shows a diff first.

use std::path::{Path, PathBuf};

use crate::error::Error;
use crate::flags;
use crate::hash::hash_tree;
use crate::manifest::{Entry, Manifest, ManifestError, ORIGIN_STAMP};
use crate::skill;
use crate::source::SkillSource;
use crate::vendor::{self, Located, VendorError};

impl From<ManifestError> for Error {
    fn from(e: ManifestError) -> Self {
        Self::General(e.to_string())
    }
}
impl From<VendorError> for Error {
    fn from(e: VendorError) -> Self {
        Self::General(e.to_string())
    }
}

/// Take the library's write lock on the directory that holds the
/// manifest. add, update and remove each hold it from the manifest
/// load to the save, so a parallel run cannot save over an entry it
/// never loaded. sync, which saves no manifest, holds it while it
/// writes the skill directories. The operating system frees it when the
/// guard drops or the process exits.
fn lock(dir: &Path) -> Result<mdstore::confined::StoreLock, Error> {
    mdstore::confined::StoreDir::open(dir)
        .and_then(|store| store.lock())
        .map_err(|e| Error::General(e.to_string()))
}

pub fn init(dir: &Path, library: &str) -> Result<(), Error> {
    if dir.join(crate::manifest::MANIFEST_NAME).exists() {
        return Err(Error::General("almanac.yml already exists".into()));
    }
    std::fs::create_dir_all(dir.join(library)).map_err(|e| Error::General(e.to_string()))?;
    Manifest::new(library).save(dir)?;
    println!("initialized almanac.yml (library: {library})");
    Ok(())
}

pub struct AddOpts {
    pub name: Option<String>,
    pub path: Option<String>,
    pub r#ref: Option<String>,
    pub rev: Option<String>,
    pub accept: bool,
}

/// Say where the unaccepted content is, and what to do with it.
///
/// A git source was copied into a staging directory almanac owns, so
/// removing it is the way to discard it. A dev source was read in
/// place from a directory the user owns, and nothing was staged.
/// Telling them to remove that path would tell them to delete the
/// skill they are adding.
fn report_not_accepted(shown: &Path, staged: bool) {
    if staged {
        println!(
            "staged only; inspect {} and run again with --accept",
            shown.display()
        );
        println!("remove {} to discard it", shown.display());
    } else {
        println!(
            "read in place from {}; nothing was staged. Run again with --accept.",
            shown.display()
        );
    }
}

/// The path a user should inspect for a staged-but-unaccepted skill.
///
/// A git source lives in a temp directory that drops when add returns,
/// so the tree is copied to a persistent `.almanac-staged/<name>/`
/// directory and that path is returned. A dev source is already a stable
/// directory the user owns, so its own path is returned.
fn staged_inspect_path(
    dir: &Path,
    name: &str,
    skill_src: &Path,
    is_temp: bool,
) -> Result<PathBuf, Error> {
    if !is_temp {
        return Ok(skill_src.to_path_buf());
    }
    let staged = dir.join(".almanac-staged").join(name);
    std::fs::remove_dir_all(&staged).ok();
    if let Some(parent) = staged.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    vendor::copy_tree(skill_src, &staged)?;
    Ok(staged)
}

pub fn add(dir: &Path, source: &str, opts: &AddOpts) -> Result<(), Error> {
    let _lock = lock(dir)?;
    let mut manifest = Manifest::load(dir)?;

    // Stage the skill tree.
    let (tmp_dir, skill_src, resolved_source, rev, r#ref): (
        Option<vendor::tempdir::TempDirHandle>,
        PathBuf,
        String,
        Option<String>,
        Option<String>,
    ) = match vendor::locate(source)? {
        Located::Dev { dir: src_dir } => {
            let abs = if src_dir.is_absolute() {
                src_dir.clone()
            } else {
                dir.join(&src_dir)
            };
            if !abs.is_dir() {
                return Err(Error::General(format!(
                    "dev source {} not found",
                    abs.display()
                )));
            }
            (None, abs, format!("dev:{}", src_dir.display()), None, None)
        }
        Located::Git { url } => {
            let (rev, branch) = match &opts.rev {
                Some(r) => (r.clone(), opts.r#ref.clone().unwrap_or_default()),
                None => vendor::resolve_remote(&url, opts.r#ref.as_deref())?,
            };
            let (tmp, how) = vendor::fetch_rev(&url, &rev, opts.r#ref.as_deref())?;
            eprintln!("fetched {rev} via {how}");
            let sub = opts.path.clone().unwrap_or_default();
            let skill_src = if sub.is_empty() {
                tmp.path.clone()
            } else {
                tmp.path.join(&sub)
            };
            if !skill_src.join("SKILL.md").is_file() {
                return Err(Error::General(format!(
                    "no SKILL.md at {} (use --path to name the skill directory)",
                    skill_src.display()
                )));
            }
            let canonical = if source.contains(':') {
                source.to_string()
            } else {
                format!("github:{source}")
            };
            let r#ref = if branch.is_empty() {
                opts.r#ref.clone()
            } else {
                Some(branch)
            };
            (Some(tmp), skill_src, canonical, Some(rev), r#ref)
        }
    };

    // Agents read the frontmatter name, so it is authoritative. The
    // manifest name must match it. Almanac refuses a mismatch here
    // instead of warning about it forever.
    let fm_name = skill_md_name(&skill_src)?;
    // The name becomes a directory under the library, and a published
    // skill supplies it. A name that is a path chose which directory
    // almanac would delete and then write into.
    if !mdstore::is_plain_stem(&fm_name) {
        return Err(Error::General(format!(
            "SKILL.md declares the name `{fm_name}`, which is not a plain name; \
             a skill name may not hold a path separator"
        )));
    }
    let name = opts.name.clone().unwrap_or_else(|| fm_name.clone());
    if name != fm_name {
        return Err(Error::General(format!(
            "manifest name `{name}` does not match SKILL.md name `{fm_name}`"
        )));
    }
    if manifest.entry(&name).is_some() {
        return Err(Error::General(format!(
            "`{name}` already in the manifest (use `almanac update {name}`)"
        )));
    }

    refuse_unmanaged_destination(&manifest.library_dir(dir)?.join(&name))?;

    // Hash the tree before anything is copied. hash_tree refuses a
    // symlink that leaves the skill, so an escaping link stops the add
    // rather than being staged first and refused afterwards.
    crate::hash::hash_tree(&skill_src)
        .map_err(|e| Error::General(format!("cannot hash {name}: {e}")))?;

    // Red-flag report before anything lands.
    let flags = flags::scan(&skill_src);
    print_flags(&name, &flags);

    if !opts.accept {
        let shown = staged_inspect_path(dir, &name, &skill_src, tmp_dir.is_some())?;
        report_not_accepted(&shown, tmp_dir.is_some());
        return Err(Error::General("not accepted".into()));
    }

    let entry_proto = Entry {
        name: name.clone(),
        source: resolved_source,
        path: opts.path.clone(),
        r#ref,
        rev,
        sha256: String::new(),
    };
    let library = manifest.library_dir(dir)?;
    let hash = vendor::vendor(&skill_src, &library, &entry_proto)?;
    manifest.upsert(Entry {
        sha256: hash,
        ..entry_proto
    });
    manifest.save(dir)?;
    println!("added {name}");
    Ok(())
}

/// Refuse an add whose destination already holds something.
///
/// `add` runs only for a name that is not in the manifest, so anything
/// already at its directory is not almanac's: a handwritten skill, or
/// the source itself when the add names a path inside the library.
/// Vendoring removes the destination before it copies, so either one
/// would be lost.
fn refuse_unmanaged_destination(destination: &Path) -> Result<(), Error> {
    if std::fs::symlink_metadata(destination).is_ok() {
        return Err(Error::General(format!(
            "can't add the skill: '{}' already exists and isn't managed by almanac. Move or rename it and run `almanac add` again.",
            destination.display()
        )));
    }
    Ok(())
}

pub fn sync(dir: &Path, check: bool) -> Result<(), Error> {
    let _lock = lock(dir)?;
    let manifest = Manifest::load(dir)?;
    let library = manifest.library_dir(dir)?;
    let mut failures = 0;

    for entry in &manifest.skills {
        let vendored = library.join(&entry.name);
        let state = if vendored.is_dir() {
            match hash_tree(&vendored) {
                Ok(h) if h == entry.sha256 => "clean",
                Ok(_) => "drifted",
                Err(_) => "unreadable",
            }
        } else {
            "missing"
        };

        if check {
            if entry.is_dev() {
                println!(
                    "skip  {} (dev snapshot; outside the check contract)",
                    entry.name
                );
            } else if state == "clean" {
                println!("ok    {}", entry.name);
            } else {
                println!("FAIL  {} ({state})", entry.name);
                failures += 1;
            }
            continue;
        }

        // Write the entry to disk.
        if state == "clean" {
            println!("ok    {}", entry.name);
        } else if entry.is_dev() {
            println!(
                "skip  {} (dev snapshot {state}; add it again from its source to refresh)",
                entry.name
            );
        } else {
            let url = source_url(&entry.source)?;
            let rev = entry
                .rev
                .as_deref()
                .ok_or_else(|| Error::General(format!("{}: git source without rev", entry.name)))?;
            let (tmp, how) = vendor::fetch_rev(&url, rev, entry.r#ref.as_deref())?;
            let sub = entry.path.clone().unwrap_or_default();
            let src = if sub.is_empty() {
                tmp.path.clone()
            } else {
                tmp.path.join(&sub)
            };
            // Verify the fetched content against the pin BEFORE it
            // touches the library. vendor removes the existing directory,
            // so writing first would destroy the good content when a pin
            // no longer matches upstream.
            let fetched = hash_tree(&src).map_err(|e| Error::General(e.to_string()))?;
            if fetched == entry.sha256 {
                vendor::vendor(&src, &library, entry)?;
                println!("synced {} (via {how})", entry.name);
            } else {
                println!(
                    "FAIL  {} (fetched content does not match the pinned hash; library left as is)",
                    entry.name
                );
                failures += 1;
            }
        }
    }

    if failures > 0 {
        Err(Error::General(format!(
            "{failures} entr{} failed",
            if failures == 1 { "y" } else { "ies" }
        )))
    } else {
        Ok(())
    }
}

pub fn update(dir: &Path, names: &[String], yes: bool) -> Result<(), Error> {
    let _lock = lock(dir)?;
    let mut manifest = Manifest::load(dir)?;
    let library = manifest.library_dir(dir)?;
    let selected: Vec<Entry> = manifest
        .skills
        .iter()
        .filter(|e| names.is_empty() || names.contains(&e.name))
        .cloned()
        .collect();
    if selected.is_empty() {
        return Err(Error::General("no matching entries".into()));
    }

    for entry in selected {
        if entry.is_dev() {
            println!(
                "skip  {} (dev snapshot; add it again to refresh)",
                entry.name
            );
            continue;
        }
        let url = source_url(&entry.source)?;
        let (new_rev, r#ref) = vendor::resolve_remote(&url, entry.r#ref.as_deref())?;
        if Some(&new_rev) == entry.rev.as_ref() {
            println!("up-to-date {}", entry.name);
            continue;
        }
        let (tmp, _how) = vendor::fetch_rev(&url, &new_rev, Some(&r#ref))?;
        let sub = entry.path.clone().unwrap_or_default();
        let new_src = if sub.is_empty() {
            tmp.path.clone()
        } else {
            tmp.path.join(&sub)
        };

        println!(
            "== {} {} -> {new_rev}",
            entry.name,
            entry.rev.as_deref().unwrap_or("?")
        );
        let flags = flags::scan(&new_src);
        print_flags(&entry.name, &flags);
        show_diff(&library.join(&entry.name), &new_src);

        if yes {
            let updated = Entry {
                rev: Some(new_rev),
                r#ref: Some(r#ref),
                ..entry.clone()
            };
            let hash = vendor::vendor(&new_src, &library, &updated)?;
            manifest.upsert(Entry {
                sha256: hash,
                ..updated
            });
            manifest.save(dir)?;
            println!("updated {}", entry.name);
        } else {
            println!("not applied; run again with --yes to accept");
        }
    }
    Ok(())
}

pub fn remove(dir: &Path, name: &str) -> Result<(), Error> {
    let _lock = lock(dir)?;
    let mut manifest = Manifest::load(dir)?;
    if manifest.entry(name).is_none() {
        return Err(Error::General(format!("`{name}` is not in the manifest")));
    }
    let vendored = manifest.library_dir(dir)?.join(name);
    if vendored.exists() {
        if !vendor::is_managed(&vendored) {
            return Err(Error::General(format!(
                "{} has no {ORIGIN_STAMP} stamp; almanac does not delete an unmanaged directory",
                vendored.display()
            )));
        }
        std::fs::remove_dir_all(&vendored).map_err(|e| Error::General(e.to_string()))?;
    }
    manifest.skills.retain(|e| e.name != name);
    manifest.save(dir)?;
    println!("removed {name}");
    Ok(())
}

pub fn list(dir: &Path) -> Result<(), Error> {
    let manifest = Manifest::load(dir)?;
    let library = manifest.library_dir(dir)?;
    for entry in &manifest.skills {
        let vendored = library.join(&entry.name);
        let state = if vendored.is_dir() {
            match hash_tree(&vendored) {
                Ok(h) if h == entry.sha256 => "clean",
                Ok(_) => "drifted",
                // A tree the hash refuses has not drifted. It holds
                // something that cannot be part of a skill, and sync
                // already says so. `drifted` here would name a library
                // that has not moved.
                Err(_) => "unreadable",
            }
        } else {
            "missing"
        };
        let rev = entry
            .rev
            .as_deref()
            .map_or_else(|| "-".to_string(), |r| r.chars().take(9).collect());
        println!(
            "{:<28} {:<9} {:<8} {}",
            entry.name, rev, state, entry.source
        );
    }
    // Unmanaged neighbors: almanac lists them and never touches them.
    if let Ok(entries) = std::fs::read_dir(&library) {
        let mut unmanaged: Vec<String> = entries
            .filter_map(Result::ok)
            .filter(|e| e.path().is_dir())
            .filter(|e| !vendor::is_managed(&e.path()))
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| manifest.entry(n).is_none())
            .collect();
        unmanaged.sort();
        for name in unmanaged {
            println!("{name:<28} {:<9} {:<8} unmanaged", "-", "-");
        }
    }
    Ok(())
}

/// Markdown skills index for context injection, as a gaff prime section.
///
/// The output degrades in steps under the byte budget: full lines while
/// they fit, then name-only lines, then a truncation note. A cut list
/// always carries that note.
pub fn index_md(dir: &Path, max_bytes: usize) -> Result<String, Error> {
    let manifest = Manifest::load(dir)?;
    let library = manifest.library_dir(dir)?;
    let entries = skill::index(
        dir,
        &[SkillSource::Path {
            path: library.to_string_lossy().into_owned(),
        }],
    );
    Ok(format_index_md(&entries, max_bytes, false))
}

/// The markdown index over explicit path sources. This needs no
/// manifest, so a plain skill directory can feed a gaff section.
#[must_use]
pub fn index_md_sources(dir: &Path, sources: &[SkillSource], max_bytes: usize) -> String {
    format_index_md(&skill::index(dir, sources), max_bytes, false)
}

/// The markdown index text.
///
/// `home` is true when the index came from the
/// root library through `--home`. The header's load hint then carries
/// `--home` too: the index is read in a cwd that may hold its own
/// almanac.yml, and a plain `almanac show` there resolves that library
/// instead.
#[must_use]
pub fn format_index_md(entries: &[skill::SkillEntry], max_bytes: usize, home: bool) -> String {
    let show = if home {
        "almanac show --home"
    } else {
        "almanac show"
    };
    let mut out = format!("Available skills (show with `{show} <name>`):\n");
    let mut omitted = 0usize;
    for e in entries {
        let full = format!("- **{}** — {}\n", e.name, e.description);
        let short = format!("- {}\n", e.name);
        let note_room = 40; // room kept for the truncation note
        if out.len() + full.len() + note_room <= max_bytes {
            out.push_str(&full);
        } else if out.len() + short.len() + note_room <= max_bytes {
            out.push_str(&short);
        } else {
            omitted += 1;
        }
    }
    if omitted > 0 {
        use std::fmt::Write as _;
        let _ = writeln!(out, "…and {omitted} more (truncated)");
    }
    out
}

fn source_url(source: &str) -> Result<String, Error> {
    match vendor::locate(source)? {
        Located::Git { url } => Ok(url),
        Located::Dev { .. } => Err(Error::General("dev source has no URL".into())),
    }
}

fn skill_md_name(skill_src: &Path) -> Result<String, Error> {
    // A dev source is a directory somebody names on the command line.
    // Its SKILL.md must be a regular file: opening a pipe to read it
    // blocks until a writer arrives, and none is coming.
    let path = skill_src.join("SKILL.md");
    if !std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
        return Err(Error::General(format!(
            "no regular SKILL.md in {}",
            skill_src.display()
        )));
    }
    let md = std::fs::read_to_string(&path)
        .map_err(|_| Error::General(format!("no SKILL.md in {}", skill_src.display())))?;
    md.lines()
        .skip(1)
        .take_while(|l| l.trim() != "---")
        .find_map(|l| l.strip_prefix("name:"))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .ok_or_else(|| Error::General("SKILL.md frontmatter has no name".into()))
}

fn print_flags(name: &str, flags: &[flags::Flag]) {
    if flags.is_empty() {
        println!("red-flag scan: {name}: clean");
    } else {
        println!("red-flag scan: {name}: {} finding(s)", flags.len());
        for f in flags {
            println!("  ! {}: {}", f.path, f.what);
        }
    }
}

/// Print a stat line per changed file, then a unified diff of the two
/// trees. Binary files show as changed with no hunk. Files that differ
/// only in a subdirectory still list by their path under the tree.
fn show_diff(old: &Path, new: &Path) {
    let mut paths: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    collect_files(old, old, &mut paths);
    collect_files(new, new, &mut paths);
    let mut diffs: Vec<(String, String, usize, usize)> = Vec::new();
    for rel in paths {
        let a = read_for_diff(&old.join(&rel));
        let b = read_for_diff(&new.join(&rel));
        if a == b {
            continue;
        }
        let (Ok(a), Ok(b)) = (std::str::from_utf8(&a), std::str::from_utf8(&b)) else {
            diffs.push((rel, String::new(), 0, 0));
            continue;
        };
        let diff = similar::TextDiff::from_lines(a, b);
        let mut added = 0;
        let mut removed = 0;
        for change in diff.iter_all_changes() {
            match change.tag() {
                similar::ChangeTag::Insert => added += 1,
                similar::ChangeTag::Delete => removed += 1,
                similar::ChangeTag::Equal => {}
            }
        }
        let text = diff
            .unified_diff()
            .context_radius(3)
            .header(&format!("a/{rel}"), &format!("b/{rel}"))
            .to_string();
        diffs.push((rel, text, added, removed));
    }
    for (rel, _, added, removed) in &diffs {
        println!(" {rel} | +{added} -{removed}");
    }
    if !diffs.is_empty() {
        println!(" {} file(s) changed", diffs.len());
    }
    for (rel, text, _, _) in &diffs {
        if text.is_empty() {
            println!("Binary files a/{rel} and b/{rel} differ");
        } else {
            print!("{text}");
        }
    }
}

/// The files under `root`, relative. Symlinks are listed as themselves
/// and never followed: an upstream tree is untrusted until `hash_tree`
/// has checked it, and a link out of the tree must not be read. Names
/// on the deny list (the origin stamp, .git, editor droppings) are
/// skipped, as vendoring skips them.
fn collect_files(root: &Path, dir: &Path, out: &mut std::collections::BTreeSet<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(crate::hash::denied)
        {
            continue;
        }
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            if let Ok(rel) = path.strip_prefix(root) {
                out.insert(rel.to_string_lossy().into_owned());
            }
        } else if meta.is_dir() {
            collect_files(root, &path, out);
        } else if let Ok(rel) = path.strip_prefix(root) {
            out.insert(rel.to_string_lossy().into_owned());
        }
    }
}

/// A file's bytes for the diff: a symlink diffs as its target text,
/// never as what it points at.
fn read_for_diff(path: &Path) -> Vec<u8> {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => std::fs::read_link(path)
            .map(|t| format!("-> {}\n", t.display()).into_bytes())
            .unwrap_or_default(),
        Ok(m) if m.is_file() => std::fs::read(path).unwrap_or_default(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod add_destination_tests {
    use super::*;

    const HANDWRITTEN: &str = "---\nname: beta\ndescription: mine\n---\n\nMY OWN SKILL\n";

    fn library(tag: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("almanac-add-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        init(&base, "skills").unwrap();
        std::fs::create_dir_all(base.join("skills/beta")).unwrap();
        std::fs::write(base.join("skills/beta/SKILL.md"), HANDWRITTEN).unwrap();
        std::fs::write(base.join("skills/beta/reference.md"), "notes\n").unwrap();
        base
    }

    fn accept() -> AddOpts {
        AddOpts {
            name: None,
            path: None,
            r#ref: None,
            rev: None,
            accept: true,
        }
    }

    #[test]
    fn add_refuses_an_unmanaged_skill_at_the_destination() {
        let base = library("unmanaged");
        let up = base.join("up/beta");
        std::fs::create_dir_all(&up).unwrap();
        std::fs::write(
            up.join("SKILL.md"),
            "---\nname: beta\ndescription: d\n---\n\nupstream\n",
        )
        .unwrap();

        assert!(add(&base, "dev:up/beta", &accept()).is_err());
        assert_eq!(
            std::fs::read_to_string(base.join("skills/beta/SKILL.md")).unwrap(),
            HANDWRITTEN
        );
        assert!(base.join("skills/beta/reference.md").is_file());
        assert!(Manifest::load(&base).unwrap().entry("beta").is_none());
    }

    #[test]
    fn add_refuses_a_skill_from_its_own_library_path() {
        let base = library("self");

        assert!(add(&base, "dev:skills/beta", &accept()).is_err());
        assert_eq!(
            std::fs::read_to_string(base.join("skills/beta/SKILL.md")).unwrap(),
            HANDWRITTEN
        );
        assert!(base.join("skills/beta/reference.md").is_file());
    }
}

#[cfg(test)]
mod parallel_write_tests {
    use super::*;

    /// Two writers add skills to one library at once, as two processes
    /// would. Without one lock around each load-change-save of the
    /// manifest, a save based on a stale load drops the other writer's
    /// entry.
    #[test]
    fn parallel_adds_lose_no_entry() {
        let base = std::env::temp_dir().join(format!("almanac-parallel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        init(&base, "skills").unwrap();
        for w in 0..2 {
            for i in 0..15 {
                let up = base.join(format!("up/s{w}x{i}"));
                std::fs::create_dir_all(&up).unwrap();
                std::fs::write(
                    up.join("SKILL.md"),
                    format!("---\nname: s{w}x{i}\ndescription: d\n---\n\nbody\n"),
                )
                .unwrap();
            }
        }

        let writers: Vec<_> = (0..2)
            .map(|w| {
                let base = base.clone();
                std::thread::spawn(move || {
                    for i in 0..15 {
                        let opts = AddOpts {
                            name: None,
                            path: None,
                            r#ref: None,
                            rev: None,
                            accept: true,
                        };
                        add(&base, &format!("dev:up/s{w}x{i}"), &opts).unwrap();
                    }
                })
            })
            .collect();
        for w in writers {
            w.join().unwrap();
        }

        assert_eq!(Manifest::load(&base).unwrap().skills.len(), 30);
        let _ = std::fs::remove_dir_all(&base);
    }

    /// One writer removes 15 skills while another adds 15. The manifest
    /// must end with exactly the 15 added.
    #[test]
    fn parallel_removes_and_adds_keep_the_manifest_whole() {
        let base = std::env::temp_dir().join(format!("almanac-parallel-rm-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        init(&base, "skills").unwrap();
        let opts = || AddOpts {
            name: None,
            path: None,
            r#ref: None,
            rev: None,
            accept: true,
        };
        for kind in ["old", "new"] {
            for i in 0..15 {
                let up = base.join(format!("up/{kind}{i}"));
                std::fs::create_dir_all(&up).unwrap();
                std::fs::write(
                    up.join("SKILL.md"),
                    format!("---\nname: {kind}{i}\ndescription: d\n---\n\nbody\n"),
                )
                .unwrap();
            }
        }
        for i in 0..15 {
            add(&base, &format!("dev:up/old{i}"), &opts()).unwrap();
        }

        let (b1, b2) = (base.clone(), base.clone());
        let remover = std::thread::spawn(move || {
            for i in 0..15 {
                remove(&b1, &format!("old{i}")).unwrap();
            }
        });
        let adder = std::thread::spawn(move || {
            for i in 0..15 {
                add(&b2, &format!("dev:up/new{i}"), &opts()).unwrap();
            }
        });
        remover.join().unwrap();
        adder.join().unwrap();

        let mut names: Vec<String> = Manifest::load(&base)
            .unwrap()
            .skills
            .into_iter()
            .map(|e| e.name)
            .collect();
        names.sort();
        let mut want: Vec<String> = (0..15).map(|i| format!("new{i}")).collect();
        want.sort();
        assert_eq!(names, want);
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Commit version `v` of one skill to `repo`, through gix.
    fn commit_version(repo: &gix::Repository, v: u32) {
        let text = format!("---\nname: remote-tips\ndescription: d\n---\n\nVersion {v}.\n");
        crate::vendor::tests::commit(repo, &[("skill/SKILL.md", &text, false)], &format!("v{v}"));
    }

    /// update beside add: update loads the manifest, fetches, then
    /// saves, so an add inside that window must survive the save.
    #[test]
    fn parallel_updates_and_adds_lose_no_entry() {
        let base = std::env::temp_dir().join(format!("almanac-upd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let lib = base.join("lib");
        let up = base.join("upstream");
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::create_dir_all(&up).unwrap();
        init(&lib, "skills").unwrap();
        let upstream = gix::init(&up).unwrap();
        commit_version(&upstream, 0);
        let opts = |path: Option<String>| AddOpts {
            name: None,
            path,
            r#ref: None,
            rev: None,
            accept: true,
        };
        add(
            &lib,
            &format!("git:file://{}", up.display()),
            &opts(Some("skill".into())),
        )
        .unwrap();
        for i in 0..40 {
            let d = lib.join(format!("up/d{i}"));
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(
                d.join("SKILL.md"),
                format!("---\nname: d{i}\ndescription: d\n---\n\nbody\n"),
            )
            .unwrap();
        }
        drop(upstream);
        let (l1, l2) = (lib.clone(), lib.clone());
        let updater = std::thread::spawn(move || {
            let upstream = gix::open(&up).unwrap();
            for v in 1..11 {
                commit_version(&upstream, v);
                update(&l1, &["remote-tips".to_string()], true).unwrap();
            }
        });
        let adder = std::thread::spawn(move || {
            for i in 0..40 {
                add(&l2, &format!("dev:up/d{i}"), &opts(None)).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        });
        updater.join().unwrap();
        adder.join().unwrap();
        let n = Manifest::load(&lib).unwrap().skills.len();
        let _ = std::fs::remove_dir_all(&base);
        assert_eq!(n, 41, "the git skill and 40 dev skills");
    }
}
