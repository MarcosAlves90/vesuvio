use std::{
    collections::VecDeque,
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
    slice, str,
};

const MAX_ITEMS: usize = 100;
const MAX_TOTAL: usize = 48 * 1024 * 1024;
const MAX_TEXT: usize = 64 * 1024;
const MAX_IMAGE: usize = 12 * 1024 * 1024;
const MAGIC: &[u8] = b"CLARA\x01";
#[derive(Clone, Debug, PartialEq, Eq)]
struct Clip {
    id: u64,
    kind: u8,
    bytes: Vec<u8>,
}
#[derive(Default, Debug)]
pub struct History {
    clips: VecDeque<Clip>,
    serial: u64,
    total: usize,
}

fn accepted(kind: u8, bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }
    match kind {
        1 => bytes.len() <= MAX_TEXT && str::from_utf8(bytes).is_ok_and(|s| !s.trim().is_empty()),
        2 => bytes.len() <= MAX_IMAGE && bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        3 => bytes.len() <= MAX_IMAGE && bytes.starts_with(b"\xff\xd8\xff"),
        4 => {
            bytes.len() <= MAX_IMAGE && (bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*"))
        }
        5 => bytes.len() <= MAX_IMAGE && bytes.get(4..8) == Some(b"ftyp"),
        _ => false,
    }
}

impl History {
    fn push(&mut self, kind: u8, bytes: &[u8]) -> bool {
        if !accepted(kind, bytes)
            || self
                .clips
                .front()
                .is_some_and(|c| c.kind == kind && c.bytes == bytes)
        {
            return false;
        }
        if let Some(idx) = self
            .clips
            .iter()
            .position(|c| c.kind == kind && c.bytes == bytes)
        {
            let c = self.clips.remove(idx).unwrap();
            self.clips.push_front(c);
            return true;
        }
        self.serial += 1;
        self.total += bytes.len();
        self.clips.push_front(Clip {
            id: self.serial,
            kind,
            bytes: bytes.to_vec(),
        });
        while self.clips.len() > MAX_ITEMS || self.total > MAX_TOTAL {
            self.total -= self.clips.pop_back().unwrap().bytes.len();
        }
        true
    }
    fn write(&self, p: &Path) -> io::Result<()> {
        let temp = p.with_extension(format!("tmp.{}", std::process::id()));
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temp)?;
        let result = (|| {
            f.write_all(MAGIC)?;
            for c in self.clips.iter().rev() {
                f.write_all(&[c.kind])?;
                f.write_all(&(c.bytes.len() as u32).to_le_bytes())?;
                f.write_all(&c.bytes)?;
            }
            f.sync_all()?;
            fs::rename(&temp, p)
        })();
        if result.is_err() {
            let _ = fs::remove_file(temp);
        }
        result
    }
    fn read(p: &Path) -> io::Result<Self> {
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid Clara history");
        let mut f = fs::File::open(p)?;
        if f.metadata()?.len() > (MAX_TOTAL + MAX_ITEMS * 5 + MAGIC.len()) as u64 {
            return Err(invalid());
        }
        let mut magic = [0u8; 6];
        f.read_exact(&mut magic)?;
        if magic != MAGIC {
            return Err(invalid());
        }
        let mut h = Self::default();
        let mut records = 0;
        loop {
            let mut kind = [0; 1];
            if f.read(&mut kind)? == 0 {
                break;
            }
            let mut len = [0; 4];
            f.read_exact(&mut len)?;
            let len = u32::from_le_bytes(len) as usize;
            records += 1;
            if records > MAX_ITEMS || len > MAX_IMAGE || h.total + len > MAX_TOTAL {
                return Err(invalid());
            }
            let mut bytes = vec![0; len];
            f.read_exact(&mut bytes)?;
            if !h.push(kind[0], &bytes) {
                return Err(invalid());
            }
        }
        Ok(h)
    }
}

unsafe fn bytes<'a>(p: *const u8, n: usize) -> Option<&'a [u8]> {
    if p.is_null() {
        None
    } else {
        Some(unsafe { slice::from_raw_parts(p, n) })
    }
}
#[no_mangle]
pub extern "C" fn cc_new() -> *mut History {
    Box::into_raw(Box::new(History::default()))
}
#[no_mangle]
pub unsafe extern "C" fn cc_free(h: *mut History) {
    if !h.is_null() {
        drop(unsafe { Box::from_raw(h) });
    }
}
#[no_mangle]
pub unsafe extern "C" fn cc_push(h: *mut History, k: u8, p: *const u8, n: usize) -> bool {
    if n > MAX_IMAGE {
        return false;
    }
    match (unsafe { h.as_mut() }, unsafe { bytes(p, n) }) {
        (Some(h), Some(b)) => h.push(k, b),
        _ => false,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cc_count(h: *const History) -> usize {
    unsafe { h.as_ref() }.map_or(0, |h| h.clips.len())
}
#[no_mangle]
pub unsafe extern "C" fn cc_get(
    h: *const History,
    i: usize,
    k: *mut u8,
    n: *mut usize,
    id: *mut u64,
) -> *const u8 {
    if k.is_null() || n.is_null() || id.is_null() {
        return std::ptr::null();
    }
    let Some(c) = unsafe { h.as_ref() }.and_then(|h| h.clips.get(i)) else {
        return std::ptr::null();
    };
    unsafe {
        *k = c.kind;
        *n = c.bytes.len();
        *id = c.id;
    }
    c.bytes.as_ptr()
}
#[no_mangle]
pub unsafe extern "C" fn cc_file(h: *mut History, p: *const u8, n: usize, save: bool) -> i32 {
    if n > 4096 {
        return -1;
    }
    let (Some(h), Some(path)) = (
        unsafe { h.as_mut() },
        unsafe { bytes(p, n) }.and_then(|v| str::from_utf8(v).ok()),
    ) else {
        return -1;
    };
    if save {
        return if h.write(Path::new(path)).is_ok() {
            0
        } else {
            -1
        };
    }
    match History::read(Path::new(path)) {
        Ok(data) => {
            *h = data;
            0
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => 1,
        _ => -1,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cc_clear(h: *mut History) {
    if let Some(h) = unsafe { h.as_mut() } {
        h.clips.clear();
        h.total = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recent_dedup() {
        let mut h = History::default();
        assert!(h.push(1, b"um"));
        assert!(h.push(1, b"dois"));
        let id = h.clips[1].id;
        assert!(h.push(1, b"um"));
        assert_eq!(h.clips[0].id, id);
        assert!(!h.push(1, b"um"));
        assert_eq!(h.clips.len(), 2);
    }
    #[test]
    fn rejects_html_url_kind_and_blank() {
        let mut h = History::default();
        assert!(!h.push(6, b"<img src=https://example.invalid/>"));
        assert!(!h.push(0, b"file:///tmp/secret"));
        assert!(!h.push(1, b" \t\n"));
        assert!(!h.push(1, &[255]));
        assert!(!h.push(2, b"<img>"));
    }
    #[test]
    fn text_markup_is_literal() {
        let mut h = History::default();
        let b = b"<img src=https://example.invalid/>";
        assert!(h.push(1, b));
        assert_eq!(h.clips[0].bytes, b);
    }
    #[test]
    fn size_and_count_limits() {
        let mut h = History::default();
        assert!(!h.push(1, &vec![b'a'; MAX_TEXT + 1]));
        for i in 0..110 {
            assert!(h.push(1, i.to_string().as_bytes()));
        }
        assert_eq!(h.clips.len(), MAX_ITEMS);
    }
    #[test]
    fn image_total_budget() {
        let mut h = History::default();
        for i in 0..5 {
            let mut b = vec![i; MAX_IMAGE];
            b[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
            assert!(h.push(2, &b));
        }
        assert_eq!(h.clips.len(), 4);
        assert_eq!(h.total, MAX_TOTAL);
    }
    #[test]
    fn file_roundtrip_and_corruption() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("clara-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("history");
        let mut h = History::default();
        assert!(h.push(1, "Hello ☕".as_bytes()));
        assert!(h.push(2, b"\x89PNG\r\n\x1a\nexample"));
        h.write(&p).unwrap();
        let x = History::read(&p).unwrap();
        assert_eq!(x.clips, h.clips);
        assert_eq!(p.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        fs::write(&p, b"CLARA\x01\x02\xff\xff\xff\xff").unwrap();
        assert!(History::read(&p).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
