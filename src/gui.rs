//! Native Windows local receipt UI: bilingual controls, accessible built-in
//! edits and buttons, selectable theme/zoom, DPI-scaled scrollable layout.
use crate::{
    session::{self, Exports, Profile},
    R,
};
use std::{cell::RefCell, ffi::c_void, ptr::null_mut};
type H = *mut c_void;
const WM_DESTROY: u32 = 2;
const WM_SIZE: u32 = 5;
const WM_ERASEBKGND: u32 = 0x14;
const WM_DRAWITEM: u32 = 0x2b;
const WM_SETFONT: u32 = 0x30;
const WM_COMMAND: u32 = 0x111;
const WM_VSCROLL: u32 = 0x115;
const WM_CTLCOLORSTATIC: u32 = 0x138;
const WM_CTLCOLOREDIT: u32 = 0x133;
const WM_MOUSEWHEEL: u32 = 0x20a;
const WM_DPICHANGED: u32 = 0x2e0;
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
#[derive(Default, Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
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
#[repr(C)]
struct DrawItem {
    control_type: u32,
    id: u32,
    item_id: u32,
    action: u32,
    state: u32,
    hwnd: H,
    dc: H,
    rect: Rect,
    item_data: usize,
}
#[repr(C)]
struct Scroll {
    size: u32,
    mask: u32,
    min: i32,
    max: i32,
    page: u32,
    pos: i32,
    track: i32,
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
    fn SetProcessDpiAwarenessContext(context: H) -> i32;
    fn GetDpiForWindow(h: H) -> u32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn GetClientRect(h: H, r: *mut Rect) -> i32;
    fn MoveWindow(h: H, x: i32, y: i32, w: i32, hgt: i32, repaint: i32) -> i32;
    fn SetWindowPos(h: H, after: H, x: i32, y: i32, w: i32, hgt: i32, flags: u32) -> i32;
    fn SetScrollInfo(h: H, bar: i32, s: *const Scroll, redraw: i32) -> i32;
    fn FillRect(dc: H, r: *const Rect, brush: H) -> i32;
    fn FrameRect(dc: H, r: *const Rect, brush: H) -> i32;
    fn DrawTextW(dc: H, text: *const u16, len: i32, r: *mut Rect, format: u32) -> i32;
    fn DrawFocusRect(dc: H, r: *const Rect) -> i32;
    fn InvalidateRect(h: H, r: *const Rect, erase: i32) -> i32;
    fn GetDlgCtrlID(h: H) -> i32;
    fn GetFocus() -> H;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(p: *const u16) -> H;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(c: u32) -> H;
    fn DeleteObject(h: H) -> i32;
    fn GetStockObject(n: i32) -> H;
    fn CreateFontW(
        height: i32,
        width: i32,
        esc: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch: u32,
        name: *const u16,
    ) -> H;
    fn SetTextColor(dc: H, c: u32) -> u32;
    fn SetBkColor(dc: H, c: u32) -> u32;
    fn SetBkMode(dc: H, mode: i32) -> i32;
    fn SelectObject(dc: H, h: H) -> H;
}
#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(h: H, attribute: u32, value: *const c_void, size: u32) -> i32;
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
const fn rgb(r: u32, g: u32, b: u32) -> u32 {
    r | (g << 8) | (b << 16)
}
#[derive(Clone, Copy)]
struct Colors {
    bg: u32,
    edit: u32,
    text: u32,
    accent: u32,
    accent_text: u32,
    border: u32,
}
fn palette(dark: bool) -> Colors {
    if dark {
        Colors {
            bg: rgb(22, 33, 39),
            edit: rgb(34, 48, 57),
            text: rgb(228, 239, 240),
            accent: rgb(119, 225, 186),
            accent_text: rgb(19, 42, 39),
            border: rgb(102, 132, 140),
        }
    } else {
        Colors {
            bg: rgb(238, 245, 243),
            edit: rgb(255, 255, 255),
            text: rgb(22, 52, 50),
            accent: rgb(15, 105, 83),
            accent_text: rgb(255, 255, 255),
            border: rgb(105, 143, 137),
        }
    }
}
struct Brushes {
    bg: H,
    edit: H,
    accent: H,
    border: H,
}
impl Brushes {
    fn new(c: Colors) -> Self {
        unsafe {
            Self {
                bg: CreateSolidBrush(c.bg),
                edit: CreateSolidBrush(c.edit),
                accent: CreateSolidBrush(c.accent),
                border: CreateSolidBrush(c.border),
            }
        }
    }
}
impl Drop for Brushes {
    fn drop(&mut self) {
        unsafe {
            for h in [self.bg, self.edit, self.accent, self.border] {
                if !h.is_null() {
                    DeleteObject(h);
                }
            }
        }
    }
}
#[derive(Clone, Copy)]
struct Control {
    h: H,
    x: i32,
    y: i32,
    w: i32,
    hgt: i32,
}
const LABELS: [(&str, &str); 10] = [
    ("Workspace folder", "私人紀錄資料夾"),
    ("Scope / profile ID", "工作 / 設定代號"),
    ("Windows local disk / folder", "Windows 本機磁碟 / 資料夾"),
    ("VHD/VHDX path (optional)", "VHD/VHDX 路徑（可選）"),
    ("Fresh Engine export path", "最新 Engine 匯出檔路徑"),
    ("Engine alias (optional)", "Engine 代號（可選）"),
    ("API version (1.57 or cli)", "API 版本（1.57 或 cli）"),
    (
        "Store (classic/containerd/unknown)",
        "Storage backend（原名稱）",
    ),
    ("Fresh Buildx export path", "最新 Buildx 匯出檔路徑"),
    ("Builder alias (optional)", "Builder 代號（可選）"),
];
const BUTTONS: [(&str, &str); 9] = [
    ("Save profile", "儲存設定"),
    ("Load profile", "讀取設定"),
    ("Start receipt", "開始紀錄"),
    ("Finish receipt", "完成紀錄"),
    ("Resume receipt", "接續紀錄"),
    ("History", "歷史紀錄"),
    ("Verify receipt", "驗證紀錄"),
    ("繁中 / English", "English / 繁中"),
    ("Dark / Light", "深色 / 淺色"),
];
struct Ui {
    parent: H,
    instance: H,
    fields: [H; 10],
    labels: [H; 10],
    buttons: [H; 9],
    title: H,
    subtitle: H,
    rlabel: H,
    receipt: H,
    status: H,
    controls: Vec<Control>,
    zh: bool,
    dark: bool,
    dpi: u32,
    zoom: u32,
    font: H,
    brushes: Brushes,
    colors: Colors,
    scale: f64,
    scroll: i32,
    height: i32,
    viewport: i32,
}
thread_local! {static STATE:RefCell<Option<Ui>>=const{RefCell::new(None)};}
impl Drop for Ui {
    fn drop(&mut self) {
        if !self.font.is_null() {
            unsafe {
                DeleteObject(self.font);
            }
        }
    }
}
impl Ui {
    fn tr<'a>(&self, en: &'a str, zh: &'a str) -> &'a str {
        if self.zh {
            zh
        } else {
            en
        }
    }
    fn add(
        &mut self,
        class: &str,
        name: &str,
        style: u32,
        origin: (i32, i32),
        xy: (i32, i32),
        id: usize,
    ) -> R<H> {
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
            if h.is_null() {
                return Err("GUI control could not be created".into());
            }
            self.controls.push(Control {
                h,
                x: origin.0,
                y: origin.1,
                w: xy.0,
                hgt: xy.1,
            });
            Ok(h)
        }
    }
    fn translate(&self) {
        set(
            self.title,
            self.tr(
                "BUILDFOOTPRINT  |  Storage receipts",
                "BUILDFOOTPRINT  |  磁碟變化紀錄",
            ),
        );
        set(
            self.subtitle,
            self.tr(
                "Offline only. Observe changes; never add overlapping storage layers.",
                "只支援離線紀錄：觀察變化，不可將重疊層數字相加。",
            ),
        );
        set(
            self.rlabel,
            self.tr("Receipt ID (from history)", "紀錄代號（從歷史紀錄）"),
        );
        for (i, (en, zh)) in LABELS.iter().enumerate() {
            set(self.labels[i], self.tr(en, zh))
        }
        for (i, (en, zh)) in BUTTONS.iter().enumerate() {
            set(self.buttons[i], self.tr(en, zh))
        }
    }
    fn theme(&mut self) {
        self.colors = palette(self.dark);
        self.brushes = Brushes::new(self.colors);
        unsafe {
            let value = self.dark as i32;
            DwmSetWindowAttribute(self.parent, 20, (&value as *const i32).cast(), 4);
            InvalidateRect(self.parent, std::ptr::null(), 1);
            for c in &self.controls {
                InvalidateRect(c.h, std::ptr::null(), 1);
            }
        }
    }
    fn layout(&mut self) {
        unsafe {
            let mut r = Rect::default();
            GetClientRect(self.parent, &mut r);
            let width = (r.right - r.left).max(1);
            let height = (r.bottom - r.top).max(1);
            let asked = self.dpi as f64 / 96.0 * self.zoom as f64 / 100.0;
            let scale = asked.min((width as f64 / 880.).max(0.25));
            let size_changed = (self.scale - scale).abs() > 0.001 || self.font.is_null();
            self.scale = scale;
            if size_changed {
                let new = CreateFontW(
                    -(15.0 * scale).round().max(8.) as i32,
                    0,
                    0,
                    0,
                    400,
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    5,
                    0,
                    w("Segoe UI").as_ptr(),
                );
                let font = if new.is_null() {
                    GetStockObject(17)
                } else {
                    new
                };
                for c in &self.controls {
                    SendMessageW(c.h, WM_SETFONT, font as usize, 1);
                }
                if !self.font.is_null() {
                    DeleteObject(self.font);
                }
                self.font = new;
            }
            self.height = self.px(612);
            self.viewport = height;
            self.scroll = self.scroll.clamp(0, (self.height - height).max(0));
            let info = Scroll {
                size: std::mem::size_of::<Scroll>() as u32,
                mask: 7,
                min: 0,
                max: self.height.saturating_sub(1),
                page: height as u32,
                pos: self.scroll,
                track: 0,
            };
            SetScrollInfo(self.parent, 1, &info, 1);
            for c in &self.controls {
                MoveWindow(
                    c.h,
                    self.px(c.x),
                    self.px(c.y) - self.scroll,
                    self.px(c.w),
                    self.px(c.hgt),
                    1,
                );
            }
            InvalidateRect(self.parent, std::ptr::null(), 1);
        }
    }
    fn px(&self, x: i32) -> i32 {
        (x as f64 * self.scale).round() as i32
    }
    fn scroll_to(&mut self, value: i32) {
        self.scroll = value;
        self.layout()
    }
    fn ensure_focus(&mut self) {
        let h = unsafe { GetFocus() };
        if let Some(c) = self.controls.iter().find(|c| c.h == h) {
            let top = self.px(c.y);
            let bottom = top + self.px(c.hgt);
            if top < self.scroll {
                self.scroll_to(top)
            } else if bottom > self.scroll + self.viewport {
                self.scroll_to(bottom - self.viewport)
            }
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
    fn ready(&self) -> &str {
        self.tr("Ready. Set your workspace and disk. Supply fresh optional exports; no Docker or WSL is started.","準備就緒。選擇私人紀錄資料夾及磁碟。可提供最新匯出檔；不會啟動 Docker 或 WSL。")
    }
    fn command(&mut self, id: usize) -> R<String> {
        if id == 107 {
            self.zh = !self.zh;
            self.translate();
            return Ok(self.ready().into());
        }
        if id == 108 {
            self.dark = !self.dark;
            self.theme();
            return Ok(self.ready().into());
        }
        let ws = get(self.fields[0]);
        let p = self.profile();
        let exp = self.exports();
        let current = get(self.receipt);
        match id {
            100 => {
                session::save_profile(&ws, &p)?;
                Ok(self
                    .tr(
                        "Saved a new private profile. Existing profiles are not overwritten.",
                        "已儲存新私人設定，不會覆蓋舊設定。",
                    )
                    .into())
            }
            101 => {
                let pr = session::load_profile(&ws, &p.scope)?;
                self.load(&pr);
                self.reset_exports();
                Ok(self
                    .tr(
                        "Profile loaded. Select fresh optional exports.",
                        "已讀取設定，可選擇最新匯出檔。",
                    )
                    .into())
            }
            102 => {
                let id = session::begin(&ws, &p, &exp)?;
                set(self.receipt, &id);
                self.reset_exports();
                Ok(format!("{}: {id}\r\n{}",self.tr("Baseline recorded","已建立起始紀錄"),self.tr("Run your build normally. After it finishes, optionally enter new exports, then Finish receipt.","如常執行工作，完成後可輸入最新匯出檔，再按完成紀錄。")))
            }
            103 => {
                let dir = session::finish(&ws, &current, &p, &exp)?;
                self.reset_exports();
                Ok(format!(
                    "{}\r\n{}\r\n{}",
                    self.tr(
                        "Completed. Open receipt.html inside:",
                        "已完成。在以下資料夾開啟 receipt.html："
                    ),
                    dir.display(),
                    self.tr(
                        "Review share.html and share.json before sharing.",
                        "分享前先檢查 share.html 及 share.json。"
                    )
                ))
            }
            104 => {
                let pr = session::resume_profile(&ws, &current)?;
                self.load(&pr);
                self.reset_exports();
                Ok(self.tr("Receipt settings restored. Choose fresh after-exports (optional), then Finish.","已恢復原設定，可選擇完成後的匯出檔，再按完成紀錄。").into())
            }
            105 => {
                let history = session::history(&ws)?;
                Ok(if history.is_empty() {
                    self.tr("No receipts in this workspace.", "此資料夾沒有紀錄。")
                        .into()
                } else {
                    if self.zh {
                        history
                            .join("\r\n")
                            .replace(
                                "saved outputs / manifest present (unverified)",
                                "已完成 / 有校驗清單（尚未驗證）",
                            )
                            .replace(
                                "saved outputs / legacy or unsealed",
                                "已完成檔案 / 舊格式或未封存",
                            )
                            .replace(
                                "baseline present / manifest present (unverified)",
                                "起始紀錄 / 有校驗清單（尚未驗證）",
                            )
                            .replace(
                                "baseline present / legacy or unsealed",
                                "起始紀錄 / 舊格式或未封存",
                            )
                            .replace("incomplete outputs", "輸出未完成")
                            .replace("incomplete", "未完成")
                    } else {
                        history.join("\r\n")
                    }
                })
            }
            106 => {
                let result = session::verify_selected(&ws, &current)?;
                Ok(if self.zh {
                    format!("SHA-256 自檢完成（不代表認證）。\r\n{result}")
                } else {
                    result.into()
                })
            }
            _ => Ok(self.ready().into()),
        }
    }
    fn colors_for(&self, dc: H, control: H, message: u32) -> H {
        unsafe {
            let edit = message == WM_CTLCOLOREDIT || GetDlgCtrlID(control) == 230;
            SetTextColor(dc, self.colors.text);
            SetBkColor(
                dc,
                if edit {
                    self.colors.edit
                } else {
                    self.colors.bg
                },
            );
            if edit {
                self.brushes.edit
            } else {
                self.brushes.bg
            }
        }
    }
    fn draw(&self, i: &DrawItem) {
        unsafe {
            let active = i.id == 102 || i.id == 103;
            let brush = if active {
                self.brushes.accent
            } else {
                self.brushes.edit
            };
            FillRect(i.dc, &i.rect, brush);
            FrameRect(i.dc, &i.rect, self.brushes.border);
            let old = if self.font.is_null() {
                SelectObject(i.dc, GetStockObject(17))
            } else {
                SelectObject(i.dc, self.font)
            };
            SetTextColor(
                i.dc,
                if active {
                    self.colors.accent_text
                } else {
                    self.colors.text
                },
            );
            SetBkMode(i.dc, 1);
            let mut rect = i.rect;
            rect.left += 2;
            rect.right -= 2;
            let label = w(&get(i.hwnd));
            DrawTextW(
                i.dc,
                label.as_ptr(),
                -1,
                &mut rect,
                1 | 4 | 0x20 | 0x800 | 0x40000,
            );
            if i.state & 0x10 != 0 {
                let mut r = i.rect;
                r.left += 3;
                r.top += 3;
                r.right -= 3;
                r.bottom -= 3;
                DrawFocusRect(i.dc, &r);
            }
            SelectObject(i.dc, old);
        }
    }
}
unsafe extern "system" fn wnd(h: H, m: u32, wp: usize, lp: isize) -> isize {
    if m == WM_DESTROY {
        PostQuitMessage(0);
        return 0;
    }
    if (m == WM_CTLCOLORSTATIC || m == WM_CTLCOLOREDIT) && wp != 0 {
        if let Some(brush) = STATE.with(|s| {
            s.try_borrow()
                .ok()
                .and_then(|o| o.as_ref().map(|ui| ui.colors_for(wp as H, lp as H, m)))
        }) {
            return brush as isize;
        }
    }
    if m == WM_ERASEBKGND
        && wp != 0
        && STATE.with(|s| {
            s.try_borrow().is_ok_and(|o| {
                o.as_ref().is_some_and(|ui| {
                    let mut r = Rect::default();
                    GetClientRect(h, &mut r);
                    FillRect(wp as H, &r, ui.brushes.bg);
                    true
                })
            })
        })
    {
        return 1;
    }
    if m == WM_DRAWITEM
        && lp != 0
        && STATE.with(|s| {
            s.try_borrow().is_ok_and(|o| {
                o.as_ref().is_some_and(|ui| {
                    ui.draw(&*(lp as *const DrawItem));
                    true
                })
            })
        })
    {
        return 1;
    }
    if m == WM_COMMAND && wp >> 16 == 0 && (100..=108).contains(&(wp & 0xffff)) {
        STATE.with(|s| {
            if let Ok(mut o) = s.try_borrow_mut() {
                if let Some(ui) = o.as_mut() {
                    let result = ui.command(wp & 0xffff).unwrap_or_else(|e| {
                        format!("{}: {e}", ui.tr("Action not completed", "操作未完成"))
                    });
                    set(ui.status, &result);
                }
            }
        });
        return 0;
    }
    if m == WM_SIZE {
        STATE.with(|s| {
            if let Ok(mut o) = s.try_borrow_mut() {
                if let Some(ui) = o.as_mut() {
                    ui.layout()
                }
            }
        });
        return 0;
    }
    if m == WM_VSCROLL || m == WM_MOUSEWHEEL {
        STATE.with(|s| {
            if let Ok(mut o) = s.try_borrow_mut() {
                if let Some(ui) = o.as_mut() {
                    let next = if m == WM_MOUSEWHEEL {
                        ui.scroll - ((wp >> 16) as i16 as i32) / 120 * ui.px(54)
                    } else {
                        match wp & 0xffff {
                            0 => ui.scroll - ui.px(26),
                            1 => ui.scroll + ui.px(26),
                            2 => ui.scroll - ui.viewport,
                            3 => ui.scroll + ui.viewport,
                            4 | 5 => (wp >> 16) as i32,
                            6 => 0,
                            7 => ui.height,
                            _ => ui.scroll,
                        }
                    };
                    ui.scroll_to(next)
                }
            }
        });
        return 0;
    }
    if m == WM_DPICHANGED {
        STATE.with(|s| {
            if let Ok(mut o) = s.try_borrow_mut() {
                if let Some(ui) = o.as_mut() {
                    ui.dpi = (wp as u32 & 0xffff).max(96);
                    if lp != 0 {
                        let r = &*(lp as *const Rect);
                        SetWindowPos(
                            h,
                            null_mut(),
                            r.left,
                            r.top,
                            r.right - r.left,
                            r.bottom - r.top,
                            0x14,
                        );
                    }
                    ui.layout();
                }
            }
        });
        return 0;
    }
    DefWindowProcW(h, m, wp, lp)
}
fn dimensions(dpi: u32, zoom: u32, screen_width: i32, screen_height: i32) -> (i32, i32) {
    let scale = dpi as f64 / 96. * zoom as f64 / 100.;
    (
        (((920. * scale).round() as i32).min((screen_width - 60).max(460))),
        ((665. * scale).round() as i32).min((screen_height - 100).max(360)),
    )
}
pub fn open(
    workspace: Option<&str>,
    lang: Option<&str>,
    theme: Option<&str>,
    zoom: Option<&str>,
) -> R<()> {
    let zh = match lang.unwrap_or("en") {
        "en" => false,
        "zh-HK" => true,
        _ => return Err("language must be en or zh-HK".into()),
    };
    let dark = match theme.unwrap_or("light") {
        "light" => false,
        "dark" => true,
        _ => return Err("theme must be light or dark".into()),
    };
    let zoom = match zoom.unwrap_or("100") {
        "100" => 100,
        "125" => 125,
        "150" => 150,
        "200" => 200,
        _ => return Err("zoom must be 100, 125, 150 or 200".into()),
    };
    unsafe {
        SetProcessDpiAwarenessContext(-4isize as H);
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
            bg: null_mut(),
            menu: std::ptr::null(),
            name: class.as_ptr(),
        };
        if RegisterClassW(&c) == 0 {
            return Err("could not register GUI".into());
        }
        let h = CreateWindowExW(
            0,
            class.as_ptr(),
            w("BuildFootprint 1.0.0 - Offline receipt").as_ptr(),
            0x00cf0000 | 0x00200000,
            40,
            40,
            920,
            665,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if h.is_null() {
            return Err("could not create GUI".into());
        }
        let dpi = GetDpiForWindow(h).max(96);
        let (width, height) = dimensions(dpi, zoom, GetSystemMetrics(0), GetSystemMetrics(1));
        SetWindowPos(h, null_mut(), 30, 30, width, height, 0x14);
        let colors = palette(dark);
        let mut ui = Ui {
            parent: h,
            instance,
            fields: [null_mut(); 10],
            labels: [null_mut(); 10],
            buttons: [null_mut(); 9],
            title: null_mut(),
            subtitle: null_mut(),
            rlabel: null_mut(),
            receipt: null_mut(),
            status: null_mut(),
            controls: Vec::new(),
            zh,
            dark,
            dpi,
            zoom,
            font: null_mut(),
            brushes: Brushes::new(colors),
            colors,
            scale: 1.,
            scroll: 0,
            height: 0,
            viewport: 0,
        };
        ui.title = ui.add("STATIC", "", 0, (18, 12), (840, 25), 300)?;
        ui.subtitle = ui.add("STATIC", "", 0, (18, 38), (840, 25), 301)?;
        for i in 0..10 {
            let y = 70 + 28 * i as i32;
            ui.labels[i] = ui.add("STATIC", "", 0, (18, y + 3), (246, 25), 310 + i)?;
            let initial = if i == 0 {
                workspace.unwrap_or("")
            } else if i == 1 {
                "my-build"
            } else {
                ""
            };
            ui.fields[i] = ui.add(
                "EDIT",
                initial,
                WS_BORDER | WS_TABSTOP | 0x80,
                (270, y),
                (585, 24),
                200 + i,
            )?;
        }
        ui.rlabel = ui.add("STATIC", "", 0, (18, 355), (246, 24), 320)?;
        ui.receipt = ui.add(
            "EDIT",
            "",
            WS_BORDER | WS_TABSTOP | 0x80,
            (270, 352),
            (585, 24),
            220,
        )?;
        for i in 0..6 {
            ui.buttons[i] = ui.add(
                "BUTTON",
                "",
                WS_TABSTOP | 0xb,
                (18 + 140 * i as i32, 392),
                (133, 32),
                100 + i,
            )?;
        }
        for i in 6..9 {
            ui.buttons[i] = ui.add(
                "BUTTON",
                "",
                WS_TABSTOP | 0xb,
                (18 + 140 * (i - 6) as i32, 430),
                (133, 32),
                100 + i,
            )?;
        }
        ui.status = ui.add(
            "EDIT",
            "",
            WS_BORDER | WS_TABSTOP | 0x4 | 0x800 | 0x40 | 0x200000,
            (18, 474),
            (837, 128),
            230,
        )?;
        ui.translate();
        set(ui.status, ui.ready());
        ui.theme();
        ui.layout();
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
            } else {
                STATE.with(|s| {
                    if let Ok(mut o) = s.try_borrow_mut() {
                        if let Some(ui) = o.as_mut() {
                            ui.ensure_focus();
                        }
                    }
                })
            }
        }
        STATE.with(|s| *s.borrow_mut() = None);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scaled_bounds() {
        assert_eq!(dimensions(96, 100, 1920, 1080), (920, 665));
        assert_eq!(dimensions(144, 100, 2560, 1600), (1380, 998));
        assert_eq!(dimensions(192, 100, 1920, 1080), (1840, 980));
        assert_eq!(dimensions(96, 200, 1200, 800), (1140, 700));
    }
}
