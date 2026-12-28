//! The file behind `--disk` (`P7-COMPUTER.2` d): the disk of a machine that keeps its files.
//!
//! The file is the disk, sector after sector, as `dd` or `mkfs` write one. It is read before the
//! first start and written once, after the last: a run that is cut off in between leaves it as it
//! was. What a program wrote and never flushed goes with the power (`D-COMP-DISK-POWER`), and the
//! power goes when the command ends, unless the program had just asked for a reset.
//!
//! The new contents are written beside the file and then take its name, so there is no moment at
//! which half of them are there. A file that somebody else has changed meanwhile is left alone.
use semulith_board::virtio_blk::{VirtioBlk, SECTOR};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A file that is a disk, and what it looked like when it was read.
pub struct DiskFile {
    path: PathBuf,
    read_only: bool,
    seen: (u64, SystemTime),
}

/// The size of a file and when it was last changed.
fn stamp(path: &Path) -> io::Result<(u64, SystemTime)> {
    let about = fs::metadata(path)?;
    Ok((about.len(), about.modified()?))
}

impl DiskFile {
    /// Read the disk in the file at `path`.
    pub fn open(path: &str, read_only: bool) -> Result<(Self, VirtioBlk), String> {
        // Through a link the file itself is replaced, not the link.
        let path = fs::canonicalize(path).map_err(|why| why.to_string())?;
        let seen = stamp(&path).map_err(|why| why.to_string())?;
        let image = fs::read(&path).map_err(|why| why.to_string())?;
        if !image.len().is_multiple_of(SECTOR) {
            let bytes = image.len();
            return Err(format!(
                "{bytes} bytes: a disk is a whole number of sectors of {SECTOR}"
            ));
        }
        let disk = if read_only {
            VirtioBlk::read_only(image)
        } else {
            VirtioBlk::new(image)
        };
        let file = Self {
            path,
            read_only,
            seen,
        };
        Ok((file, disk))
    }

    /// Whether no program can write the disk.
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// The machine is off, and `left` is on its disk: write that to the file, if it is new.
    pub fn keep(&self, left: &[u8]) -> Result<(), String> {
        if self.read_only {
            return Ok(());
        }
        let say = |why: io::Error| why.to_string();
        if stamp(&self.path).map_err(say)? != self.seen {
            return Err("it has changed since the run began, and is left as it is".to_owned());
        }
        if fs::read(&self.path).map_err(say)? == left {
            return Ok(());
        }
        let mut beside = self.path.clone().into_os_string();
        beside.push(format!(".{}.new", std::process::id()));
        let written = self.replace(Path::new(&beside), left);
        if written.is_err() {
            // Best effort: the reason to report is why it could not be written.
            let _ = fs::remove_file(&beside);
        }
        written.map_err(say)
    }

    fn replace(&self, beside: &Path, left: &[u8]) -> io::Result<()> {
        let mut file = File::create_new(beside)?;
        file.set_permissions(fs::metadata(&self.path)?.permissions())?;
        file.write_all(left)?;
        file.sync_all()?;
        fs::rename(beside, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file of its own, of two sectors of `a`.
    fn file(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("semulith-{}-{name}", std::process::id()));
        fs::write(&path, [b'a'; 2 * SECTOR]).unwrap();
        path
    }

    fn open(path: &Path) -> DiskFile {
        DiskFile::open(path.to_str().unwrap(), false).unwrap().0
    }

    #[test]
    fn a_file_that_somebody_changed_is_left_alone() {
        let path = file("changed");
        let disk = open(&path);
        fs::write(&path, [b'b'; SECTOR]).unwrap();
        let why = disk.keep(&[b'c'; 2 * SECTOR]).unwrap_err();
        assert!(why.starts_with("it has changed since"), "{why}");
        assert_eq!(fs::read(&path).unwrap(), [b'b'; SECTOR]);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_disk_that_is_as_before_is_not_written() {
        let path = file("same");
        let before = stamp(&path).unwrap();
        open(&path).keep(&[b'a'; 2 * SECTOR]).unwrap();
        assert_eq!(stamp(&path).unwrap(), before);
        fs::remove_file(path).unwrap();
    }

    /// The new file has the rights of the old one, a link still leads to it, and nothing stays beside it.
    #[cfg(unix)]
    #[test]
    fn the_new_contents_take_the_file_s_place() {
        use std::os::unix::fs::{symlink, PermissionsExt};
        let folder = std::env::temp_dir().join(format!("semulith-{}-place", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let (path, link) = (folder.join("disk"), folder.join("link"));
        fs::write(&path, [b'a'; SECTOR]).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        symlink(&path, &link).unwrap();
        open(&link).keep(&[b'c'; SECTOR]).unwrap();
        assert_eq!(fs::read(&path).unwrap(), [b'c'; SECTOR]);
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
        fs::remove_dir_all(folder).unwrap();
    }
}
