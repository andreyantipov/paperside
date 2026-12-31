//! Paths as the app sends them, before they reach the SD card.

/// Returns the path if it names exactly one place on a FAT card, however it is spelled there.
pub fn clean(path: &str) -> Option<&str> {
    if path == "/" {
        return Some(path);
    }
    let names = path.strip_prefix('/')?;
    (path.len() <= 1024 && names.split('/').all(is_name)).then_some(path)
}

fn is_name(name: &str) -> bool {
    // FAT drops outer spaces and trailing dots, so such a name would open another file.
    !name.is_empty()
        && name.len() <= 255
        && !name.starts_with(' ')
        && !name.ends_with([' ', '.'])
        && !name.contains(|c: char| c.is_control() || r#"\:*?"<>|"#.contains(c))
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn accepts_ordinary_paths() {
        for path in ["/", "/book.epub", "/Книги/Мастер и Маргарита.epub", "/a/b/c.txt", "/.hidden"]
        {
            assert_eq!(clean(path), Some(path));
        }
    }

    #[test]
    fn rejects_paths_that_could_open_something_else() {
        for path in
            ["", "book", "//", "/a/", "/a//b", "/..", "/a/../b", "/.", "/a. ", "/a.", "/ a", "/a\\b", "/a\0", "/a:b"]
        {
            assert_eq!(clean(path), None, "{path:?}");
        }
        assert_eq!(clean(&format!("/{}", "a".repeat(256))), None);
    }
}
