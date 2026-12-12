use std::fs;
use std::path::{Path, PathBuf};

const PARTS: &[(&str, &[&str])] = &[("storage", &[]), ("index", &[]), ("git", &[]), ("store", &[]), ("engine", &["storage", "index", "git", "store"])];

fn files(directory: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

fn first_segment(path: &str) -> &str {
    path.trim().split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or("")
}

fn group_items(group: &str) -> Vec<&str> {
    let mut items = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    for (position, character) in group.char_indices() {
        match character {
            '{' => depth += 1,
            '}' if depth == 0 => {
                items.push(&group[start..position]);
                break;
            }
            '}' => depth -= 1,
            ',' if depth == 0 => {
                items.push(&group[start..position]);
                start = position + 1;
            }
            _ => {}
        }
    }
    items
}

fn crate_paths(text: &str) -> Vec<&str> {
    let mut names = Vec::new();
    for (start, _) in text.match_indices("crate::") {
        let rest = &text[start + "crate::".len()..];
        match rest.strip_prefix('{') {
            Some(group) => names.extend(group_items(group).into_iter().map(first_segment)),
            None => names.push(first_segment(rest)),
        }
    }
    names
}

#[test]
fn crate_paths_are_found_in_plain_and_grouped_imports() {
    let text = "use crate::store::Store;\nuse crate::{git::Git, index::{Index, hex}};\nlet x = crate::engine::Engine::open(None);";
    assert_eq!(crate_paths(text), ["store", "git", "index", "engine"]);
}

#[test]
fn each_part_uses_only_the_parts_below_it() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut hits = Vec::new();
    for (part, allowed) in PARTS {
        let mut found = Vec::new();
        files(&source.join(part), &mut found);
        assert!(!found.is_empty(), "no sources for {part}");
        for path in &found {
            let text = fs::read_to_string(path).unwrap();
            for name in crate_paths(&text) {
                let is_other_part = PARTS.iter().any(|(other, _)| *other == name && other != part);
                if is_other_part && !allowed.contains(&name) {
                    hits.push(format!("{}: uses {name}", path.strip_prefix(&source).unwrap().display()));
                }
            }
        }
    }
    assert!(hits.is_empty(), "a part uses a part above it or beside it:\n{}", hits.join("\n"));
}
