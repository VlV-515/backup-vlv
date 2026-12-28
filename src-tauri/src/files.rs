//! The files of one section of a backup, to choose only some.

use crate::sections::Id;
use serde::Serialize;
use std::collections::HashSet;

const MOST: usize = 2000;
const MOST_FOUND: usize = 200;

/// The interface knows each path by its position here.
#[derive(Debug, Clone)]
pub struct Listing {
    pub backup: String,
    pub section: Id,
    /// The items of the section, as they are inside the backup.
    roots: Vec<String>,
    /// Without the folder that holds everything. Folders end with `/`.
    paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub index: usize,
    pub name: String,
    /// Where it is, when it was searched.
    pub inside: String,
    pub folder: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Page {
    pub entries: Vec<Entry>,
    /// How many more there are.
    pub more: usize,
}

fn is_inside(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// tar writes `\\` and `\303` for what it does not want to print.
fn plain(line: &str) -> String {
    if !line.contains('\\') {
        return line.to_owned();
    }
    let bytes = line.as_bytes();
    let (mut out, mut at) = (Vec::with_capacity(bytes.len()), 0);
    while at < bytes.len() {
        let next = bytes.get(at + 1).copied();
        let octal = bytes.get(at + 1..at + 4).filter(|three| three.iter().all(|byte| (b'0'..=b'7').contains(byte)));
        if bytes[at] != b'\\' {
            out.push(bytes[at]);
            at += 1;
        } else if let Some(three) = octal {
            out.push(three.iter().fold(0u32, |sum, byte| sum * 8 + u32::from(byte - b'0')) as u8);
            at += 4;
        } else {
            out.push(match next {
                Some(b'n') => b'\n',
                Some(b't') => b'\t',
                Some(b'r') => b'\r',
                Some(b'a') => 7,
                Some(b'b') => 8,
                Some(b'v') => 11,
                Some(b'f') => 12,
                Some(other) => other,
                None => b'\\',
            });
            at += 2;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// To compare without accents. tar writes them apart from their letter, and the interface sends them so.
fn fold(text: &str) -> String {
    text.chars().filter(|letter| !('\u{300}'..='\u{36f}').contains(letter)).flat_map(char::to_lowercase).collect()
}

impl Listing {
    pub fn new(backup: &str, section: Id, roots: Vec<String>) -> Self {
        Self { backup: backup.to_owned(), section, roots, paths: Vec::new() }
    }

    /// One line of tar.
    pub fn add(&mut self, line: &str) {
        let line = plain(line);
        let Some((_, path)) = line.trim_start_matches("./").split_once('/') else { return };
        if self.roots.iter().any(|root| is_inside(path.trim_end_matches('/'), root)) {
            self.paths.push(path.to_owned());
        }
    }

    fn entry(&self, index: usize) -> Entry {
        let path = self.paths[index].trim_end_matches('/');
        let (inside, name) = path.rsplit_once('/').unwrap_or(("", path));
        Entry { index, name: name.to_owned(), inside: inside.to_owned(), folder: self.paths[index].ends_with('/') }
    }

    /// What a folder has, or what the section has.
    pub fn browse(&self, folder: Option<usize>) -> Page {
        let indexes: Vec<usize> = match folder.and_then(|index| self.paths.get(index)) {
            Some(folder) => {
                let direct = |path: &str| {
                    path.strip_prefix(folder.as_str())
                        .is_some_and(|rest| !rest.is_empty() && !rest.trim_end_matches('/').contains('/'))
                };
                (0..self.paths.len()).filter(|index| direct(&self.paths[*index])).collect()
            }
            None => {
                let is_root = |path: &String| self.roots.iter().any(|root| root == path.trim_end_matches('/'));
                let roots: Vec<_> = (0..self.paths.len()).filter(|index| is_root(&self.paths[*index])).collect();
                // The only folder of a section is the section itself.
                if let [only] = roots[..]
                    && self.paths[only].ends_with('/')
                {
                    return self.browse(Some(only));
                }
                roots
            }
        };
        self.page(indexes, MOST)
    }

    pub fn search(&self, words: &str) -> Page {
        let words = fold(words);
        let has = |path: &str| {
            let path = path.trim_end_matches('/');
            fold(path.rsplit_once('/').map_or(path, |(_, name)| name)).contains(&words)
        };
        self.page((0..self.paths.len()).filter(|index| has(&self.paths[*index])).collect(), MOST_FOUND)
    }

    fn page(&self, indexes: Vec<usize>, most: usize) -> Page {
        let mut entries: Vec<_> = indexes.into_iter().map(|index| self.entry(index)).collect();
        entries.sort_by_cached_key(|one| (!one.folder, one.name.to_lowercase()));
        let more = entries.len().saturating_sub(most);
        entries.truncate(most);
        Page { entries, more }
    }

    /// The paths of what was chosen. What is inside a chosen folder already comes with it.
    pub fn chosen(&self, indexes: &[usize]) -> Vec<String> {
        let paths: Vec<_> =
            indexes.iter().filter_map(|index| self.paths.get(*index)).map(|path| path.trim_end_matches('/')).collect();
        let all: HashSet<&str> = paths.iter().copied().collect();
        let is_alone = |path: &&str| !path.match_indices('/').any(|(at, _)| all.contains(&path[..at]));
        let mut chosen: Vec<_> = paths.iter().copied().filter(is_alone).map(str::to_owned).collect();
        chosen.sort();
        chosen.dedup();
        chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browses_searches_and_chooses() {
        let mut listing = Listing::new("x", Id::Sites, vec!["Sites".into()]);
        for line in
            ["S-1/Sites/", "S-1/Sites/b.txt", "S-1/Sites/App/", "S-1/Sites/App/A.txt", "S-1/Sites/a\\\\b \\303\\261", "S-1/Other"]
        {
            listing.add(line);
        }
        let names = |page: Page| page.entries.into_iter().map(|one| one.name).collect::<Vec<_>>();
        assert_eq!(names(listing.browse(None)), ["App", "a\\b ñ", "b.txt"]);
        assert_eq!(names(listing.browse(Some(2))), ["A.txt"]);
        let found = listing.search("a.TXT");
        assert_eq!((found.entries[0].inside.as_str(), found.more), ("Sites/App", 0));
        assert_eq!(listing.chosen(&[3, 1, 2, 2, 99]), ["Sites/App", "Sites/b.txt"]);
    }
}
