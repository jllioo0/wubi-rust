//! 最小化的 Win32 FFI 声明与封装。
//!
//! 本项目刻意不依赖任何第三方 crate（离线可编译），直接用 extern "system"
//! 声明用到的 Win32 API，链接 user32 / gdi32 / comctl32 / comdlg32 / advapi32 / kernel32。

#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::process::CommandExt;
use std::ptr;

pub type HWND = isize;
pub type HINSTANCE = isize;
pub type HMENU = isize;
pub type HICON = isize;
pub type HCURSOR = isize;
pub type HBRUSH = isize;
pub type HFONT = isize;
pub type HDC = isize;
pub type HMODULE = isize;
pub type HKEY = isize;
pub type HANDLE = isize;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type ATOM = u16;
pub type UINT = u32;
pub type DWORD = u32;
pub type WORD = u16;
pub type BOOL = i32;
pub type LPWSTR = *mut u16;
pub type LPCWSTR = *const u16;

pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;

/// 本地唯一标识符（LUID），用于 AdjustTokenPrivileges。
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Luid {
    pub low_part: u32,
    pub high_part: i32,
}

/// TOKEN_PRIVILEGES（单条权限）。
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TokenPrivileges {
    pub privilege_count: u32,
    pub luid: Luid,
    pub attributes: u32,
}

pub const SE_PRIVILEGE_ENABLED: u32 = 0x0000_0002;

// 常用窗口消息/样式常量
pub const WM_CREATE: UINT = 0x0001;
pub const WM_DESTROY: UINT = 0x0002;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_NOTIFY: UINT = 0x004E;
pub const WM_SIZE: UINT = 0x0005;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_SETFONT: UINT = 0x0030;
pub const WM_GETFONT: UINT = 0x0031;
pub const WM_INITDIALOG: UINT = 0x0110;
pub const WM_DROPFILES: UINT = 0x0233;
pub const WM_APP: UINT = 0x8000;

pub const WS_OVERLAPPEDWINDOW: DWORD = 0x00CF0000;
pub const WS_CHILD: DWORD = 0x40000000;
pub const WS_VISIBLE: DWORD = 0x10000000;
pub const WS_BORDER: DWORD = 0x00800000;
pub const WS_TABSTOP: DWORD = 0x00010000;
pub const WS_EX_CLIENTEDGE: DWORD = 0x00000200;
pub const BS_PUSHBUTTON: DWORD = 0x00000000;
pub const BS_AUTOCHECKBOX: DWORD = 0x00000003;
pub const ES_MULTILINE: DWORD = 0x0004;
pub const ES_READONLY: DWORD = 0x0800;
pub const ES_AUTOVSCROLL: DWORD = 0x0040;
pub const ES_WANTRETURN: DWORD = 0x1000;
pub const LVS_REPORT: DWORD = 0x0001;
pub const LVS_SINGLESEL: DWORD = 0x0004;
pub const LVS_SHOWSELALWAYS: DWORD = 0x0008;
pub const TCS_TABS: DWORD = 0x0000;
pub const SW_SHOW: i32 = 5;
pub const SW_SHOWNORMAL: i32 = 1;
pub const GWL_STYLE: i32 = -16;
pub const GWL_EXSTYLE: i32 = -20;
pub const GWLP_USERDATA: i32 = -21;
pub const GW_CHILD: UINT = 5;
pub const GW_HWNDNEXT: UINT = 2;
pub const SW_HIDE: i32 = 0;
pub const WS_VSCROLL: DWORD = 0x00200000;
pub const WS_CLIPCHILDREN: DWORD = 0x02000000;
pub const TCS_HOTTRACK: DWORD = 0x0040;
pub const LBN_SELCHANGE: i32 = 1;
pub const LB_ADDSTRING: UINT = 0x0180;
pub const LB_RESETCONTENT: UINT = 0x0184;
pub const LB_SETCURSEL: UINT = 0x0186;
pub const LB_GETCURSEL: UINT = 0x0188;
pub const LB_GETTEXTLEN: UINT = 0x018A;
pub const LB_GETTEXT: UINT = 0x0189;
pub const BM_GETCHECK: UINT = 0x00F0;
pub const BM_SETCHECK: UINT = 0x00F1;
pub const BST_CHECKED: usize = 1;
pub const BST_UNCHECKED: usize = 0;
pub const EM_SETSEL: UINT = 0x00B1;
pub const EM_GETLINECOUNT: UINT = 0x00BA;
pub const TCM_GETITEMCOUNT: UINT = TCM_FIRST + 4;
pub const LVM_GETITEMCOUNT: UINT = LVM_FIRST + 4;
pub const LVM_GETSELECTEDCOUNT: UINT = LVM_FIRST + 50;
pub const LVM_DELETEALLITEMS2: UINT = LVM_FIRST + 9;
pub const LVM_ENSUREVISIBLE: UINT = LVM_FIRST + 19;
pub const IDC_ARROW: u16 = 32512;
pub const COLOR_WINDOW: i32 = 5;
pub const DEFAULT_GUI_FONT: i32 = 17;
pub const MB_OK: UINT = 0x0;
pub const MB_ICONERROR: UINT = 0x10;
pub const MB_ICONWARNING: UINT = 0x30;
pub const MB_ICONINFORMATION: UINT = 0x40;
pub const MB_YESNO: UINT = 0x4;

pub const SCC_SETCURSEL: UINT = 0x0400 + 0; // 未用
pub const LVM_FIRST: UINT = 0x1000;
pub const LVM_INSERTCOLUMNW: UINT = LVM_FIRST + 97;
pub const LVM_INSERTITEMW: UINT = LVM_FIRST + 77;
pub const LVM_SETITEMTEXTW: UINT = LVM_FIRST + 116;
pub const LVM_DELETEALLITEMS: UINT = LVM_FIRST + 9;
pub const LVM_GETNEXTITEM: UINT = LVM_FIRST + 12;
pub const LVM_GETITEMTEXTW: UINT = LVM_FIRST + 115;
pub const LVM_SETEXTENDEDLISTVIEWSTYLE: UINT = LVM_FIRST + 54;
pub const LVS_EX_FULLROWSELECT: DWORD = 0x00000020;
pub const LVS_EX_GRIDLINES: DWORD = 0x00000001;
pub const LVNI_SELECTED: UINT = 0x0002;
pub const LVCF_FMT: UINT = 0x0001;
pub const LVCF_WIDTH: UINT = 0x0002;
pub const LVCF_TEXT: UINT = 0x0004;
pub const LVCF_SUBITEM: UINT = 0x0008;
pub const LVIF_TEXT: UINT = 0x0001;
pub const LVIF_PARAM: UINT = 0x0004;
pub const LVIF_STATE: UINT = 0x0008;
pub const LVIS_SELECTED: UINT = 0x0002;
pub const LVIS_FOCUSED: UINT = 0x0001;
pub const TCM_FIRST: UINT = 0x1300;
pub const TCM_INSERTITEMW: UINT = TCM_FIRST + 62;
pub const TCM_GETCURSEL: UINT = TCM_FIRST + 11;
pub const TCM_SETCURSEL: UINT = TCM_FIRST + 12;
pub const TCN_SELCHANGE: i32 = -551; // 通知码 (TCN_FIRST-1, TCN_FIRST = -550)
pub const TCN_SELCHANGING: i32 = -552; // 通知码 (TCN_FIRST-2)
pub const TCIF_TEXT: UINT = 0x0001;
pub const OFN_OVERWRITEPROMPT: DWORD = 0x0002;
pub const OFN_HIDEREADONLY: DWORD = 0x0004;
pub const OFN_NOCHANGEDIR: DWORD = 0x0008;
pub const OFN_PATHMUSTEXIST: DWORD = 0x0800;
pub const OFN_FILEMUSTEXIST: DWORD = 0x1000;
pub const OFN_EXPLORER: DWORD = 0x00080000;

pub const HKEY_CURRENT_USER: HKEY = 0x80000001u32 as i32 as isize;
pub const HKEY_LOCAL_MACHINE: HKEY = 0x80000002u32 as i32 as isize;
pub const KEY_READ: DWORD = 0x20019;
pub const KEY_WRITE: DWORD = 0x20006;
pub const REG_SZ: DWORD = 1;
pub const REG_DWORD: DWORD = 4;
pub const ERROR_SUCCESS: i32 = 0;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}

pub type WNDPROC = Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>;

#[repr(C)]
pub struct WNDCLASSW {
    pub style: UINT,
    pub lpfnWndProc: WNDPROC,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: LPCWSTR,
    pub lpszClassName: LPCWSTR,
}

#[repr(C)]
pub struct INITCOMMONCONTROLSEX {
    pub dwSize: DWORD,
    pub dwICC: DWORD,
}

pub const ICC_LISTVIEW_CLASSES: DWORD = 0x00000001;
pub const ICC_TAB_CLASSES: DWORD = 0x00000008;

#[repr(C)]
pub struct LVCOLUMNW {
    pub mask: UINT,
    pub fmt: i32,
    pub cx: i32,
    pub pszText: LPWSTR,
    pub cchTextMax: i32,
    pub iSubItem: i32,
    pub iImage: i32,
    pub iOrder: i32,
    pub cxMin: i32,
    pub cxDefault: i32,
    pub cxIdeal: i32,
}

#[repr(C)]
pub struct LVITEMW {
    pub mask: UINT,
    pub iItem: i32,
    pub iSubItem: i32,
    pub state: UINT,
    pub stateMask: UINT,
    pub pszText: LPWSTR,
    pub cchTextMax: i32,
    pub iImage: i32,
    pub lParam: LPARAM,
    pub iIndent: i32,
    pub iGroupId: i32,
    pub cColumns: UINT,
    pub puColumns: *mut UINT,
    pub piColFmt: *mut i32,
    pub iGroup: i32,
}

#[repr(C)]
pub struct NMHDR {
    pub hwndFrom: HWND,
    pub idFrom: usize,
    pub code: UINT,
}

#[repr(C)]
pub struct TCITEMW {
    pub mask: UINT,
    pub dwState: DWORD,
    pub dwStateMask: DWORD,
    pub pszText: LPWSTR,
    pub cchTextMax: i32,
    pub iImage: i32,
    pub lParam: LPARAM,
}

#[repr(C)]
pub struct OPENFILENAMEW {
    pub lStructSize: DWORD,
    pub hwndOwner: HWND,
    pub hInstance: HINSTANCE,
    pub lpstrFilter: LPCWSTR,
    pub lpstrCustomFilter: LPWSTR,
    pub nMaxCustFilter: DWORD,
    pub nFilterIndex: DWORD,
    pub lpstrFile: LPWSTR,
    pub nMaxFile: DWORD,
    pub lpstrFileTitle: LPWSTR,
    pub nMaxFileTitle: DWORD,
    pub lpstrInitialDir: LPCWSTR,
    pub lpstrTitle: LPCWSTR,
    pub Flags: DWORD,
    pub nFileOffset: WORD,
    pub nFileExtension: WORD,
    pub lpstrDefExt: LPCWSTR,
    pub lCustData: LPARAM,
    pub lpfnHook: isize,
    pub lpTemplateName: LPCWSTR,
    pub pvReserved: *mut std::ffi::c_void,
    pub dwReserved: DWORD,
    pub FlagsEx: DWORD,
}

#[repr(C)]
pub struct FILETIME {
    pub dwLowDateTime: DWORD,
    pub dwHighDateTime: DWORD,
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassW(lpWndClass: *const WNDCLASSW) -> ATOM;
    pub fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: LPCWSTR,
        lpWindowName: LPCWSTR,
        dwStyle: DWORD,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut std::ffi::c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn UpdateWindow(hWnd: HWND) -> BOOL;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn SendMessageW(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn PostMessageW(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn SetWindowTextW(hWnd: HWND, text: LPCWSTR) -> BOOL;
    pub fn GetWindowTextW(hWnd: HWND, text: LPWSTR, max: i32) -> i32;
    pub fn GetWindowTextLengthW(hWnd: HWND) -> i32;
    pub fn GetDlgItem(hDlg: HWND, id: i32) -> HWND;
    pub fn SetDlgItemTextW(hDlg: HWND, id: i32, text: LPCWSTR) -> BOOL;
    pub fn GetDlgItemTextW(hDlg: HWND, id: i32, text: LPWSTR, max: i32) -> UINT;
    pub fn SetDlgItemInt(hDlg: HWND, id: i32, value: UINT, signed: BOOL) -> BOOL;
    pub fn GetDlgItemInt(hDlg: HWND, id: i32, translated: *mut BOOL, signed: BOOL) -> UINT;
    pub fn MessageBoxW(hWnd: HWND, text: LPCWSTR, caption: LPCWSTR, ty: UINT) -> i32;
    pub fn GetClientRect(hWnd: HWND, rect: *mut RECT) -> BOOL;
    pub fn MoveWindow(hWnd: HWND, x: i32, y: i32, w: i32, h: i32, repaint: BOOL) -> BOOL;
    pub fn GetModuleHandleW(name: LPCWSTR) -> HMODULE;
    pub fn LoadIconW(inst: HINSTANCE, name: LPCWSTR) -> HICON;
    pub fn LoadCursorW(inst: HINSTANCE, name: LPCWSTR) -> HCURSOR;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn EnableWindow(hWnd: HWND, enable: BOOL) -> BOOL;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn IsWindowVisible(hWnd: HWND) -> BOOL;
    pub fn SetFocus(hWnd: HWND) -> HWND;
    pub fn GetFocus() -> HWND;
    pub fn InvalidateRect(hWnd: HWND, rect: *const RECT, erase: BOOL) -> BOOL;
    pub fn SetWindowLongPtrW(hWnd: HWND, index: i32, value: isize) -> isize;
    pub fn GetWindowLongPtrW(hWnd: HWND, index: i32) -> isize;
    pub fn GetDlgCtrlID(hWnd: HWND) -> i32;
    pub fn GetWindow(hWnd: HWND, cmd: UINT) -> HWND;
    pub fn SetParent(hWndChild: HWND, hWndNewParent: HWND) -> HWND;
    pub fn GetKeyState(nVirtKey: i32) -> i16;
    pub fn GetParent(hWnd: HWND) -> HWND;
    pub fn SetWindowPos(hWnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: UINT) -> BOOL;
    pub fn ClientToScreen(hWnd: HWND, pt: *mut POINT) -> BOOL;
    pub fn ScreenToClient(hWnd: HWND, pt: *mut POINT) -> BOOL;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hdc: HDC) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: DWORD,
        underline: DWORD,
        strikeout: DWORD,
        charset: DWORD,
        out_precision: DWORD,
        clip_precision: DWORD,
        quality: DWORD,
        pitch_and_family: DWORD,
        face: LPCWSTR,
    ) -> HFONT;
    pub fn DeleteObject(obj: isize) -> BOOL;
    pub fn GetStockObject(index: i32) -> isize;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
}

#[link(name = "comctl32")]
extern "system" {
    pub fn InitCommonControlsEx(icc: *const INITCOMMONCONTROLSEX) -> BOOL;
}

#[link(name = "comdlg32")]
extern "system" {
    pub fn GetOpenFileNameW(ofn: *mut OPENFILENAMEW) -> BOOL;
    pub fn GetSaveFileNameW(ofn: *mut OPENFILENAMEW) -> BOOL;
}

#[link(name = "shell32")]
extern "system" {
    pub fn ShellExecuteW(
        hwnd: HWND,
        op: LPCWSTR,
        file: LPCWSTR,
        params: LPCWSTR,
        dir: LPCWSTR,
        show: i32,
    ) -> HINSTANCE;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegCreateKeyExW(
        hkey: HKEY,
        sub: LPCWSTR,
        reserved: DWORD,
        class: LPWSTR,
        options: DWORD,
        sam: DWORD,
        security: *mut std::ffi::c_void,
        result: *mut HKEY,
        disposition: *mut DWORD,
    ) -> i32;
    pub fn RegSetValueExW(hkey: HKEY, name: LPCWSTR, reserved: DWORD, ty: DWORD, data: *const u8, len: DWORD) -> i32;
    pub fn RegQueryValueExW(hkey: HKEY, name: LPCWSTR, reserved: *mut DWORD, ty: *mut DWORD, data: *mut u8, len: *mut DWORD) -> i32;
    pub fn RegCloseKey(hkey: HKEY) -> i32;
    pub fn RegDeleteValueW(hkey: HKEY, name: LPCWSTR) -> i32;
    pub fn LookupPrivilegeValueW(system: LPCWSTR, name: LPCWSTR, luid: *mut Luid) -> BOOL;
    pub fn AdjustTokenPrivileges(
        token: HANDLE,
        disable_all: BOOL,
        new_state: *const TokenPrivileges,
        len: DWORD,
        prev: *mut TokenPrivileges,
        ret_len: *mut DWORD,
    ) -> BOOL;
    pub fn OpenProcessToken(process: HANDLE, access: DWORD, token: *mut HANDLE) -> BOOL;
    pub fn GetTokenInformation(token: HANDLE, class: i32, info: *mut std::ffi::c_void, len: DWORD, ret_len: *mut DWORD) -> BOOL;
    pub fn GetSidSubAuthorityCount(sid: *mut std::ffi::c_void) -> *mut u8;
    pub fn GetSidSubAuthority(sid: *mut std::ffi::c_void, index: DWORD) -> *mut u32;
    pub fn CloseHandle(handle: HANDLE) -> BOOL;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn MultiByteToWideChar(cp: UINT, flags: DWORD, s: *const u8, len: i32, out: LPWSTR, out_len: i32) -> i32;
    pub fn WideCharToMultiByte(cp: UINT, flags: DWORD, s: LPCWSTR, len: i32, out: *mut u8, out_len: i32, def: LPCWSTR, used: *mut BOOL) -> i32;
    pub fn GetTickCount() -> DWORD;
    pub fn SetConsoleOutputCP(cp: UINT) -> BOOL;
    pub fn LCMapStringW(locale: DWORD, flags: DWORD, src: LPCWSTR, src_len: i32, dst: LPWSTR, dst_len: i32) -> i32;
    pub fn GetCurrentProcessId() -> DWORD;
    pub fn CreateFileW(
        name: LPCWSTR,
        access: DWORD,
        share: DWORD,
        security: *mut std::ffi::c_void,
        disposition: DWORD,
        flags: DWORD,
        template: HANDLE,
    ) -> HANDLE;
    pub fn WriteFile(handle: HANDLE, buf: *const u8, len: DWORD, written: *mut DWORD, overlapped: *mut std::ffi::c_void) -> BOOL;
}

pub const CP_UTF8: UINT = 65001;
pub const CP_ACP: UINT = 0;

/// 用 Windows API 把字节按「先 UTF-8、失败再用 ANSI(936)」解码成 String。
pub fn decode_text(bytes: &[u8]) -> String {
    // 去掉 UTF-8 BOM
    let b = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) { &bytes[3..] } else { bytes };
    if let Ok(s) = std::str::from_utf8(b) {
        return s.to_string();
    }
    unsafe {
        let len = MultiByteToWideChar(CP_ACP, 0, b.as_ptr(), b.len() as i32, ptr::null_mut(), 0);
        if len <= 0 {
            return String::from_utf8_lossy(b).to_string();
        }
        let mut buf = vec![0u16; len as usize];
        MultiByteToWideChar(CP_ACP, 0, b.as_ptr(), b.len() as i32, buf.as_mut_ptr(), len);
        String::from_utf16_lossy(&buf)
    }
}

/// UTF-8 编码（写文件统一用 UTF-8，避免 GBK 依赖）。
pub fn encode_text(s: &str) -> Vec<u8> {
    s.as_bytes().to_vec()
}

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn from_wide(ptr: *const u16, len: usize) -> String {
    unsafe {
        let slice = std::slice::from_raw_parts(ptr, len);
        OsString::from_wide(slice).to_string_lossy().into_owned()
    }
}

pub fn wide_len(ptr: *const u16) -> usize {
    let mut n = 0usize;
    unsafe {
        while *ptr.add(n) != 0 {
            n += 1;
            if n > 1_000_000 {
                break;
            }
        }
    }
    n
}

/// 读取控件文本
pub fn get_text(hwnd: HWND) -> String {
    unsafe {
        let n = GetWindowTextLengthW(hwnd);
        if n <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (n + 1) as usize];
        let got = GetWindowTextW(hwnd, buf.as_mut_ptr(), n + 1);
        from_wide(buf.as_ptr(), got as usize)
    }
}

pub fn set_text(hwnd: HWND, s: &str) {
    let w = to_wide(s);
    unsafe {
        SetWindowTextW(hwnd, w.as_ptr());
    }
}

pub fn msg(hwnd: HWND, text: &str, caption: &str, ty: UINT) {
    let t = to_wide(text);
    let c = to_wide(caption);
    unsafe {
        MessageBoxW(hwnd, t.as_ptr(), c.as_ptr(), ty);
    }
}

pub fn write_u16(buf: &mut Vec<u8>, v: u16) {
    buf.extend_from_slice(&v.to_le_bytes());
}
pub fn write_u32(buf: &mut Vec<u8>, v: u32) {
    buf.extend_from_slice(&v.to_le_bytes());
}
pub fn write_i32(buf: &mut Vec<u8>, v: i32) {
    buf.extend_from_slice(&v.to_le_bytes());
}

pub fn read_u16(buf: &[u8], off: usize) -> Option<u16> {
    buf.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
pub fn read_u32(buf: &[u8], off: usize) -> Option<u32> {
    buf.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
pub fn read_i32(buf: &[u8], off: usize) -> Option<i32> {
    read_u32(buf, off).map(|v| v as i32)
}

/// 通用文件选择框。filter 形如 vec![("码表文件", "*.lex;*.txt"), ("所有文件", "*.*")]
pub fn open_file_dialog(owner: HWND, title: &str, filter: &[(&str, &str)]) -> Option<String> {
    file_dialog(owner, title, filter, false)
}
pub fn save_file_dialog(owner: HWND, title: &str, filter: &[(&str, &str)], default_ext: &str) -> Option<String> {
    file_dialog_ext(owner, title, filter, true, default_ext)
}

fn build_filter(filter: &[(&str, &str)]) -> Vec<u16> {
    let mut out: Vec<u16> = Vec::new();
    for (name, pat) in filter {
        out.extend(name.encode_utf16());
        out.push(0);
        out.extend(pat.encode_utf16());
        out.push(0);
    }
    out.push(0);
    out
}

fn file_dialog(owner: HWND, title: &str, filter: &[(&str, &str)], save: bool) -> Option<String> {
    file_dialog_ext(owner, title, filter, save, "")
}

fn file_dialog_ext(owner: HWND, title: &str, filter: &[(&str, &str)], save: bool, default_ext: &str) -> Option<String> {
    let mut file_buf = vec![0u16; 4096];
    let filter_w = build_filter(filter);
    let title_w = to_wide(title);
    let ext_w = to_wide(default_ext);
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as DWORD;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = filter_w.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as DWORD;
    ofn.lpstrTitle = title_w.as_ptr();
    ofn.lpstrDefExt = ext_w.as_ptr();
    ofn.Flags = OFN_EXPLORER | OFN_NOCHANGEDIR | OFN_HIDEREADONLY;
    if save {
        ofn.Flags |= OFN_OVERWRITEPROMPT;
    } else {
        ofn.Flags |= OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST;
    }
    let ok = unsafe {
        if save {
            GetSaveFileNameW(&mut ofn)
        } else {
            GetOpenFileNameW(&mut ofn)
        }
    };
    if ok == 0 {
        return None;
    }
    let n = ofn.nFileOffset as usize;
    let mut len = 0usize;
    while len < file_buf.len() && file_buf[len] != 0 {
        len += 1;
    }
    let _ = n;
    Some(from_wide(file_buf.as_ptr(), len))
}

/// 是否以管理员权限运行
pub fn is_elevated() -> bool {
    unsafe {
        let mut token: HANDLE = 0;
        if OpenProcessToken(GetCurrentProcess(), 0x0008 /*TOKEN_QUERY*/, &mut token) == 0 {
            return false;
        }
        let mut elevation: u32 = 0;
        let mut ret_len: DWORD = 0;
        // TokenElevation = 20
        let ok = GetTokenInformation(token, 20, &mut elevation as *mut u32 as *mut _, 4, &mut ret_len);
        CloseHandle(token);
        ok != 0 && elevation != 0
    }
}

/// 当前进程的完整性级别（令牌完整性 SID 的最后一个子权限）：
/// 0x1000 = 低、0x2000 = 中、0x3000 = 高；失败返回 0。
pub fn integrity_level() -> u32 {
    unsafe {
        let mut token: HANDLE = 0;
        if OpenProcessToken(GetCurrentProcess(), 0x0008 /*TOKEN_QUERY*/, &mut token) == 0 {
            return 0;
        }
        // TOKEN_MANDATORY_LABEL { PSID Sid; DWORD Attributes; }
        let mut buf = [0u64; 8];
        let mut ret_len: DWORD = 0;
        // TokenIntegrityLevel = 25
        let ok = GetTokenInformation(
            token,
            25,
            buf.as_mut_ptr() as *mut _,
            (buf.len() * 8) as DWORD,
            &mut ret_len,
        );
        CloseHandle(token);
        if ok == 0 {
            return 0;
        }
        let sid = buf[0] as *mut std::ffi::c_void;
        if sid.is_null() {
            return 0;
        }
        let count_ptr = GetSidSubAuthorityCount(sid);
        if count_ptr.is_null() {
            return 0;
        }
        let n = *count_ptr as u32;
        if n == 0 {
            return 0;
        }
        let p = GetSidSubAuthority(sid, n - 1);
        if p.is_null() {
            return 0;
        }
        *p
    }
}

/// 是否运行在「低完整性级别」。放在同步盘/沙盒目录里的 exe 会被 Windows 降为低完整性，
/// 即使显示已提权也写不进 C:\Windows，表现为莫名的「拒绝访问」。
pub fn is_low_integrity() -> bool {
    let level = integrity_level();
    level != 0 && level < 0x2000
}

/// 以管理员权限启动指定程序（UAC 提权）。成功只代表 UAC 对话框已弹出/已确认。
pub fn shell_execute_runas(file: &str, params: &str) -> Result<(), String> {
    unsafe {
        let op = to_wide("runas");
        let f = to_wide(file);
        let p = to_wide(params);
        let r = ShellExecuteW(0, op.as_ptr(), f.as_ptr(), p.as_ptr(), ptr::null(), 1 /*SW_SHOWNORMAL*/);
        if r as isize <= 32 {
            Err(format!("无法启动提权进程（ShellExecute 返回 {}），请右键以管理员身份运行本程序", r as isize))
        } else {
            Ok(())
        }
    }
}

pub fn write_string_value(root: HKEY, sub: &str, name: &str, value: &str) -> bool {
    unsafe {
        let sub_w = to_wide(sub);
        let mut hkey: HKEY = 0;
        if RegCreateKeyExW(root, sub_w.as_ptr(), 0, ptr::null_mut(), 0, KEY_WRITE, ptr::null_mut(), &mut hkey, ptr::null_mut()) != ERROR_SUCCESS {
            return false;
        }
        let name_w = to_wide(name);
        let val: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
        let ok = RegSetValueExW(hkey, name_w.as_ptr(), 0, REG_SZ, val.as_ptr() as *const u8, (val.len() * 2) as DWORD) == ERROR_SUCCESS;
        RegCloseKey(hkey);
        ok
    }
}

pub fn write_dword_value(root: HKEY, sub: &str, name: &str, value: u32) -> bool {
    unsafe {
        let sub_w = to_wide(sub);
        let mut hkey: HKEY = 0;
        if RegCreateKeyExW(root, sub_w.as_ptr(), 0, ptr::null_mut(), 0, KEY_WRITE, ptr::null_mut(), &mut hkey, ptr::null_mut()) != ERROR_SUCCESS {
            return false;
        }
        let name_w = to_wide(name);
        let bytes = value.to_le_bytes();
        let ok = RegSetValueExW(hkey, name_w.as_ptr(), 0, REG_DWORD, bytes.as_ptr(), 4) == ERROR_SUCCESS;
        RegCloseKey(hkey);
        ok
    }
}

pub fn read_dword_value(root: HKEY, sub: &str, name: &str) -> Option<u32> {
    unsafe {
        let sub_w = to_wide(sub);
        let mut hkey: HKEY = 0;
        if RegCreateKeyExW(root, sub_w.as_ptr(), 0, ptr::null_mut(), 0, KEY_READ, ptr::null_mut(), &mut hkey, ptr::null_mut()) != ERROR_SUCCESS {
            return None;
        }
        let name_w = to_wide(name);
        let mut data: u32 = 0;
        let mut ty: DWORD = 0;
        let mut len: DWORD = 4;
        let ok = RegQueryValueExW(hkey, name_w.as_ptr(), ptr::null_mut(), &mut ty, &mut data as *mut u32 as *mut u8, &mut len) == ERROR_SUCCESS;
        RegCloseKey(hkey);
        if ok && ty == REG_DWORD {
            Some(data)
        } else {
            None
        }
    }
}

pub fn read_string_value(root: HKEY, sub: &str, name: &str) -> Option<String> {
    unsafe {
        let sub_w = to_wide(sub);
        let mut hkey: HKEY = 0;
        if RegCreateKeyExW(root, sub_w.as_ptr(), 0, ptr::null_mut(), 0, KEY_READ, ptr::null_mut(), &mut hkey, ptr::null_mut()) != ERROR_SUCCESS {
            return None;
        }
        let name_w = to_wide(name);
        let mut buf = vec![0u8; 2048];
        let mut ty: DWORD = 0;
        let mut len: DWORD = buf.len() as DWORD;
        let ok = RegQueryValueExW(hkey, name_w.as_ptr(), ptr::null_mut(), &mut ty, buf.as_mut_ptr(), &mut len) == ERROR_SUCCESS;
        RegCloseKey(hkey);
        if ok {
            let u16buf: Vec<u16> = buf[..len as usize]
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .take_while(|&c| c != 0)
                .collect();
            Some(String::from_utf16_lossy(&u16buf))
        } else {
            None
        }
    }
}

pub const LCMAP_SIMPLIFIED_CHINESE: DWORD = 0x0200_0000;
pub const LCMAP_TRADITIONAL_CHINESE: DWORD = 0x0400_0000;

/// 简繁转换（系统 NLS 映射，无需外部词库）。
pub fn map_chinese(text: &str, to_traditional: bool) -> Option<String> {
    let flags = if to_traditional { LCMAP_TRADITIONAL_CHINESE } else { LCMAP_SIMPLIFIED_CHINESE };
    let src: Vec<u16> = text.encode_utf16().collect();
    if src.is_empty() {
        return None;
    }
    let locale: DWORD = 0x0800; // LOCALE_SYSTEM_DEFAULT
    unsafe {
        let need = LCMapStringW(locale, flags, src.as_ptr(), src.len() as i32, ptr::null_mut(), 0);
        if need <= 0 {
            return None;
        }
        let mut dst = vec![0u16; need as usize + 1];
        let n = LCMapStringW(locale, flags, src.as_ptr(), src.len() as i32, dst.as_mut_ptr(), need);
        if n <= 0 {
            return None;
        }
        dst.truncate(n as usize);
        Some(String::from_utf16_lossy(&dst))
    }
}

// ===== 输入法布局（HKL）的读取与刷新 =====
//
// 安装码表时如果不得不结束 ctfmon/ChsIME 来抢 `.lex` 句柄，已经打开的窗口会
// 丢掉输入法关联（表现：切不到五笔、只能打英文）。这里用 WM_INPUTLANGCHANGEREQUEST
// 向所有可见顶层窗口重新下发用户原来的输入法，让它们重新挂载 TSF 并重载新码表。
// 注意：不要再通过 TSF 的 ActivateProfile/DeactivateProfile 来「停用五笔」，
// 那两个接口只作用于调用线程，对本进程以外的输入法毫无作用，纯属空操作。

/// 读取当前前台窗口所在线程的输入法布局（HKL）。
/// 直接用 GetKeyboardLayout(0) 拿到的是本进程线程的布局，安装时往往是英文，不能用。
pub fn current_input_layout() -> isize {
    unsafe {
        let fg = GetForegroundWindow();
        if fg != 0 {
            let mut pid: u32 = 0;
            let tid = GetWindowThreadProcessId(fg, &mut pid);
            let hkl = GetKeyboardLayout(tid);
            if hkl != 0 {
                return hkl;
            }
        }
        GetKeyboardLayout(0)
    }
}

/// 优先取中文输入法（语言 0x0804，即微软五笔/拼音）的 HKL：
/// 先看前台线程，再在系统已加载的布局列表里找第一个中文布局。
pub fn preferred_chinese_layout() -> isize {
    let hkl = current_input_layout();
    if (hkl & 0xFFFF) == 0x0804 {
        return hkl;
    }
    unsafe {
        let n = GetKeyboardLayoutList(0, ptr::null_mut());
        if n > 0 {
            let mut list = vec![0isize; n as usize];
            let got = GetKeyboardLayoutList(n, list.as_mut_ptr());
            for h in list.iter().take(got.max(0) as usize) {
                if (*h & 0xFFFF) == 0x0804 {
                    return *h;
                }
            }
        }
    }
    hkl
}

/// 向所有可见的顶层窗口下发指定输入法，让已经打开的窗口重新挂载输入法并重载码表。
pub fn broadcast_input_layout(hkl: isize) {
    if hkl == 0 {
        return;
    }
    unsafe {
        EnumWindows(Some(broadcast_layout_proc), hkl as LPARAM);
    }
}

unsafe extern "system" fn broadcast_layout_proc(hwnd: HWND, lparam: LPARAM) -> i32 {
    if IsWindowVisible(hwnd) != 0 {
        PostMessageW(hwnd, 0x0050 /* WM_INPUTLANGCHANGEREQUEST */, 0, lparam);
    }
    1
}

/// 让前台窗口切回指定输入法（HKL）。
pub fn restore_input_layout(hkl: isize) {
    if hkl == 0 {
        return;
    }
    unsafe {
        let fg = GetForegroundWindow();
        if fg != 0 {
            PostMessageW(fg, 0x0050 /* WM_INPUTLANGCHANGEREQUEST */, 0, hkl as LPARAM);
        }
    }
}

/// 刷新整个系统的输入法状态：先恢复前台窗口，再广播给所有可见顶层窗口。
/// `prefer` 传用户安装前正在用的 HKL；它是中文布局就直接用，否则退回到系统里的中文布局。
/// 安装码表后调用，可让安装前就已打开的窗口重新用上新码表。
pub fn refresh_input_method(prefer: isize) {
    let hkl = if (prefer & 0xFFFF) == 0x0804 {
        prefer
    } else {
        preferred_chinese_layout()
    };
    restore_input_layout(hkl);
    broadcast_input_layout(hkl);
}

pub const WM_HOTKEY: UINT = 0x0312;
pub const MOD_ALT: UINT = 0x0001;
pub const MOD_CONTROL: UINT = 0x0002;
pub const MOD_NOREPEAT: UINT = 0x4000;

/// 该 HKL 是否是中文（简体）布局（语言 0x0804）。
pub fn is_chinese_layout(hkl: isize) -> bool {
    ((hkl as usize) & 0xFFFF) == 0x0804
}

const VK_SHIFT: u8 = 0x10;
const KEYEVENTF_KEYUP: DWORD = 0x0002;

/// 给当前前台窗口发送一次 Shift：切换微软输入法的「中文 / 英文模式」。
/// 英文模式下字母直接上屏，可以连续输入英文，不会触发五笔取码；再按一次切回中文。
/// 只切换输入法自身的中英文状态，不新增/删除任何键盘布局。
pub fn send_shift_toggle() {
    unsafe {
        keybd_event(VK_SHIFT, 0, 0, 0);
        keybd_event(VK_SHIFT, 0, KEYEVENTF_KEYUP, 0);
    }
}

#[link(name = "user32")]
extern "system" {
    fn keybd_event(vk: u8, scan: u8, flags: DWORD, extra: usize);
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterHotKey(hwnd: HWND, id: i32, fs_mod: UINT, vk: UINT) -> BOOL;
    pub fn UnregisterHotKey(hwnd: HWND, id: i32) -> BOOL;
}

#[link(name = "user32")]
extern "system" {
    fn GetKeyboardLayout(id_thread: u32) -> isize;
    fn GetKeyboardLayoutList(n_buff: i32, lp_list: *mut isize) -> i32;
    fn GetForegroundWindow() -> HWND;
    fn GetWindowThreadProcessId(hwnd: HWND, lpdw_process_id: *mut u32) -> u32;
    fn EnumWindows(
        lp_enum_func: Option<unsafe extern "system" fn(HWND, LPARAM) -> i32>,
        l_param: LPARAM,
    ) -> i32;
}
    /// 本进程是否已提权（管理员）
pub fn run_as_admin_if_needed() -> bool {
    is_elevated()
}
// ===== 特权写入（系统码表位于 TrustedInstaller 保护的目录）=====

/// 为当前进程启用某个特权（如 SeRestorePrivilege），成功返回 true。
pub fn enable_privilege(name: &str) -> bool {
    unsafe {
        let mut token: HANDLE = 0;
        // TOKEN_ADJUST_PRIVILEGES (0x20) | TOKEN_QUERY (0x08)
        if OpenProcessToken(GetCurrentProcess(), 0x28, &mut token) == 0 {
            return false;
        }
        let wide = to_wide(name);
        let mut luid = Luid::default();
        let mut ok = false;
        if LookupPrivilegeValueW(ptr::null(), wide.as_ptr(), &mut luid) != 0 {
            let tp = TokenPrivileges {
                privilege_count: 1,
                luid,
                attributes: SE_PRIVILEGE_ENABLED,
            };
            let r = AdjustTokenPrivileges(
                token,
                0,
                &tp,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            ok = r != 0;
        }
        CloseHandle(token);
        ok
    }
}

fn run_tool(program: &str, args: &[&std::ffi::OsStr]) -> bool {
    std::process::Command::new(program)
        .args(args)
        .creation_flags(0x08000000)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// 把诊断信息追加到 %TEMP%\WubiLexRS_install.log，方便用户反馈安装失败原因。
pub fn install_log(msg: &str) {
    let path = std::env::temp_dir().join("WubiLexRS_install.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        use std::io::Write;
        let _ = writeln!(f, "{}", msg);
    }
}

/// 直接 CreateFileW 覆盖写（共享模式全开，配合备份/还原特权绕过 ACL）。
fn write_via_create_file(path: &str, data: &[u8]) -> std::io::Result<()> {
    unsafe {
        let wide = to_wide(path);
        const GENERIC_WRITE: DWORD = 0x4000_0000;
        const CREATE_ALWAYS: DWORD = 2;
        const FILE_ATTRIBUTE_NORMAL: DWORD = 0x80;
        // FILE_FLAG_BACKUP_SEMANTICS：配合备份/还原特权绕过 ACL 检查
        const FILE_FLAG_BACKUP_SEMANTICS: DWORD = 0x0200_0000;
        let handle = CreateFileW(
            wide.as_ptr(),
            GENERIC_WRITE,
            // FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE：
            // 输入法服务常常同时打开码表文件，共享模式必须是 0x7 才不会互相冲突
            0x0000_0007,
            ptr::null_mut(),
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_BACKUP_SEMANTICS,
            0,
        );
        if handle == -1isize as HANDLE {
            return Err(std::io::Error::last_os_error());
        }
        let mut offset = 0usize;
        while offset < data.len() {
            let rest = &data[offset..];
            let mut written: DWORD = 0;
            let ok = WriteFile(
                handle,
                rest.as_ptr(),
                rest.len() as DWORD,
                &mut written,
                ptr::null_mut(),
            );
            if ok == 0 {
                let err = std::io::Error::last_os_error();
                CloseHandle(handle);
                return Err(err);
            }
            if written == 0 {
                CloseHandle(handle);
                return Err(std::io::Error::new(
                    std::io::ErrorKind::WriteZero,
                    "写入文件时没有任何字节被写入",
                ));
            }
            offset += written as usize;
        }
        CloseHandle(handle);
    }
    Ok(())
}

/// 兜底：接管文件所有权、给 Administrators 完全控制，写完再把所有者还原为
/// TrustedInstaller（与原版 WubiLex 的 aclGrant 思路一致，仅在特权写入仍被拒绝时使用）。
fn acl_takeover_and_write(path: &str, data: &[u8]) -> std::io::Result<()> {
    let p = std::ffi::OsStr::new(path);
    let takeown = run_tool("takeown", &[std::ffi::OsStr::new("/f"), p, std::ffi::OsStr::new("/a")]);
    let grant = run_tool(
        "icacls",
        &[
            p,
            std::ffi::OsStr::new("/grant"),
            std::ffi::OsStr::new("*S-1-5-32-544:(F)"),
        ],
    );
    install_log(&format!(
        "acl fallback: takeown={} grant={} path={}",
        takeown, grant, path
    ));
    let result = write_via_create_file(path, data).or_else(|_| std::fs::write(path, data));
    // 所有权还原给 TrustedInstaller，ACL 里保留 Administrators 的 ACE（与 WubiLex 行为一致）
    let restored = run_tool(
        "icacls",
        &[
            p,
            std::ffi::OsStr::new("/setowner"),
            std::ffi::OsStr::new("NT SERVICE\\TrustedInstaller"),
        ],
    );
    install_log(&format!("acl fallback owner restore={}", restored));
    result
}

/// 写入受保护目录中的文件：普通写入 → 启用 SeRestore/SeBackup 特权直写 →
/// 仍被拒绝（ACCESS_DENIED）时走 takeown/icacls 兜底。全程不改业务内容，只写文件。
pub fn write_file_privileged(path: &str, data: &[u8]) -> std::io::Result<()> {
    match std::fs::write(path, data) {
        Ok(()) => return Ok(()),
        Err(e) if e.kind() != std::io::ErrorKind::PermissionDenied => return Err(e),
        Err(_) => {}
    }
    let mut enabled = Vec::new();
    for p in ["SeRestorePrivilege", "SeBackupPrivilege", "SeTakeOwnershipPrivilege"] {
        enabled.push(format!("{}={}", p, enable_privilege(p)));
    }
    install_log(&format!(
        "privileged write start: elevated={} {} path={}",
        is_elevated(),
        enabled.join(","),
        path
    ));
    match write_via_create_file(path, data) {
        Ok(()) => {
            install_log(&format!("privileged write ok (createfile): {}", path));
            return Ok(());
        }
        Err(e) => {
            install_log(&format!(
                "privileged write failed: code={:?} msg={} path={}",
                e.raw_os_error(),
                e,
                path
            ));
            // 只有 ACCESS_DENIED 才值得走接管所有权的重流程
            if e.raw_os_error() != Some(5) {
                return Err(e);
            }
        }
    }
    let r = acl_takeover_and_write(path, data);
    match &r {
        Ok(()) => install_log(&format!("privileged write ok (acl fallback): {}", path)),
        Err(e) => install_log(&format!("privileged write failed (acl fallback): {} {}", e, path)),
    }
    r
}
