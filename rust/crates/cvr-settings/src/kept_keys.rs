//! r59: the lines of vrport.ini that no key of this build takes, kept as they were found. A save of the F10 settings
//! writes the file whole from what this build knows ("a key left out is a key deleted"), which used to delete the
//! keys of features this build does not carry yet (an older build's, or a later one's). Each full read of the file
//! notes the lines no parser took; each save then writes them back, unchanged, after its own lines -- but only a whole
//! `key=value` line (never a piece of a line longer than fgets' 127 characters), and only when the save did not write
//! that key itself. A key a parser takes is never kept, so nothing this build reads or deliberately drops comes back.
use core::cell::Cell;
use core::ffi::{c_char, CStr};
use std::ffi::CString;
use std::sync::Mutex;

/// The kept lines of the last complete read, each with its newline, in file order (a key's last line only).
static KEPT: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());

thread_local! {
    /// Set by live_controls::parse_line when it reached its end: no key of this build took the line.
    static UNMATCHED: Cell<bool> = const { Cell::new(false) };
}

/// live_controls::parse_line, at the end of its body: no branch took this line.
pub fn unmatched() {
    UNMATCHED.with(|u| u.set(true));
}

/// The key of a `key=value` line (spaces around the key allowed), when the line is one: a comment, a section or a
/// line without `=` has none.
pub fn key_of(line: &[u8]) -> Option<&[u8]> {
    let start = line.iter().position(|&c| c != b' ' && c != b'\t')?;
    let line = &line[start..];
    let eq = line.iter().position(|&c| c == b'=')?;
    let mut key = &line[..eq];
    while let [rest @ .., b' ' | b'\t'] = key {
        key = rest;
    }
    let ok = !key.is_empty()
        && key[0].is_ascii_alphabetic()
        && key.iter().all(|&c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'@' | b'.' | b'-'));
    ok.then_some(key)
}

/// One full read of the file, chunk by chunk as fgets hands them out.
#[derive(Default)]
pub struct Read {
    lines: Vec<Vec<u8>>,
    /// The chunk before did not end its line: this one goes on with it.
    mid_line: bool,
    /// A kept-to-be line whose newline has not come yet: the file's last line, or the head of a line too long.
    pending: Option<Vec<u8>>,
}
impl Read {
    pub fn new() -> Read {
        UNMATCHED.with(|u| u.set(false));
        Read::default()
    }
    /// Before parse_line runs on a chunk.
    pub fn before_line(&mut self) {
        UNMATCHED.with(|u| u.set(false));
    }
    /// After parse_line ran on `chunk` (a C string from fgets).
    ///
    /// # Safety
    /// `chunk` is a NUL-terminated string.
    pub unsafe fn after_line(&mut self, chunk: *const c_char) {
        let unmatched = UNMATCHED.with(|u| u.replace(false));
        // SAFETY: the caller's C string.
        let bytes = unsafe { CStr::from_ptr(chunk) }.to_bytes();
        let ends_line = bytes.last() == Some(&b'\n');
        if self.mid_line {
            // A piece of a line longer than a chunk: neither it nor the line's head is kept.
            self.pending = None;
            self.mid_line = !ends_line;
            return;
        }
        let keep = unmatched && key_of(bytes).is_some();
        if ends_line {
            if keep {
                self.push(bytes.to_vec());
            }
        } else {
            self.mid_line = true;
            self.pending = keep.then(|| bytes.to_vec());
        }
    }
    fn push(&mut self, line: Vec<u8>) {
        if let Some(key) = key_of(&line) {
            let key = key.to_vec();
            self.lines.retain(|l| key_of(l) != Some(&key[..]));
        }
        self.lines.push(line);
    }
    /// The read reached the end of the file: its kept lines replace the last read's.
    pub fn finish(mut self) {
        if let Some(mut last) = self.pending.take() {
            // The file's last line, without its newline.
            last.push(b'\n');
            self.push(last);
        }
        if let Ok(mut kept) = KEPT.lock() {
            *kept = self.lines;
        }
    }
}

/// The kept lines of the last complete read (a copy).
pub fn lines() -> Vec<Vec<u8>> {
    KEPT.lock().map(|k| k.clone()).unwrap_or_default()
}

/// After a save closed `path`: the kept lines whose keys the save did not write are added at the file's end. The
/// count of lines added; None when the file could not be read back or appended to.
///
/// # Safety
/// `path` is a NUL-terminated string.
pub unsafe fn append_to(path: *const c_char) -> Option<usize> {
    let kept = lines();
    if kept.is_empty() {
        return Some(0);
    }
    let mut written: Vec<Vec<u8>> = Vec::new();
    {
        // SAFETY: the caller's path.
        let mut file = unsafe { crate::crt::File::open_shared(path) }?;
        let mut line = [0 as c_char; 128];
        let mut mid_line = false;
        while file.gets(&mut line) {
            // SAFETY: fgets wrote a C string.
            let bytes = unsafe { CStr::from_ptr(line.as_ptr()) }.to_bytes();
            if !mid_line {
                if let Some(key) = key_of(bytes) {
                    written.push(key.to_vec());
                }
            }
            mid_line = bytes.last() != Some(&b'\n');
        }
    }
    let add: Vec<&Vec<u8>> =
        kept.iter().filter(|l| key_of(l).is_some_and(|k| !written.iter().any(|w| w[..] == *k))).collect();
    if add.is_empty() {
        return Some(0);
    }
    // SAFETY: the caller's path.
    let mut file = unsafe { crate::crt::File::open_shared_mode(path, c"a") }?;
    for line in &add {
        let Ok(text) = CString::new(line.to_vec()) else { continue };
        file.puts(&text);
    }
    file.close().then_some(add.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(chunks: &[(&str, bool)]) -> Vec<String> {
        let mut r = Read::new();
        for (chunk, unmatched_line) in chunks {
            r.before_line();
            if *unmatched_line {
                unmatched();
            }
            let c = CString::new(*chunk).unwrap();
            unsafe { r.after_line(c.as_ptr()) };
        }
        r.finish();
        lines().into_iter().map(|l| String::from_utf8(l).unwrap()).collect()
    }

    #[test]
    fn keys() {
        assert_eq!(key_of(b"xr_hud_phone_hand=1\n"), Some(&b"xr_hud_phone_hand"[..]));
        assert_eq!(key_of(b"  xr_stick_dpad_chord = 0\n"), Some(&b"xr_stick_dpad_chord"[..]));
        assert_eq!(key_of(b"; a comment = no\n"), None);
        assert_eq!(key_of(b"[section]\n"), None);
        assert_eq!(key_of(b"no equals here\n"), None);
        assert_eq!(key_of(b"=1\n"), None);
    }

    #[test]
    fn keeps_only_whole_unmatched_lines() {
        let long_head = format!("xr_long={}", "9".repeat(118)); // 127 characters, no newline: a line too long
        let got = read(&[
            ("xr_known=1\n", false),
            ("xr_hud_phone_hand=1\n", true),
            (&long_head, true),
            ("99\n", true),
            ("; comment\n", true),
            ("xr_stick_dpad_chord=0\n", true),
            ("xr_hud_phone_hand=0\n", true),
            ("xr_last=5", true),
        ]);
        assert_eq!(got, vec!["xr_stick_dpad_chord=0\n", "xr_hud_phone_hand=0\n", "xr_last=5\n"]);
    }
}
