// SPDX-FileCopyrightText: 2026 Iskaa303
// SPDX-License-Identifier: OSL-3.0

//! Changelog and release notes from Conventional Commits.
//!
//! Uses the `git` binary: libgit2 has no SHA-256 object support, so the libraries built on it
//! cannot read this repository.

use std::{fmt::Write as _, fs, process::Command};

const HEADER: &str = "\
<!-- SPDX-FileCopyrightText: 2026 Iskaa303 -->
<!-- SPDX-License-Identifier: OSL-3.0 -->

# Changelog

Keep a Changelog format, Semantic Versioning from 0.0.1.
";

const GROUPS: &[(&str, &str)] = &[
    ("feat", "Added"),
    ("fix", "Fixed"),
    ("perf", "Performance"),
    ("refactor", "Changed"),
    ("docs", "Documentation"),
    ("build", "Build"),
    ("chore", "Chore"),
    ("revert", "Revert"),
];

struct Entry {
    kind: String,
    scope: Option<String>,
    text: String,
}

pub(crate) fn write(args: &[String]) -> bool {
    let out = value(args, "--out").unwrap_or("CHANGELOG.md");
    let text = match build() {
        Ok(text) => text,
        Err(error) => return fail(&error),
    };
    match fs::write(out, text) {
        Ok(()) => {
            println!("wrote {out}");
            true
        }
        Err(error) => fail(&format!("{out}: {error}")),
    }
}

pub(crate) fn notes(args: &[String]) -> bool {
    let Some(tag) = value(args, "--tag") else {
        return fail("usage: cargo xtask notes --tag <tag>");
    };
    let tags = match tags() {
        Ok(tags) => tags,
        Err(error) => return fail(&error),
    };
    let Some(index) = tags.iter().position(|(name, _)| name == tag) else {
        return fail(&format!("no tag `{tag}`"));
    };
    match commits(&range(&tags, index)) {
        Ok(entries) => {
            print!("{}", render(&entries));
            true
        }
        Err(error) => fail(&error),
    }
}

fn build() -> Result<String, String> {
    let tags = tags()?;
    let mut text = String::from(HEADER);
    let unreleased = match tags.last() {
        Some((tag, _)) => format!("{tag}..HEAD"),
        None => "HEAD".to_owned(),
    };
    write!(
        text,
        "\n## [Unreleased]\n{}",
        render(&commits(&unreleased)?)
    )
    .ok();
    for index in (0..tags.len()).rev() {
        let (tag, date) = &tags[index];
        let version = tag.trim_start_matches('v');
        let body = render(&commits(&range(&tags, index))?);
        write!(text, "\n## [{version}] - {date}\n{body}").ok();
    }
    Ok(text)
}

fn range(tags: &[(String, String)], index: usize) -> String {
    let tag = &tags[index].0;
    match index.checked_sub(1).and_then(|prev| tags.get(prev)) {
        Some((prev, _)) => format!("{prev}..{tag}"),
        None => tag.clone(),
    }
}

fn tags() -> Result<Vec<(String, String)>, String> {
    let names = git(&["tag", "--list", "--sort=creatordate"])?;
    let mut tags = Vec::new();
    for name in names.lines().filter(|line| !line.is_empty()) {
        let date = git(&["log", "-1", "--format=%cs", name])?;
        tags.push((name.to_owned(), date.trim().to_owned()));
    }
    Ok(tags)
}

fn commits(range: &str) -> Result<Vec<Entry>, String> {
    Ok(
        git(&["log", "--reverse", "--no-merges", "--format=%s", range])?
            .lines()
            .filter_map(parse)
            .collect(),
    )
}

fn parse(subject: &str) -> Option<Entry> {
    let (head, text) = subject.split_once(": ")?;
    let head = head.trim_end_matches('!');
    let (kind, scope) = match head.split_once('(') {
        Some((kind, rest)) => (kind, rest.strip_suffix(')')),
        None => (head, None),
    };
    if !GROUPS.iter().any(|(known, _)| *known == kind) || scope == Some("changelog") {
        return None;
    }
    Some(Entry {
        kind: kind.to_owned(),
        scope: scope.map(str::to_owned),
        text: text.trim().to_owned(),
    })
}

fn render(entries: &[Entry]) -> String {
    let mut text = String::new();
    for (kind, heading) in GROUPS {
        let mut items = entries
            .iter()
            .filter(|entry| entry.kind == *kind)
            .peekable();
        if items.peek().is_none() {
            continue;
        }
        write!(text, "\n### {heading}\n\n").ok();
        for entry in items {
            match &entry.scope {
                Some(scope) => writeln!(text, "- {scope}: {}", entry.text).ok(),
                None => writeln!(text, "- {}", entry.text).ok(),
            };
        }
    }
    text
}

fn git(args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .output()
        .map_err(|error| format!("cannot run git: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let index = args.iter().position(|arg| arg == flag)?;
    args.get(index + 1).map(String::as_str)
}

fn fail(message: &str) -> bool {
    eprintln!("{message}");
    false
}

#[cfg(test)]
mod tests {
    use super::{Entry, parse, render};

    fn entry(kind: &str, scope: Option<&str>, text: &str) -> Entry {
        Entry {
            kind: kind.to_owned(),
            scope: scope.map(str::to_owned),
            text: text.to_owned(),
        }
    }

    #[test]
    #[allow(clippy::unwrap_used, reason = "a failed parse is the test failure")]
    fn parses_type_scope_and_break() {
        let parsed = parse("feat(sim)!: add the wheel").unwrap();
        assert_eq!(parsed.kind, "feat");
        assert_eq!(parsed.scope.as_deref(), Some("sim"));
        assert_eq!(parsed.text, "add the wheel");
    }

    #[test]
    fn skips_untyped_and_noise() {
        assert!(parse("random message").is_none());
        assert!(parse("style: format").is_none());
        assert!(parse("chore(changelog): update").is_none());
        assert!(parse("feat add the wheel").is_none());
    }

    #[test]
    fn groups_and_prefixes_scope() {
        let entries = [
            entry("fix", Some("core"), "saturate the membrane"),
            entry("feat", None, "add the wheel"),
        ];
        let text = render(&entries);
        let expected =
            "\n### Added\n\n- add the wheel\n\n### Fixed\n\n- core: saturate the membrane\n";
        assert_eq!(text, expected);
    }
}
