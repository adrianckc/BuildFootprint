use crate::model::{LIMIT, R};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};
pub fn path(p: &str, new: bool) -> R<PathBuf> {
    if p.is_empty() {
        return Err("empty path".into());
    }
    #[cfg(windows)]
    {
        let s = p.replace('/', "\\");
        let c = s.as_bytes();
        if s.starts_with("\\")
            || s.contains(':')
                && !(c.len() >= 3
                    && c[0].is_ascii_alphabetic()
                    && c[1] == b':'
                    && c[2] == b'\\'
                    && !s[2..].contains(':'))
        {
            return Err(
                "UNC, mapped, device, ADS and drive-relative paths are not supported".into(),
            );
        }
        for part in s
            .split('\\')
            .filter(|v| !v.is_empty() && !v.ends_with(':') && *v != ".")
        {
            let name = part
                .split('.')
                .next()
                .unwrap_or("")
                .trim_end()
                .to_uppercase();
            if part.ends_with([' ', '.'])
                || part.contains(['*', '?', '<', '>', '|', '"'])
                || ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&name.as_str())
                || ((name.starts_with("COM") || name.starts_with("LPT"))
                    && name.chars().nth(3).is_some_and(|x| x.is_numeric()))
            {
                return Err("unsupported Windows pathname".into());
            }
        }
    }
    if Path::new(p)
        .components()
        .any(|x| matches!(x, Component::ParentDir))
    {
        return Err("use a path without parent traversal".into());
    }
    let abs = std::path::absolute(p).map_err(|_| "cannot resolve local path")?;
    #[cfg(windows)]
    windows::fixed(&abs)?;
    let mut walk = PathBuf::new();
    for seg in abs.components() {
        walk.push(seg);
        if !(walk.is_absolute()) {
            continue;
        }
        if new && walk == abs {
            continue;
        }
        let m = fs::symlink_metadata(&walk).map_err(|_| "path absent or inaccessible")?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if m.file_attributes() & 0x400 != 0 {
                return Err("reparse paths are not followed".into());
            }
        }
        if m.file_type().is_symlink() {
            return Err("symlink paths are not followed".into());
        }
    }
    Ok(abs)
}
pub fn read_bytes(p: &str) -> R<Vec<u8>> {
    let p = path(p, false)?;
    #[cfg(windows)]
    let f: File = {
        use std::os::windows::fs::OpenOptionsExt;
        OpenOptions::new()
            .read(true)
            .custom_flags(0x00200000)
            .open(&p)
            .map_err(|_| "cannot open input")?
    };
    #[cfg(not(windows))]
    let f = File::open(&p).map_err(|_| "cannot open input")?;
    let m = f.metadata().map_err(|_| "input unavailable")?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return Err("input reparse handle refused".into());
        }
    }
    if !m.is_file() || m.len() > LIMIT {
        return Err("input must be a regular file of at most 8 MiB".into());
    }
    let mut s = Vec::new();
    f.take(LIMIT + 1)
        .read_to_end(&mut s)
        .map_err(|_| "cannot read input")?;
    if s.len() as u64 > LIMIT {
        return Err("input exceeded limit".into());
    }
    Ok(s)
}
pub fn read(p: &str) -> R<String> {
    let text = String::from_utf8(read_bytes(p)?).map_err(|_| "expected UTF-8 input")?;
    Ok(text.trim_start_matches('\u{feff}').to_owned())
}
pub fn save(p: &str, s: &str) -> R<()> {
    let p = path(p, true)?;
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(p)
        .map_err(|_| {
            "could not create output (must be a new file in an existing local directory)"
        })?;
    f.write_all(s.as_bytes())
        .and_then(|_| f.sync_all())
        .map_err(|_| "write failed; output may be incomplete".into())
}
#[cfg(windows)]
pub mod windows {
    use super::*;
    use crate::model::Vhd;
    use std::{
        ffi::c_void,
        mem::size_of,
        os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
    };
    fn wide(p: &Path) -> Vec<u16> {
        p.as_os_str().encode_wide().chain([0]).collect()
    }
    #[repr(C)]
    #[derive(Default)]
    struct StdInfo {
        alloc: i64,
        end: i64,
        links: u32,
        delete: u8,
        dir: u8,
    }
    #[repr(C)]
    #[derive(Default)]
    struct Compress {
        size: i64,
        format: u16,
        unit: u8,
        chunk: u8,
        cluster: u8,
        pad: [u8; 3],
    }
    #[repr(C)]
    #[derive(Default)]
    struct ByHandle {
        attr: u32,
        created: [u32; 2],
        access: [u32; 2],
        write: [u32; 2],
        vol: u32,
        size_hi: u32,
        size_lo: u32,
        links: u32,
        index_hi: u32,
        index_lo: u32,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetDriveTypeW(p: *const u16) -> u32;
        fn GetVolumeNameForVolumeMountPointW(p: *const u16, buf: *mut u16, n: u32) -> i32;
        fn GetDiskFreeSpaceExW(
            p: *const u16,
            available: *mut u64,
            total: *mut u64,
            free: *mut u64,
        ) -> i32;
        fn GetFileInformationByHandle(h: *mut c_void, o: *mut ByHandle) -> i32;
        fn GetFileInformationByHandleEx(h: *mut c_void, class: i32, o: *mut c_void, n: u32) -> i32;
    }
    fn root(p: &Path) -> R<PathBuf> {
        use std::path::Prefix;
        match p.components().next() {
            Some(Component::Prefix(x)) => match x.kind() {
                Prefix::Disk(l) => Ok(PathBuf::from(format!("{}:\\", l as char))),
                _ => Err("expected local drive letter".into()),
            },
            _ => Err("missing local drive letter".into()),
        }
    }
    pub fn fixed(p: &Path) -> R<()> {
        let r = wide(&root(p)?);
        if matches!(unsafe { GetDriveTypeW(r.as_ptr()) }, 2 | 3) {
            Ok(())
        } else {
            Err("expected local fixed or removable disk, not a network drive".into())
        }
    }
    pub fn host(s: &str) -> R<(String, u64)> {
        let p = path(s, false)?;
        if !p.is_dir() {
            return Err("--disk must name a local directory or drive root".into());
        }
        let r = wide(&root(&p)?);
        let mut b = [0u16; 128];
        if unsafe { GetVolumeNameForVolumeMountPointW(r.as_ptr(), b.as_mut_ptr(), 128) } == 0 {
            return Err("cannot identify selected volume".into());
        }
        let guid = String::from_utf16_lossy(&b)
            .split('{')
            .nth(1)
            .and_then(|s| s.split('}').next())
            .filter(|s| s.len() == 36)
            .ok_or("invalid volume identity")?
            .to_string();
        let mut free = 0;
        if unsafe {
            GetDiskFreeSpaceExW(
                wide(&p).as_ptr(),
                &mut free,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        } == 0
        {
            return Err("cannot measure selected disk".into());
        }
        Ok((guid, free))
    }
    pub fn vhd(s: &str, disk: &str) -> R<Vhd> {
        let raw = Path::new(s);
        let ext = raw
            .extension()
            .and_then(|x| x.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext != "vhd" && ext != "vhdx" {
            return Err("--vhd expects a .vhd or .vhdx file".into());
        }
        let abs = std::path::absolute(raw).map_err(|_| "cannot resolve VHD path")?;
        let parent = abs
            .parent()
            .ok_or("no VHD parent")?
            .to_str()
            .ok_or("invalid VHD path")?;
        let (id, _) = host(parent)?;
        if id != disk {
            return Err("VHD must be on the selected host volume".into());
        }
        let empty = Vhd {
            identity: None,
            length: None,
            allocated: None,
        };
        path(s, true)?;
        let meta = match fs::symlink_metadata(&abs) {
            Ok(m) => m,
            Err(_) => return Ok(empty),
        };
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 || meta.file_type().is_symlink() {
            return Err("VHD reparse path refused".into());
        }
        if !meta.is_file() {
            return Err("VHD path is not a regular file".into());
        }
        let p = path(s, false)?;
        // FILE_READ_ATTRIBUTES only; no contents, mount, exclusive lock, or write access.
        let Ok(f) = OpenOptions::new()
            .access_mode(0x80)
            .share_mode(7)
            .custom_flags(0x00200000)
            .open(p)
        else {
            return Ok(empty);
        };
        let h = f.as_raw_handle();
        let mut i = ByHandle::default();
        if unsafe { GetFileInformationByHandle(h, &mut i) } == 0 || (i.attr & (0x400 | 0x10)) != 0 {
            return Ok(empty);
        }
        let handle_id = ((i.index_hi as u64) << 32) | i.index_lo as u64;
        if handle_id == 0 {
            return Ok(empty);
        }
        let mut std = StdInfo::default();
        let mut cmp = Compress::default();
        let allocated = if i.attr & (0x200 | 0x800) != 0 {
            if unsafe {
                GetFileInformationByHandleEx(
                    h,
                    8,
                    (&mut cmp as *mut Compress).cast(),
                    size_of::<Compress>() as u32,
                )
            } != 0
            {
                u64::try_from(cmp.size).ok()
            } else {
                None
            }
        } else if unsafe {
            GetFileInformationByHandleEx(
                h,
                1,
                (&mut std as *mut StdInfo).cast(),
                size_of::<StdInfo>() as u32,
            )
        } != 0
        {
            u64::try_from(std.alloc).ok()
        } else {
            None
        };
        Ok(Vhd {
            identity: Some(format!(
                "{:08x}-{:016x}-{:08x}{:08x}",
                i.vol, handle_id, i.created[1], i.created[0]
            )),
            length: Some(((i.size_hi as u64) << 32) | i.size_lo as u64),
            allocated,
        })
    }
}
