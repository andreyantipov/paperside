//! What happens to a file, and to all that the reader keeps about it.

use crate::Host;

struct Item {
    path: String,
    folder: bool,
}

struct Book {
    path: String,
    cache: Option<String>,
    bookmarks: Option<String>,
}

/// Renames a file or a folder. The place in each book, its bookmarks and its clippings stay with it.
pub fn rename(from: &str, to: &str, host: &mut dyn Host) -> bool {
    let books = books_in(from, host);
    if !host.rename_with_clippings(from, to) {
        return false;
    }
    host.sleep_image_changed(from);
    host.sleep_image_changed(to);
    for book in &books {
        let path = format!("{to}{}", &book.path[from.len()..]);
        let (cache, bookmarks) = (host.new_cache_of(&path), host.bookmarks_of(&path));
        follow(&book.cache, &cache, host);
        follow(&book.bookmarks, &bookmarks, host);
        let text = |cache: &Option<String>| cache.clone().unwrap_or_default();
        host.recent_book_moved(&book.path, &path, &text(&book.cache), &text(&cache));
        if host.last_book() == book.path {
            host.set_last_book(&path);
        }
    }
    if !books.is_empty() {
        host.library_changed();
    }
    true
}

/// Removes a file, or a folder with everything in it. What was removed before a failure is gone.
pub fn remove(path: &str, host: &mut dyn Host) -> bool {
    let mut left = vec![item(path, host)];
    let mut done = true;
    while let Some(Item { path, folder }) = left.last() {
        if *folder {
            // A few at a time: a folder can have more files than there is memory for their names.
            let inside = children(path, 32, host);
            if !inside.is_empty() {
                left.extend(inside);
                continue;
            }
        }
        done = if *folder { host.remove_folder(path) } else { host.remove_file(path) };
        if !done {
            break;
        }
        left.pop();
    }
    host.library_changed();
    done
}

/// A new card does not have the folders of the last one, but the iPhone brings back the books that were in them.
fn make_folders_of(path: &str, host: &mut dyn Host) -> bool {
    path.match_indices('/').skip(1).all(|(end, _)| match host.find(&path[..end]) {
        Some(entry) => entry.folder,
        None => host.create_folder(&path[..end]),
    })
}

/// Moves a finished upload to its place, over an older file if there is one.
pub fn finish_upload(part: &str, path: &str, host: &mut dyn Host) -> bool {
    if !make_folders_of(path, host) {
        return false;
    }
    let replaced = host.replace_file(part, path);
    // Also after a failure, which may already have removed the old file.
    host.forget_cache(path);
    host.sleep_image_changed(path);
    if host.is_book(path) {
        host.library_changed();
    }
    replaced
}

fn item(path: &str, host: &mut dyn Host) -> Item {
    Item { path: path.into(), folder: host.find(path).is_some_and(|entry| entry.folder) }
}

/// One folder is open at a time, so a deep one takes no more memory than a flat one.
fn children(folder: &str, most: usize, host: &mut dyn Host) -> Vec<Item> {
    let mut found = Vec::new();
    host.list(folder, &mut |entry| {
        found.push(Item { path: format!("{folder}/{}", entry.name), folder: entry.folder });
        found.len() < most
    });
    found
}

fn books_in(path: &str, host: &mut dyn Host) -> Vec<Book> {
    let mut books = Vec::new();
    let mut left = vec![item(path, host)];
    while let Some(Item { path, folder }) = left.pop() {
        if folder {
            left.extend(children(&path, usize::MAX, host));
        } else if host.is_book(&path) {
            books.push(Book { cache: host.cache_of(&path), bookmarks: host.bookmarks_of(&path), path });
        }
    }
    books
}

/// What is already at the new place belongs to another book, and stays.
fn follow(from: &Option<String>, to: &Option<String>, host: &mut dyn Host) {
    if let (Some(from), Some(to)) = (from, to)
        && host.find(from).is_some()
        && host.find(to).is_none()
    {
        host.rename(from, to);
    }
}
