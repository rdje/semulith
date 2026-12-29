//! Main memory that costs the host only what a guest writes.
//!
//! A board declares gigabytes and a probe touches kilobytes, so a page exists once something
//! is stored in it. Until then it reads zero, as the cold reset declares.

use crate::carry::{Carrier, Carry, Damaged};

/// The bytes of one page. Only the host sees pages; the guest sees one range of bytes.
const PAGE: usize = 0x1000;

/// `size` bytes of memory, addressed by offset.
#[derive(Clone)]
pub(crate) struct Ram {
    pages: Vec<Option<Box<[u8; PAGE]>>>,
    /// Where the memory begins, if each aligned word of 4 bytes holds the complement of its own address
    /// after a reset. Otherwise it holds 0.
    complemented: Option<u64>,
}

impl std::fmt::Debug for Ram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let there = self.pages.iter().flatten().count();
        write!(f, "Ram({there} of {} pages)", self.pages.len())
    }
}

/// The numbers of the pages that exist, and then those pages.
impl Carry for Ram {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let mut there = Vec::new();
        for (number, page) in self.pages.iter().enumerate() {
            if page.is_some() {
                there.push(number);
            }
        }
        there.carry(by)?;
        let inside = there.last().is_none_or(|last| *last < self.pages.len());
        if !inside || !there.is_sorted_by(|one, next| one < next) {
            return Err(Damaged("a page of the memory"));
        }
        let mut next = 0;
        for (number, page) in self.pages.iter_mut().enumerate() {
            if there.get(next) == Some(&number) {
                next += 1;
                let page = page.get_or_insert_with(|| Box::new([0; PAGE]));
                by.bytes(page.as_mut_slice())?;
            } else if page.is_some() {
                *page = None;
            }
        }
        Ok(())
    }
}

impl Ram {
    /// `size` zeroed bytes, a whole number of pages.
    pub(crate) fn new(size: u64) -> Self {
        let pages = usize::try_from(size).expect("the host can address the memory") / PAGE;
        let mut table = Vec::new();
        table.resize_with(pages, || None);
        Self {
            pages: table,
            complemented: None,
        }
    }

    /// Memory of `size` bytes from `base` on, a multiple of a page, where each aligned word of 4 bytes holds
    /// the complement of its own address until it is written.
    pub(crate) fn complemented(base: u64, size: u64) -> Self {
        assert!(base.is_multiple_of(PAGE as u64), "{base:#x}");
        Self {
            complemented: Some(base),
            ..Self::new(size)
        }
    }

    /// The bytes of the page `number`.
    fn page(&self, number: usize) -> [u8; PAGE] {
        let there = self.pages[number].as_deref().copied();
        there.unwrap_or_else(|| blank(self.complemented, number))
    }

    /// Copy the bytes from `at` into `out`. The caller has checked that they are inside.
    pub(crate) fn read(&self, at: usize, out: &mut [u8]) {
        let mut done = 0;
        while done < out.len() {
            let (page, start) = ((at + done) / PAGE, (at + done) % PAGE);
            let len = (out.len() - done).min(PAGE - start);
            let part = &mut out[done..done + len];
            match &self.pages[page] {
                Some(bytes) => part.copy_from_slice(&bytes[start..start + len]),
                None if self.complemented.is_none() => part.fill(0),
                None => part.copy_from_slice(&self.page(page)[start..start + len]),
            }
            done += len;
        }
    }

    /// The `len` bytes from `at` as one number, 1 to 8 of them. The caller has checked that they are inside.
    #[inline]
    pub(crate) fn value(&self, at: usize, len: usize) -> u64 {
        if let Some(page) = &self.pages[at / PAGE] {
            // Wherever the page still has eight bytes, they are read at once.
            if let Some(eight) = page[at % PAGE..].first_chunk() {
                return u64::from_le_bytes(*eight) & low(len);
            }
        }
        let mut word = [0; 8];
        self.read(at, &mut word[..len]);
        u64::from_le_bytes(word)
    }

    /// Store the low `len` bytes of `value` at `at`, 1 to 8 of them. The caller has checked that they fit.
    #[inline]
    pub(crate) fn set(&mut self, at: usize, len: usize, value: u64) {
        if let Some(page) = &mut self.pages[at / PAGE] {
            if let Some(eight) = page[at % PAGE..].first_chunk_mut() {
                let kept = u64::from_le_bytes(*eight) & !low(len);
                *eight = (kept | value & low(len)).to_le_bytes();
                return;
            }
        }
        self.write(at, &value.to_le_bytes()[..len]);
    }

    /// Copy `bytes` to `at`. The caller has checked that they fit.
    pub(crate) fn write(&mut self, at: usize, bytes: &[u8]) {
        let mut done = 0;
        while done < bytes.len() {
            let (page, start) = ((at + done) / PAGE, (at + done) % PAGE);
            let len = (bytes.len() - done).min(PAGE - start);
            let target =
                (self.pages[page]).get_or_insert_with(|| Box::new(blank(self.complemented, page)));
            target[start..start + len].copy_from_slice(&bytes[done..done + len]);
            done += len;
        }
    }
}

/// The page `number` as a reset leaves it, in a memory whose words hold the complements of their addresses if
/// it begins at an address `complemented`.
fn blank(complemented: Option<u64>, number: usize) -> [u8; PAGE] {
    let mut bytes = [0; PAGE];
    if let Some(base) = complemented {
        let first = base + (number * PAGE) as u64;
        for (word, at) in bytes.chunks_exact_mut(4).zip((first..).step_by(4)) {
            word.copy_from_slice(&(!at as u32).to_le_bytes());
        }
    }
    bytes
}

/// The bits of a number's low `len` bytes, 1 to 8 of them.
fn low(len: usize) -> u64 {
    u64::MAX >> (64 - 8 * len)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every length at every place around a page's end, on a page that exists and on one that does not.
    #[test]
    fn a_number_is_read_and_stored_as_its_bytes_are() {
        for len in 1..=8 {
            for at in PAGE - 20..PAGE + 20 {
                for exists in [false, true] {
                    let (mut one, mut other) =
                        (Ram::new(3 * PAGE as u64), Ram::new(3 * PAGE as u64));
                    if exists {
                        let old: Vec<u8> = (0..3 * PAGE).map(|i| (i % 251) as u8 | 0x80).collect();
                        one.write(0, &old);
                        other.write(0, &old);
                    }
                    let mut bytes = [0; 8];
                    one.read(at, &mut bytes[..len]);
                    assert_eq!(
                        one.value(at, len),
                        u64::from_le_bytes(bytes),
                        "{len} at {at}"
                    );
                    let value = 0x0123_4567_89AB_CDEF_u64;
                    one.set(at, len, value);
                    other.write(at, &value.to_le_bytes()[..len]);
                    let (mut all, mut same) = (vec![0; 3 * PAGE], vec![0; 3 * PAGE]);
                    one.read(0, &mut all);
                    other.read(0, &mut same);
                    assert_eq!(all, same, "{len} at {at}");
                    let there =
                        |ram: &Ram| ram.pages.iter().map(Option::is_some).collect::<Vec<_>>();
                    assert_eq!(there(&one), there(&other), "{len} at {at}");
                }
            }
        }
    }

    #[test]
    fn a_page_exists_once_it_is_written() {
        let mut ram = Ram::new(8 * PAGE as u64);
        let mut out = [9; 6];
        ram.read(3 * PAGE - 3, &mut out);
        assert_eq!(out, [0; 6]);
        assert!(
            ram.pages.iter().all(Option::is_none),
            "a read allocated a page"
        );
        ram.write(3 * PAGE - 3, &[1, 2, 3, 4, 5, 6]);
        ram.read(3 * PAGE - 4, &mut out);
        assert_eq!(out, [0, 1, 2, 3, 4, 5]);
        let held: Vec<bool> = ram.pages.iter().map(Option::is_some).collect();
        assert_eq!(held, [false, false, true, true, false, false, false, false]);
    }

    #[test]
    fn a_copy_longer_than_a_page_is_whole() {
        let mut ram = Ram::new(4 * PAGE as u64);
        let image: Vec<u8> = (0..2 * PAGE + 7).map(|i| (i % 251) as u8).collect();
        ram.write(5, &image);
        let mut out = vec![0; image.len()];
        ram.read(5, &mut out);
        assert_eq!(out, image);
    }
}
