use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
};
use tempfile::NamedTempFile;

pub fn read(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let info = fs::metadata(path)?;
    let bound = limit as u64;
    if !info.is_file() || info.len() > bound {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut data = vec![];
    let size = fs::File::open(path)?
        .take(bound + 1)
        .read_to_end(&mut data)?;
    if size > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(data)
}

pub fn replace(path: &Path, bytes: &[u8], limit: usize) -> io::Result<()> {
    if bytes.len() > limit {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let folder = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(folder)?;
    let mut staged = NamedTempFile::new_in(folder)?;
    staged.write_all(bytes)?;
    staged.as_file().sync_all()?;
    staged.persist(path)?;
    Ok(())
}
