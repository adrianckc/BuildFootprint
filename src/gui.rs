//! Minimal Win32 UI; all capture buttons use the same validated core.
use crate::{
    session::{self, Exports, Profile},
    R,
};
use std::{cell::RefCell, ffi::c_void, ptr::null_mut};
type H = *mut c_void;
const WM_DESTROY: u32 = 2;
const WM_COMMAND: u32 = 0x111;
const WM_SETFONT: u32 = 0x30;
const WS_CHILD: u32 = 0x40000000;
const WS_VISIBLE: u32 = 0x10000000;
const WS_TABSTOP: u32 = 0x10000;
const WS_BORDER: u32 = 0x800000;
#[repr(C)]
struct Class {
    style: u32,
    proc: Option<unsafe extern "system" fn(H, u32, usize, isize) -> isize>,
    cls_extra: i32,
    wnd_extra: i32,
    instance: H,
    icon: H,
    cursor: H,
    bg: H,
    menu: *const u16,
    name: *const u16,
}
#[repr(C)]
#[derive(Default)]
struct Msg {
    hwnd: H,
    msg: u32,
    w: usize,
    l: isize,
    time: u32,
    x: i32,
    y: i32,
    private: u32,
}
#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(c: *const Class) -> u16;
    fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: H,
        menu: H,
        inst: H,
        param: H,
    ) -> H;
    fn ShowWindow(h: H, cmd: i32) -> i32;
    fn UpdateWindow(h: H) -> i32;
    fn DefWindowProcW(h: H, msg: u32, w: usize, l: isize) -> isize;
    fn PostQuitMessage(exit: i32);
    fn GetMessageW(m: *mut Msg, h: H, a: u32, b: u32) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn SendMessageW(h: H, msg: u32, w: usize, l: isize) -> isize;
    fn GetWindowTextLengthW(h: H) -> i32;
    fn GetWindowTextW(h: H, s: *mut u16, len: i32) -> i32;
    fn SetWindowTextW(h: H, s: *const u16) -> i32;
    fn LoadCursorW(instance: H, cursor: *const u16) -> H;
    fn IsDialogMessageW(h: H, m: *mut Msg) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(p: *const u16) -> H;
}
#[link(name = "gdi32")]
extern "system" {
    fn GetStockObject(n: i32) -> H;
}
fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn set(h: H, s: &str) {
    unsafe {
        SetWindowTextW(h, w(s).as_ptr());
    }
}
fn get(h: H) -> String {
    unsafe {
        let size = GetWindowTextLengthW(h).clamp(0, 32767);
        let mut a = vec![0u16; size as usize + 1];
        let n = GetWindowTextW(h, a.as_mut_ptr(), size + 1).max(0) as usize;
        String::from_utf16_lossy(&a[..n]).trim().to_string()
    }
}
struct Ui {
    parent: H,
    instance: H,
    fields: [H; 11],
    receipt: H,
    status: H,
}
thread_local! {static STATE:RefCell<Option<Ui>>=const{RefCell::new(None)};}
impl Ui {
    fn add(
        &self,
        class: &str,
        name: &str,
        style: u32,
        origin: (i32, i32),
        xy: (i32, i32),
        id: usize,
    ) -> H {
        unsafe {
            let h = CreateWindowExW(
                0,
                w(class).as_ptr(),
                w(name).as_ptr(),
                style | WS_CHILD | WS_VISIBLE,
                origin.0,
                origin.1,
                xy.0,
                xy.1,
                self.parent,
                id as H,
                self.instance,
                null_mut(),
            );
            SendMessageW(h, WM_SETFONT, GetStockObject(17) as usize, 1);
            h
        }
    }
    fn profile(&self) -> Profile {
        let s = |i: usize| get(self.fields[i]);
        Profile {
            scope: s(1),
            disk: s(2),
            vhd: s(3),
            engine_id: s(5),
            engine_api: s(6),
            engine_store: s(7),
            builder_id: s(9),
        }
    }
    fn load(&self, p: &Profile) {
        for (i, v) in [
            (1, &p.scope),
            (2, &p.disk),
            (3, &p.vhd),
            (5, &p.engine_id),
            (6, &p.engine_api),
            (7, &p.engine_store),
            (9, &p.builder_id),
        ] {
            set(self.fields[i], v)
        }
    }
    fn exports(&self) -> Exports {
        Exports {
            engine: get(self.fields[4]),
            builder: get(self.fields[8]),
        }
    }
    fn reset_exports(&self) {
        set(self.fields[4], "");
        set(self.fields[8], "");
    }
    fn command(&mut self, id: usize) -> R<String> {
        let ws = get(self.fields[0]);
        let p = self.profile();
        let exp = self.exports();
        let current = get(self.receipt);
        match id{
  100=>{session::save_profile(&ws,&p)?;Ok("Saved a new private profile. Existing profiles are not overwritten.".into())},
  101=>{let pr=session::load_profile(&ws,&p.scope)?;self.load(&pr);self.reset_exports();Ok("Profile loaded. Select fresh optional exports.".into())},
  102=>{let id=session::begin(&ws,&p,&exp)?;set(self.receipt,&id);self.reset_exports();Ok(format!("Baseline recorded: {id}\r\nRun your build normally. After it finishes, optionally enter new exports, then Finish receipt."))},
  103=>{let dir=session::finish(&ws,&current,&p,&exp)?;self.reset_exports();Ok(format!("Completed. Open receipt.html inside:\r\n{}\r\nshare.html and share.json omit local identifiers; review usage values before sharing.",dir.display()))},
  104=>{let pr=session::resume_profile(&ws,&current)?;self.load(&pr);self.reset_exports();Ok("Receipt settings restored. Choose fresh after-exports (optional), then Finish.".into())},
  105=>{let history=session::history(&ws)?;Ok(if history.is_empty(){"No receipts in this workspace.".into()}else{history.join("\r\n")})},
  _=>Ok("Start capture only after choosing a workspace and local disk. Live Docker is blocked.".into())
 }
    }
}
unsafe extern "system" fn wnd(h: H, m: u32, wp: usize, lp: isize) -> isize {
    if m == WM_DESTROY {
        PostQuitMessage(0);
        return 0;
    }
    if m == WM_COMMAND && wp >> 16 == 0 {
        STATE.with(|s| {
            if let Some(ui) = s.borrow_mut().as_mut() {
                let result = ui.command(wp & 0xffff);
                set(
                    ui.status,
                    &result.unwrap_or_else(|e| format!("Action not completed: {e}")),
                );
            }
        });
        return 0;
    }
    DefWindowProcW(h, m, wp, lp)
}
pub fn open(workspace: Option<&str>) -> R<()> {
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let class = w("BuildFootprintNativeReceipt");
        let c = Class {
            style: 0,
            proc: Some(wnd),
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: null_mut(),
            cursor: LoadCursorW(null_mut(), 32512usize as *const u16),
            bg: 16usize as H,
            menu: std::ptr::null(),
            name: class.as_ptr(),
        };
        if RegisterClassW(&c) == 0 {
            return Err("could not register GUI".into());
        }
        let h = CreateWindowExW(
            0,
            class.as_ptr(),
            w("BuildFootprint 0.2.0 Preview - Local receipt").as_ptr(),
            0x00c00000 | 0x00080000 | 0x00020000,
            80,
            50,
            900,
            695,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if h.is_null() {
            return Err("could not create GUI".into());
        }
        let mut ui = Ui {
            parent: h,
            instance,
            fields: [null_mut(); 11],
            receipt: null_mut(),
            status: null_mut(),
        };
        ui.add(
            "STATIC",
            "BUILD FOOTPRINT  |  Observe before and after, never sum overlapping storage layers.",
            0,
            (20, 15),
            (850, 24),
            0,
        );
        ui.add("STATIC","Choose an existing private workspace. No Docker/WSL startup, file-content scan or network.",0,(20,40),(850,24),0);
        let labels = [
            ("Workspace folder", workspace.unwrap_or(""), 86),
            ("Scope / profile ID", "my-build", 118),
            ("Windows local disk / folder", "", 150),
            ("VHD/VHDX path (optional)", "", 182),
            ("Fresh Engine export path", "", 214),
            ("Engine alias (optional)", "", 246),
            ("API version (1.57 or cli)", "", 278),
            ("Store (classic/containerd/unknown)", "", 310),
            ("Fresh Buildx export path", "", 342),
            ("Builder alias (optional)", "", 374),
        ];
        for (i, (label, text, y)) in labels.into_iter().enumerate() {
            ui.add("STATIC", label, 0, (20, y + 4), (230, 24), 0);
            ui.fields[i] = ui.add(
                "EDIT",
                text,
                WS_BORDER | WS_TABSTOP | 0x80,
                (260, y),
                (600, 25),
                200 + i,
            );
        }
        ui.add(
            "STATIC",
            "Receipt ID (select from history)",
            0,
            (20, 414),
            (235, 22),
            0,
        );
        ui.receipt = ui.add(
            "EDIT",
            "",
            WS_BORDER | WS_TABSTOP | 0x80,
            (260, 410),
            (600, 25),
            220,
        );
        for (i, (name, x, y, width)) in [
            ("Save profile", 20, 454, 125),
            ("Load profile", 152, 454, 125),
            ("Start receipt", 286, 454, 147),
            ("Finish receipt", 440, 454, 147),
            ("Resume receipt", 594, 454, 137),
            ("History", 738, 454, 122),
        ]
        .into_iter()
        .enumerate()
        {
            ui.add("BUTTON", name, WS_TABSTOP, (x, y), (width, 32), 100 + i);
        }
        ui.status=ui.add("EDIT","Ready. Optional imports are files you obtained separately. Inputs clear after each capture so old exports are not silently reused.",WS_BORDER|WS_TABSTOP|0x4|0x800|0x40|0x200000,(20,505),(840,128),230);
        STATE.with(|s| *s.borrow_mut() = Some(ui));
        ShowWindow(h, 4);
        UpdateWindow(h);
        let mut msg = Msg::default();
        loop {
            let found = GetMessageW(&mut msg, null_mut(), 0, 0);
            if found < 0 {
                return Err("GUI message loop failed".into());
            }
            if found == 0 {
                break;
            }
            if IsDialogMessageW(h, &mut msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        STATE.with(|s| *s.borrow_mut() = None);
        Ok(())
    }
}
