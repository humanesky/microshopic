use std::{
    fs::{self, File},
    io::{self, Read},
    path::Path,
};

pub struct Entry {
    pub name: String,
    pub is_folder: bool,
}

/// Lists a folder in alphabetical order, without hidden files such as `.DS_Store`.
pub fn list(folder: &Path) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(folder).map_err(|error| at(folder, &error))? {
        let entry = entry.map_err(|error| at(folder, &error))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let kind = entry.file_type().map_err(|error| at(folder, &error))?;
        if !name.starts_with('.') {
            entries.push(Entry {
                name,
                is_folder: kind.is_dir(),
            });
        }
    }
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(entries)
}

/// Lists the files in a folder and its subfolders, as paths relative to it with `/` separators.
pub fn list_all(folder: &Path) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    for entry in list(folder)? {
        if entry.is_folder {
            let inner = list_all(&folder.join(&entry.name))?;
            files.extend(inner.iter().map(|file| format!("{}/{file}", entry.name)));
        } else {
            files.push(entry.name);
        }
    }
    Ok(files)
}

/// Reads a whole file, or returns `None` if it doesn't exist.
pub fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(at(path, &error)),
    }
}

/// Returns a file's size and its first bytes.
pub fn peek(path: &Path) -> io::Result<(u64, Vec<u8>)> {
    let read = || {
        let file = File::open(path)?;
        let size = file.metadata()?.len();
        let mut start = Vec::new();
        file.take(16).read_to_end(&mut start)?;
        Ok((size, start))
    };
    read().map_err(|error: io::Error| at(path, &error))
}

pub fn at(path: &Path, error: &io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}
