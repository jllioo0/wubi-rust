#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! WubiLexRS —— 微软五笔码表/短语辅助工具（Rust + Win32 重写版，完全离线）。
//!
//! 命令行：
//!   WubiLexRS.exe                          启动图形界面
//!   WubiLexRS.exe --info <码表>            输出码表统计（用于验证）
//!   WubiLexRS.exe --convert <输入> <输出>  文本码表转 imscwubi 二进制
//!   WubiLexRS.exe --extract <码表> <输出>  二进制码表导出为文本
//!   WubiLexRS.exe --phrase-info <短语库>   输出短语库统计
//!   WubiLexRS.exe --refresh-ime            向所有窗口重新下发中文输入法
//!   WubiLexRS.exe --toggle-ime             切换中/英文键盘（英文可连续输入英文）

mod lex;
mod phrase;
mod settings;
mod win32;

use std::fs;
use std::os::windows::process::CommandExt;
use std::ptr;
use win32::*;

const CLS: &str = "WubiLexRS_Main";
const WINDOW_TITLE: &str = "WubiLexRS 五笔助手（Rust 重写版）";

// ------------------------------------------------------------ 控件 ID
const ID_TAB: i32 = 1000;
const ID_STATUS: i32 = 1001;

const ID_OPEN: i32 = 102;
const ID_LOAD_SYSTEM: i32 = 103;
const ID_IMPORT_TEXT: i32 = 104;
const ID_SAVE_LEX: i32 = 105;
const ID_INSTALL_SYSTEM: i32 = 106;
const ID_EXPORT_TXT: i32 = 107;
const ID_EXPORT_CSV: i32 = 108;
const ID_EXPORT_JSON: i32 = 109;
const ID_DEDUPE: i32 = 110;
const ID_TO_TRAD: i32 = 111;
const ID_TO_SIMP: i32 = 112;
const ID_STATS: i32 = 113;
const ID_FILES: i32 = 120;
const ID_ENTRIES: i32 = 121;
const ID_SEARCH_EDIT: i32 = 130;
const ID_SEARCH_GO: i32 = 131;
const ID_SEARCH_CLEAR: i32 = 132;
const ID_ADD_CODE: i32 = 133;
const ID_ADD_WORD: i32 = 134;
const ID_ADD_WEIGHT: i32 = 135;
const ID_ADD_ENTRY: i32 = 136;
const ID_SET_WEIGHT: i32 = 137;
const ID_DELETE_ENTRY: i32 = 138;
const ID_EDIT_ENTRY: i32 = 139;
const ID_LBL_CODE: i32 = 140;
const ID_LBL_WORD: i32 = 141;
const ID_LBL_WEIGHT: i32 = 142;

const ID_FILE_PATH: i32 = 570;

// 短语页：默认自动载入系统短语库，只需「保存」（保存即写入系统并立即生效）
const ID_PHRASE_SAVE: i32 = 203;
const ID_PHRASE_SAMPLE: i32 = 205;
const ID_PHRASE_EDIT: i32 = 220;
const ID_PHRASE_ADD_CODE: i32 = 230;
const ID_PHRASE_ADD_TEXT: i32 = 231;
const ID_PHRASE_ADD: i32 = 232;

const ID_QUERY_EDIT: i32 = 320;
const ID_QUERY_BTN: i32 = 321;
const ID_QUERY_RESULT: i32 = 322;

const ID_PUNCT_CHECK: i32 = 401;
const ID_HALF_CHECK: i32 = 402;
const ID_MIX_CHECK: i32 = 403;
const ID_STARTUP_CHECK: i32 = 404;
const ID_EUDP_CHECK: i32 = 405;
const ID_CAND_EDIT: i32 = 406;
const ID_APPLY_SETTINGS: i32 = 410;
const ID_RESTART_IME: i32 = 411;
const ID_OPEN_IME_SETTINGS: i32 = 412;
const ID_ABOUT: i32 = 413;
const ID_PUNCT_TOGGLE: i32 = 414;
const ID_REPAIR_IME: i32 = 415;
const ID_TOGGLE_IME: i32 = 416;
const ID_AUTOFINAL_CHECK: i32 = 417;
const HOTKEY_IME: i32 = 0x5111;

struct App {
    hwnd: HWND,
    page: u32,
    lex: lex::Lex,
    lex_path: Option<String>,
    phrase: phrase::PhraseDb,
    font: HFONT,
    pages: Vec<(HWND, u32)>,
    /// 左侧列表每一行对应的文件路径（None 表示"未命名/编辑中"）
    file_rows: Vec<Option<String>>,
    /// 本程序里打开过的码表（含当前载入），用于左侧列表展示
    opened: Vec<String>,
    /// 右侧列表的筛选关键字
    filter: String,
    /// 右侧列表当前显示的行 → (编码, 词条)，用于删除/改权重
    display_rows: Vec<(String, String)>,
}

static mut APP: *mut App = ptr::null_mut();

fn app() -> &'static mut App {
    unsafe { &mut *APP }
}

fn wide(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = s.encode_utf16().collect();
    v.push(0);
    v
}

// ------------------------------------------------------------ 创建控件

unsafe fn create_child(
    parent: HWND,
    class: &str,
    text: &str,
    style: DWORD,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: i32,
) -> HWND {
    let cls = wide(class);
    let txt = wide(text);
    CreateWindowExW(
        0,
        cls.as_ptr(),
        txt.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        x,
        y,
        w,
        h,
        parent,
        id as isize,
        GetModuleHandleW(ptr::null()),
        ptr::null_mut(),
    )
}

unsafe fn set_font(h: HWND) {
    SendMessageW(h, WM_SETFONT, app().font as usize, 1isize);
}

unsafe fn button(parent: HWND, text: &str, x: i32, y: i32, w: i32, h: i32, id: i32) -> HWND {
    let b = create_child(parent, "BUTTON", text, BS_PUSHBUTTON | WS_TABSTOP, x, y, w, h, id);
    set_font(b);
    b
}

unsafe fn checkbox(parent: HWND, text: &str, x: i32, y: i32, w: i32, id: i32) -> HWND {
    let b = create_child(parent, "BUTTON", text, BS_AUTOCHECKBOX | WS_TABSTOP, x, y, w, 24, id);
    set_font(b);
    b
}

unsafe fn label(parent: HWND, text: &str, x: i32, y: i32, w: i32) -> HWND {
    let l = create_child(parent, "STATIC", text, 0, x, y, w, 20, 0);
    set_font(l);
    l
}

/// 带控件 ID 的标签，便于在 layout() 里移动
unsafe fn label_id(parent: HWND, text: &str, x: i32, y: i32, w: i32, id: i32) -> HWND {
    let l = create_child(parent, "STATIC", text, 0, x, y, w, 18, id);
    set_font(l);
    l
}

unsafe fn edit_box(parent: HWND, style: DWORD, x: i32, y: i32, w: i32, h: i32, id: i32) -> HWND {
    let e = create_child(parent, "EDIT", "", WS_BORDER | WS_TABSTOP | style, x, y, w, h, id);
    set_font(e);
    e
}

unsafe fn listview(parent: HWND, x: i32, y: i32, w: i32, h: i32, id: i32, columns: &[(&str, i32)]) -> HWND {
    let lv = create_child(
        parent,
        "SysListView32",
        "",
        LVS_REPORT | LVS_SHOWSELALWAYS | WS_BORDER | WS_TABSTOP,
        x,
        y,
        w,
        h,
        id,
    );
    set_font(lv);
    SendMessageW(
        lv,
        LVM_SETEXTENDEDLISTVIEWSTYLE,
        0,
        (LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES) as isize,
    );
    for (i, (name, width)) in columns.iter().enumerate() {
        let mut text = wide(name);
        let mut col = LVCOLUMNW {
            mask: LVCF_FMT | LVCF_WIDTH | LVCF_TEXT | LVCF_SUBITEM,
            fmt: 0,
            cx: *width,
            pszText: text.as_mut_ptr(),
            cchTextMax: 0,
            iSubItem: i as i32,
            iImage: 0,
            iOrder: 0,
            cxMin: 0,
            cxDefault: 0,
            cxIdeal: 0,
        };
        SendMessageW(lv, LVM_INSERTCOLUMNW, i, &mut col as *mut _ as isize);
        std::mem::forget(text);
    }
    lv
}

unsafe fn lv_clear(lv: HWND) {
    SendMessageW(lv, LVM_DELETEALLITEMS, 0, 0);
}

unsafe fn lv_add(lv: HWND, idx: i32, cols: &[String]) {
    if cols.is_empty() {
        return;
    }
    let mut first = wide(&cols[0]);
    let mut item = LVITEMW {
        mask: LVIF_TEXT,
        iItem: idx,
        iSubItem: 0,
        state: 0,
        stateMask: 0,
        pszText: first.as_mut_ptr(),
        cchTextMax: 0,
        iImage: 0,
        lParam: 0,
        iIndent: 0,
        iGroupId: 0,
        cColumns: 0,
        puColumns: ptr::null_mut(),
        piColFmt: ptr::null_mut(),
        iGroup: 0,
    };
    SendMessageW(lv, LVM_INSERTITEMW, 0, &mut item as *mut _ as isize);
    for (i, text) in cols.iter().enumerate().skip(1) {
        let mut t = wide(text);
        let mut sub = LVITEMW {
            mask: 0,
            iItem: 0,
            iSubItem: i as i32,
            state: 0,
            stateMask: 0,
            pszText: t.as_mut_ptr(),
            cchTextMax: 0,
            iImage: 0,
            lParam: 0,
            iIndent: 0,
            iGroupId: 0,
            cColumns: 0,
            puColumns: ptr::null_mut(),
            piColFmt: ptr::null_mut(),
            iGroup: 0,
        };
        SendMessageW(lv, LVM_SETITEMTEXTW, idx as usize, &mut sub as *mut _ as isize);
        std::mem::forget(t);
    }
    std::mem::forget(first);
}

// ------------------------------------------------------------ 小工具

fn human_size(n: u64) -> String {
    if n >= 1024 * 1024 {
        format!("{:.1} MB", n as f64 / 1048576.0)
    } else if n >= 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else {
        format!("{} B", n)
    }
}

/// 安全封装：按控件 ID 取控件句柄
fn dlg_item(id: i32) -> HWND {
    unsafe { GetDlgItem(app().hwnd, id) }
}

/// 安全封装：读取编辑框内容
fn edit_text(id: i32) -> String {
    unsafe { get_text(dlg_item(id)) }
}

fn set_status(msg: &str) {
    unsafe {
        let h = GetDlgItem(app().hwnd, ID_STATUS);
        set_text(h, msg);
    }
}

fn message(text: &str) {
    unsafe {
        let m = wide(text);
        let c = wide("WubiLexRS");
        MessageBoxW(app().hwnd, m.as_ptr(), c.as_ptr(), MB_OK | MB_ICONINFORMATION);
    }
}

fn message_err(text: &str) {
    unsafe {
        let m = wide(text);
        let c = wide("WubiLexRS");
        MessageBoxW(app().hwnd, m.as_ptr(), c.as_ptr(), MB_OK | MB_ICONERROR);
    }
}

fn add_page(h: HWND, page: u32) {
    app().pages.push((h, page));
}

// ------------------------------------------------------------ 界面

unsafe fn init_ui(hwnd: HWND) {
    let font = GetStockObject(DEFAULT_GUI_FONT) as HFONT;
    APP = Box::into_raw(Box::new(App {
        hwnd,
        page: 0,
        lex: lex::Lex::new(),
        lex_path: None,
        phrase: phrase::PhraseDb::new(),
        font,
        pages: Vec::new(),
        file_rows: Vec::new(),
        opened: Vec::new(),
        filter: String::new(),
        display_rows: Vec::new(),
    }));

    let tab = create_child(hwnd, "SysTabControl32", "", WS_TABSTOP, 8, 8, 1060, 660, ID_TAB);
    set_font(tab);
    for (i, name) in ["词库", "短语", "反查", "设置"].iter().enumerate() {
        let mut text = wide(name);
        let mut item = TCITEMW {
            mask: TCIF_TEXT,
            dwState: 0,
            dwStateMask: 0,
            pszText: text.as_mut_ptr(),
            cchTextMax: 0,
            iImage: 0,
            lParam: 0,
        };
        SendMessageW(tab, TCM_INSERTITEMW, i, &mut item as *mut _ as isize);
        std::mem::forget(text);
    }

    // ---- 词库页
    let row1 = [
        (ID_OPEN, "打开码表", 90),
        (ID_LOAD_SYSTEM, "加载系统码表", 110),
        (ID_IMPORT_TEXT, "导入文本", 90),
        (ID_SAVE_LEX, "保存为码表", 100),
        (ID_INSTALL_SYSTEM, "安装到系统", 100),
    ];
    let mut x = 16;
    for (id, text, w) in row1 {
        let b = button(hwnd, text, x, 44, w, 28, id);
        add_page(b, 0);
        x += w + 6;
    }
    let row2 = [
        (ID_EXPORT_TXT, "导出TXT", 90),
        (ID_EXPORT_CSV, "导出CSV", 90),
        (ID_EXPORT_JSON, "导出JSON", 100),
        (ID_DEDUPE, "去重", 70),
        (ID_TO_TRAD, "简→繁", 70),
        (ID_TO_SIMP, "繁→简", 70),
        (ID_STATS, "统计", 70),
    ];
    x = 16;
    for (id, text, w) in row2 {
        let b = button(hwnd, text, x, 78, w, 28, id);
        add_page(b, 0);
        x += w + 6;
    }
    // 左侧：已打开/系统码表列表（第一列文件名，第二列状态，双击载入）
    let files = listview(hwnd, 16, 114, 300, 480, ID_FILES, &[("码表文件", 190), ("状态", 90)]);
    add_page(files, 0);
    // 左侧列表下方：显示选中码表的完整路径
    let fp = label_id(hwnd, "（选中左侧码表查看完整路径）", 16, 560, 300, ID_FILE_PATH);
    add_page(fp, 0);
    // 右侧顶部：搜索 / 删除
    let se = edit_box(hwnd, 0, 326, 114, 300, 26, ID_SEARCH_EDIT);
    add_page(se, 0);
    let sg = button(hwnd, "搜索", 632, 114, 70, 26, ID_SEARCH_GO);
    add_page(sg, 0);
    let sc = button(hwnd, "清空", 708, 114, 70, 26, ID_SEARCH_CLEAR);
    add_page(sc, 0);
    let de = button(hwnd, "删除选中", 784, 114, 90, 26, ID_DELETE_ENTRY);
    add_page(de, 0);
    let entries = listview(hwnd, 326, 148, 740, 440, ID_ENTRIES, &[("编码", 110), ("词条", 520), ("权重", 90)]);
    add_page(entries, 0);
    // 右侧底部：新增词条 / 修改权重
    let lc = label_id(hwnd, "编码", 326, 600, 32, ID_LBL_CODE);
    add_page(lc, 0);
    let ec = edit_box(hwnd, 0, 358, 600, 90, 24, ID_ADD_CODE);
    add_page(ec, 0);
    let lw = label_id(hwnd, "词条", 454, 600, 32, ID_LBL_WORD);
    add_page(lw, 0);
    let ew = edit_box(hwnd, 0, 486, 600, 200, 24, ID_ADD_WORD);
    add_page(ew, 0);
    let lt = label_id(hwnd, "权重", 692, 600, 32, ID_LBL_WEIGHT);
    add_page(lt, 0);
    let et = edit_box(hwnd, 0, 724, 600, 50, 24, ID_ADD_WEIGHT);
    add_page(et, 0);
    let ae = button(hwnd, "新增/更新", 780, 600, 90, 26, ID_ADD_ENTRY);
    add_page(ae, 0);
    let sw = button(hwnd, "改权重", 876, 600, 80, 26, ID_SET_WEIGHT);
    add_page(sw, 0);
    let me = button(hwnd, "修改选中", 962, 600, 90, 26, ID_EDIT_ENTRY);
    add_page(me, 0);
    unsafe {
        set_text(GetDlgItem(hwnd, ID_ADD_WEIGHT), "1");
    }

    // ---- 短语页：默认自动载入系统自定义短语，编辑后点「保存」立即生效
    let prow = [
        (ID_PHRASE_SAVE, "保存", 90),
        (ID_PHRASE_SAMPLE, "插入示例", 90),
    ];
    x = 16;
    for (id, text, w) in prow {
        let b = button(hwnd, text, x, 44, w, 28, id);
        add_page(b, 1);
        x += w + 6;
    }
    let pl1 = label(hwnd, "编码", 224, 51, 32);
    add_page(pl1, 1);
    let pc = edit_box(hwnd, 0, 262, 44, 90, 26, ID_PHRASE_ADD_CODE);
    add_page(pc, 1);
    let pl2 = label(hwnd, "短语", 358, 51, 32);
    add_page(pl2, 1);
    let pt = edit_box(hwnd, 0, 396, 44, 300, 26, ID_PHRASE_ADD_TEXT);
    add_page(pt, 1);
    let pb = button(hwnd, "新增/更新", 702, 44, 100, 26, ID_PHRASE_ADD);
    add_page(pb, 1);
    let pe = edit_box(
        hwnd,
        ES_MULTILINE | ES_WANTRETURN | ES_AUTOVSCROLL | WS_VSCROLL,
        16,
        80,
        1050,
        560,
        ID_PHRASE_EDIT,
    );
    add_page(pe, 1);

    // ---- 反查页
    let qe = edit_box(hwnd, 0, 16, 48, 360, 28, ID_QUERY_EDIT);
    add_page(qe, 2);
    let qb = button(hwnd, "查询编码", 386, 48, 90, 28, ID_QUERY_BTN);
    add_page(qb, 2);
    let qr = edit_box(
        hwnd,
        ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL | WS_VSCROLL,
        16,
        84,
        1050,
        555,
        ID_QUERY_RESULT,
    );
    add_page(qr, 2);

    // ---- 设置页
    let c1 = checkbox(
        hwnd,
        "中文输入时使用英文标点（勾选后：数字、字母后的标点都是英文；不勾选：中文标点）",
        16,
        48,
        700,
        ID_PUNCT_CHECK,
    );
    add_page(c1, 3);
    let c2 = checkbox(hwnd, "英文标点默认使用半角输入模式", 16, 80, 500, ID_HALF_CHECK);
    add_page(c2, 3);
    let c3 = checkbox(hwnd, "启用拼音混输（五笔+拼音）", 16, 112, 500, ID_MIX_CHECK);
    add_page(c3, 3);
    let c4 = checkbox(hwnd, "启用微软五笔 EUDP（短语库由系统读取）", 16, 144, 500, ID_EUDP_CHECK);
    add_page(c4, 3);
    let c5 = checkbox(hwnd, "开机自动启动（托盘常驻）", 16, 176, 500, ID_STARTUP_CHECK);
    add_page(c5, 3);
    let lb = label(hwnd, "候选词数量（3~9，0 表示固定宽度）：", 16, 218, 280);
    add_page(lb, 3);
    let ce = edit_box(hwnd, 0, 300, 214, 60, 26, ID_CAND_EDIT);
    add_page(ce, 3);
    let sp = button(hwnd, "保存设置", 16, 256, 120, 30, ID_APPLY_SETTINGS);
    add_page(sp, 3);
    let rp = button(hwnd, "保存并重启输入法", 146, 256, 150, 30, ID_RESTART_IME);
    add_page(rp, 3);
    let tg = button(hwnd, "一键切换中英文标点", 306, 256, 170, 30, ID_PUNCT_TOGGLE);
    add_page(tg, 3);
    let os = button(hwnd, "打开系统输入法设置", 486, 256, 170, 30, ID_OPEN_IME_SETTINGS);
    add_page(os, 3);
    let rh = button(hwnd, "修复输入法", 126, 296, 150, 30, ID_REPAIR_IME);
    add_page(rh, 3);
    let tg2 = button(hwnd, "切换中/英文输入模式（Shift，英文可连续输入）", 306, 296, 300, 30, ID_TOGGLE_IME);
    add_page(tg2, 3);
    let ab = button(hwnd, "关于", 16, 296, 100, 30, ID_ABOUT);
    add_page(ab, 3);
    let c6 = checkbox(
        hwnd,
        "四码唯一时自动上屏（关闭后 4 个字母打完不会立即上屏，更适合中英混打；拼音混输时单独生效）",
        16,
        340,
        900,
        ID_AUTOFINAL_CHECK,
    );
    add_page(c6, 3);
    let hint = label(
        hwnd,
        "连续输入英文：按 Ctrl + Alt + E（全局热键）或点上方按钮，程序会给当前窗口发送一次 Shift，\
         输入法切到英文模式后字母直接上屏，可以连续输入英文；再按一次切回中文。\n\
         说明：五笔中文模式下最多取 4 个码，第 4 码命中就会上屏，这是输入法自身的行为，\
         所以连续英文请用英文模式（Shift）。\n\
         提示：Windows 自带 Ctrl + . 切换中英文标点；标点设置与系统设置是同一个开关，修改后点「保存并重启输入法」立即生效。",
        16,
        376,
        1000,
    );
    add_page(hint, 3);

    let status = create_child(hwnd, "STATIC", "就绪", 0, 10, 690, 1040, 18, ID_STATUS);
    set_font(status);

    position_controls();
    show_page(0);
    sync_settings();
    refresh_files();
    refresh_entries();

    // 启动时自动载入系统码表
    let mut startup = String::new();
    if let Some(p) = settings::find_system_lex() {
        load_lex_file(&p);
        startup.push_str(&format!("已载入系统码表：{}", p));
    }
    // 启动时自动载入系统自定义短语（不用再点「加载」）
    let n = load_system_phrase_auto();
    if n > 0 {
        if !startup.is_empty() {
            startup.push_str("；");
        }
        startup.push_str(&format!("已载入系统短语 {} 条", n));
    }
    update_file_path_label();
    if !startup.is_empty() {
        set_status(&startup);
    }
}

/// 载入系统自定义短语库（%AppData%\Microsoft\InputMethod\Chs\ChsWubiEUDPv*.lex）。
/// 返回载入的短语条数；没有找到时返回 0（此时编辑器为空，保存即新建短语库）。
fn load_system_phrase_auto() -> usize {
    for p in phrase::system_phrase_paths() {
        if std::path::Path::new(&p).exists() {
            match phrase::PhraseDb::load_binary(&p) {
                Ok(db) => {
                    let n = db.len();
                    app().phrase = db;
                    sync_phrase_text();
                    return n;
                }
                Err(_) => continue,
            }
        }
    }
    app().phrase = phrase::PhraseDb::new();
    sync_phrase_text();
    0
}

unsafe fn position_controls() {
    // 位置在 layout 里统一处理，这里只处理与窗口大小无关的按钮行
}

unsafe fn layout(w: i32, h: i32) {
    let tab = GetDlgItem(app().hwnd, ID_TAB);
    let status = GetDlgItem(app().hwnd, ID_STATUS);
    MoveWindow(tab, 8, 8, w - 16, h - 44, 1);
    MoveWindow(status, 10, h - 24, w - 20, 18, 1);
    let content_w = w - 32;

    // 词库页左侧：码表文件列表
    MoveWindow(GetDlgItem(app().hwnd, ID_FILES), 16, 114, 300, h - 114 - 60, 1);
    // 选中码表后，列表下方显示该文件的完整路径
    MoveWindow(GetDlgItem(app().hwnd, ID_FILE_PATH), 16, h - 56, 300, 18, 1);

    // 词库页右侧：搜索行 + 词条列表 + 底部编辑行
    let right_w = (content_w - 310).max(420);
    let search_w = (right_w - 270).max(120);
    MoveWindow(GetDlgItem(app().hwnd, ID_SEARCH_EDIT), 326, 114, search_w, 26, 0);
    let sx = 326 + search_w + 6;
    MoveWindow(GetDlgItem(app().hwnd, ID_SEARCH_GO), sx, 114, 70, 26, 0);
    MoveWindow(GetDlgItem(app().hwnd, ID_SEARCH_CLEAR), sx + 76, 114, 70, 26, 0);
    MoveWindow(GetDlgItem(app().hwnd, ID_DELETE_ENTRY), sx + 152, 114, 90, 26, 0);
    MoveWindow(GetDlgItem(app().hwnd, ID_ENTRIES), 326, 148, right_w, h - 148 - 92, 1);

    let by = h - 84;
    MoveWindow(GetDlgItem(app().hwnd, ID_LBL_CODE), 326, by + 5, 32, 18, 0);
    MoveWindow(GetDlgItem(app().hwnd, ID_ADD_CODE), 358, by + 2, 90, 24, 0);
    MoveWindow(GetDlgItem(app().hwnd, ID_LBL_WORD), 454, by + 5, 32, 18, 0);
    MoveWindow(GetDlgItem(app().hwnd, ID_ADD_WORD), 486, by + 2, 200, 24, 0);
    MoveWindow(GetDlgItem(app().hwnd, ID_LBL_WEIGHT), 692, by + 5, 32, 18, 0);
    MoveWindow(GetDlgItem(app().hwnd, ID_ADD_WEIGHT), 724, by + 2, 50, 24, 0);
    MoveWindow(GetDlgItem(app().hwnd, ID_ADD_ENTRY), 780, by, 90, 26, 0);
    MoveWindow(GetDlgItem(app().hwnd, ID_SET_WEIGHT), 876, by, 80, 26, 0);
    MoveWindow(GetDlgItem(app().hwnd, ID_EDIT_ENTRY), 962, by, 90, 26, 0);

    // 其它页
    MoveWindow(GetDlgItem(app().hwnd, ID_PHRASE_EDIT), 16, 80, content_w, h - 80 - 34, 1);
    MoveWindow(GetDlgItem(app().hwnd, ID_QUERY_EDIT), 16, 48, 360, 28, 1);
    MoveWindow(GetDlgItem(app().hwnd, ID_QUERY_RESULT), 16, 84, content_w, h - 84 - 34, 1);
}

unsafe fn show_page(page: u32) {
    app().page = page;
    for (h, p) in &app().pages {
        ShowWindow(*h, if *p == page { SW_SHOW } else { SW_HIDE });
    }
    unsafe {
        let h = app().hwnd;
        let mut rect: RECT = std::mem::zeroed();
        GetClientRect(h, &mut rect);
        layout(rect.right - rect.left, rect.bottom - rect.top);
        // 切换页后整窗重绘，避免上一页控件消失后留下残影
        InvalidateRect(h, std::ptr::null(), 1);
        UpdateWindow(h);
    }
}

// ------------------------------------------------------------ 数据刷新

fn refresh_files() {
    unsafe {
        let lv = GetDlgItem(app().hwnd, ID_FILES);
        lv_clear(lv);
        let a = app();
        a.file_rows.clear();

        let mut rows: Vec<(String, String, Option<String>)> = Vec::new();
        // 1) 系统码表（安装目标）：只显示实际存在的文件
        let targets = settings::target_lex_paths();
        for p in &targets {
            if !std::path::Path::new(p).exists() {
                continue;
            }
            let size = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
            let name = p.rsplit('\\').next().unwrap_or(p).to_string();
            let cur = a.lex_path.as_deref() == Some(p.as_str());
            let state = if cur {
                format!("当前载入 {}", human_size(size))
            } else {
                human_size(size)
            };
            rows.push((name, state, Some(p.clone())));
        }
        if rows.is_empty() {
            rows.push((
                "系统码表（未安装）".to_string(),
                "点「安装到系统」写入".to_string(),
                None,
            ));
        }
        // 2) 本程序打开过的码表
        for p in a.opened.clone() {
            if targets.iter().any(|t| t == &p) {
                continue;
            }
            let name = p.rsplit('\\').next().unwrap_or(&p).to_string();
            let exists = std::path::Path::new(&p).exists();
            let state = if !exists {
                "文件已删除".to_string()
            } else if a.lex_path.as_deref() == Some(p.as_str()) {
                "当前载入".to_string()
            } else {
                "已打开".to_string()
            };
            rows.push((name, state, Some(p)));
        }
        // 3) 当前载入但不在上面两类的（如拖入/临时路径）
        if let Some(cur) = &a.lex_path {
            if !rows.iter().any(|(_, _, q)| q.as_deref() == Some(cur.as_str())) {
                let name = cur.rsplit('\\').next().unwrap_or(cur).to_string();
                rows.push((name, "当前载入".to_string(), Some(cur.clone())));
            }
        }
        // 4) 新建的空码表
        if a.lex_path.is_none() && !a.lex.is_empty() {
            rows.push(("未命名（新建）".to_string(), "编辑中".to_string(), None));
        }

        for (i, (name, state, path)) in rows.iter().enumerate() {
            lv_add(lv, i as i32, &[name.clone(), state.clone()]);
            a.file_rows.push(path.clone());
        }
    }
    update_file_path_label();
}

/// 左侧码表列表选中行变化时，在列表下方显示该文件的真实路径
fn update_file_path_label() {
    unsafe {
        let lv = GetDlgItem(app().hwnd, ID_FILES);
        let idx = SendMessageW(lv, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize) as i32;
        let text = if idx >= 0 {
            match app().file_rows.get(idx as usize).cloned().flatten() {
                Some(p) => p,
                None => "（未保存的新空码表，点「保存为码表」后才有路径）".to_string(),
            }
        } else {
            "（选中左侧码表查看完整路径）".to_string()
        };
        set_text(GetDlgItem(app().hwnd, ID_FILE_PATH), &text);
    }
}

/// 把短语页「编码 / 短语」两个输入框的内容插入编辑器（同编码则替换），保持原有顺序
fn phrase_insert_from_edits() -> Result<(), String> {
    unsafe {
        let code = get_text(GetDlgItem(app().hwnd, ID_PHRASE_ADD_CODE)).trim().to_string();
        let text = get_text(GetDlgItem(app().hwnd, ID_PHRASE_ADD_TEXT)).trim().to_string();
        if code.is_empty() {
            return Err("请先填写编码".to_string());
        }
        if text.is_empty() {
            return Err("请先填写短语内容".to_string());
        }
        if code.contains('=') || code.chars().any(|c| c.is_whitespace()) {
            return Err("编码里不能有等号或空白字符".to_string());
        }
        let cur = get_text(GetDlgItem(app().hwnd, ID_PHRASE_EDIT));
        let mut lines: Vec<(String, String)> = Vec::new();
        for line in cur.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let (c, t) = match line.split_once('=') {
                Some((c, t)) => (c.trim().to_string(), t.trim().to_string()),
                None => (line.to_string(), String::new()),
            };
            if c.is_empty() || c == code {
                continue;
            }
            lines.push((c, t));
        }
        lines.push((code, text));
        let mut out = String::new();
        for (c, t) in &lines {
            out.push_str(&format!("{}={}\r\n", c, t));
        }
        set_text(GetDlgItem(app().hwnd, ID_PHRASE_EDIT), &out);
        set_text(GetDlgItem(app().hwnd, ID_PHRASE_ADD_CODE), "");
        set_text(GetDlgItem(app().hwnd, ID_PHRASE_ADD_TEXT), "");
    }
    Ok(())
}

/// 读取右侧列表当前选中的行 → (编码, 词条)
fn selected_pairs() -> Vec<(String, String)> {
    unsafe {
        let lv = GetDlgItem(app().hwnd, ID_ENTRIES);
        let mut out = Vec::new();
        let mut idx = SendMessageW(lv, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize) as i32;
        while idx >= 0 {
            if let Some((c, w)) = app().display_rows.get(idx as usize) {
                out.push((c.clone(), w.clone()));
            }
            idx = SendMessageW(lv, LVM_GETNEXTITEM, idx as usize, LVNI_SELECTED as isize) as i32;
        }
        out
    }
}

fn refresh_entries() {
    unsafe {
        let lv = GetDlgItem(app().hwnd, ID_ENTRIES);
        lv_clear(lv);
        let a = app();
        const LIMIT: usize = 5000;
        let filter = a.filter.trim().to_ascii_lowercase();

        // 先取出要显示的行，避免与 app 的可变借用冲突
        let picks: Vec<(String, String, u16)> = {
            let sorted = a.lex.sorted_entries();
            let mut v: Vec<(String, String, u16)> = Vec::new();
            for e in sorted.iter() {
                if !filter.is_empty() {
                    let hit = e.code.to_ascii_lowercase().contains(&filter)
                        || e.word.to_ascii_lowercase().contains(&filter);
                    if !hit {
                        continue;
                    }
                }
                if v.len() >= LIMIT {
                    break;
                }
                v.push((e.code.clone(), e.word.clone(), e.weight));
            }
            v
        };
        let total = a.lex.len();
        a.display_rows.clear();
        for (i, (code, word, weight)) in picks.iter().enumerate() {
            lv_add(lv, i as i32, &[code.clone(), word.clone(), weight.to_string()]);
            a.display_rows.push((code.clone(), word.clone()));
        }
        let mut msg = format!("共 {} 个词条 / {} 个编码", total, a.lex.statistics().codes);
        if !filter.is_empty() {
            msg.push_str(&format!("（筛选「{}」命中 {} 条）", a.filter.trim(), picks.len()));
        } else if total > LIMIT {
            msg.push_str(&format!("（列表仅显示前 {} 条）", LIMIT));
        }
        set_status(&msg);
    }
}

// ------------------------------------------------------------ 动作

fn load_lex_file(path: &str) {
    let (loaded, err) = if lex::is_text_lex(path) {
        let mut l = lex::Lex::new();
        match l.import_text_file(path) {
            Ok(_) => (Some(l), None),
            Err(e) => (None, Some(e)),
        }
    } else {
        match lex::Lex::load_binary(path) {
            Ok(l) => (Some(l), None),
            Err(e) => (None, Some(e)),
        }
    };
    match (loaded, err) {
        (Some(l), _) => {
            app().lex = l;
            app().lex_path = Some(path.to_string());
            if !app().opened.iter().any(|p| p == path) {
                app().opened.push(path.to_string());
            }
            refresh_entries();
            refresh_files();
        }
        (None, Some(e)) => message_err(&e),
        _ => {}
    }
}

fn save_dialog(title: &str, filter: &[(&str, &str)], ext: &str) -> Option<String> {
    unsafe { save_file_dialog(app().hwnd, title, filter, ext) }
}

fn open_dialog(title: &str, filter: &[(&str, &str)]) -> Option<String> {
    unsafe { open_file_dialog(app().hwnd, title, filter) }
}

fn do_export(kind: i32) {
    let (title, filter, ext) = match kind {
        ID_EXPORT_TXT => ("导出为文本码表", vec![("文本文件", "*.txt")], "txt"),
        ID_EXPORT_CSV => ("导出为 CSV", vec![("CSV 文件", "*.csv")], "csv"),
        _ => ("导出为 JSON", vec![("JSON 文件", "*.json")], "json"),
    };
    if let Some(path) = save_dialog(title, &filter, ext) {
        let r = match kind {
            ID_EXPORT_TXT => app().lex.export_text(&path),
            ID_EXPORT_CSV => app().lex.export_csv(&path),
            _ => app().lex.export_json(&path),
        };
        match r {
            Ok(()) => set_status(&format!("已导出：{}", path)),
            Err(e) => message_err(&e),
        }
    }
}

fn checked(id: i32) -> bool {
    unsafe { SendMessageW(GetDlgItem(app().hwnd, id), BM_GETCHECK, 0, 0) as usize == BST_CHECKED }
}

fn sync_settings() {
    unsafe {
        let h = app().hwnd;
        let values = [
            (ID_PUNCT_CHECK, settings::use_english_punctuation()),
            (ID_HALF_CHECK, settings::half_width_input()),
            (ID_MIX_CHECK, settings::pinyin_mix()),
            (ID_STARTUP_CHECK, settings::startup_enabled()),
            (
                ID_EUDP_CHECK,
                settings::get_dword(settings::CHS_SETTINGS, "Enable Wubi EUDP", 0) == 1,
            ),
            (ID_AUTOFINAL_CHECK, settings::auto_finalize()),
        ];
        for (id, on) in values {
            SendMessageW(
                GetDlgItem(h, id),
                BM_SETCHECK,
                if on { BST_CHECKED } else { BST_UNCHECKED },
                0,
            );
        }
        set_text(GetDlgItem(h, ID_CAND_EDIT), &settings::max_candidates().to_string());
    }
}

fn apply_settings(restart: bool) {
    let punct = checked(ID_PUNCT_CHECK);
    let half = checked(ID_HALF_CHECK);
    let mix = checked(ID_MIX_CHECK);
    let startup = checked(ID_STARTUP_CHECK);
    let eudp = checked(ID_EUDP_CHECK);
    settings::set_use_english_punctuation(punct);
    settings::set_half_width_input(half);
    settings::set_pinyin_mix(mix);
    settings::set_auto_finalize(checked(ID_AUTOFINAL_CHECK));
    settings::enable_wubi_eudp(eudp);
    let cand_text = unsafe { get_text(GetDlgItem(app().hwnd, ID_CAND_EDIT)) };
    if let Ok(n) = cand_text.trim().parse::<u32>() {
        settings::set_max_candidates(n);
    }
    let exe = std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
    settings::set_startup(startup, &exe);
    match settings::restart_ctfmon() {
        Ok(()) => set_status(&format!(
            "设置已保存{}。当前：{}",
            if restart { "，并已重启输入法服务" } else { "" },
            settings::punctuation_label()
        )),
        Err(e) => message_err(&e),
    }
}

fn do_query() {
    unsafe {
        let q = get_text(GetDlgItem(app().hwnd, ID_QUERY_EDIT)).trim().to_string();
        if q.is_empty() {
            return;
        }
        let mut out = String::new();
        let hits = app().lex.find_by_word(&q);
        if hits.is_empty() {
            out.push_str(&format!("「{}」没有找到对应的编码。\n\n", q));
        } else {
            out.push_str(&format!("「{}」的编码：\n", q));
            for e in &hits {
                out.push_str(&format!("    {}   （权重 {}）\n", e.code, e.weight));
            }
            out.push('\n');
        }
        let mut chars = String::new();
        for c in q.chars() {
            let one: String = c.to_string();
            match app().lex.find_by_word(&one).first() {
                Some(e) => chars.push_str(&format!("{}={}  ", c, e.code)),
                None => chars.push_str(&format!("{}=?  ", c)),
            }
        }
        if !chars.is_empty() {
            out.push_str(&format!("单字编码：\n    {}\n", chars));
        }
        set_text(GetDlgItem(app().hwnd, ID_QUERY_RESULT), &out);
    }
}

fn sync_phrase_text() {
    unsafe {
        let mut lines = String::new();
        let mut items: Vec<&phrase::Phrase> = app().phrase.items.iter().collect();
        items.sort_by(|a, b| a.code.cmp(&b.code).then(a.candidate.cmp(&b.candidate)));
        for p in items {
            lines.push_str(&format!("{}={}\r\n", p.code, p.text));
        }
        set_text(GetDlgItem(app().hwnd, ID_PHRASE_EDIT), &lines);
    }
}

fn phrase_from_editor() -> phrase::PhraseDb {
    let mut db = phrase::PhraseDb::new();
    unsafe {
        let text = get_text(GetDlgItem(app().hwnd, ID_PHRASE_EDIT));
        db.import_text_str(&text);
    }
    db
}

fn do_command(id: i32) {
    match id {
        ID_OPEN => {
            if let Some(p) = open_dialog(
                "打开码表",
                &[
                    ("码表文件", "*.lex;*.txt;*.csv;*.json"),
                    ("二进制码表", "*.lex"),
                    ("文本码表", "*.txt"),
                    ("所有文件", "*.*"),
                ],
            ) {
                load_lex_file(&p);
            }
        }
        ID_LOAD_SYSTEM => match settings::find_system_lex() {
            Some(p) => load_lex_file(&p),
            None => message_err(
                "系统里没有找到微软五笔码表（C:\\Windows\\InputMethod\\CHS\\ChsWubi*.lex）。\n请先在 Windows 设置里添加「微软五笔」输入法。",
            ),
        },
        ID_IMPORT_TEXT => {
            if let Some(p) = open_dialog(
                "导入文本码表（作为当前码表）",
                &[("文本码表", "*.txt;*.yaml;*.ini"), ("所有文件", "*.*")],
            ) {
                let mut l = lex::Lex::new();
                match l.import_text_file(&p) {
                    Ok(_) => {
                        let total = l.len();
                        app().lex = l;
                        app().lex_path = Some(p.clone());
                        app().filter.clear();
                        unsafe {
                            set_text(GetDlgItem(app().hwnd, ID_SEARCH_EDIT), "");
                        }
                        if !app().opened.iter().any(|x| x == &p) {
                            app().opened.push(p.clone());
                        }
                        refresh_entries();
                        refresh_files();
                        set_status(&format!("已从文本导入 {} 条，作为当前码表：{}", total, p));
                    }
                    Err(e) => message_err(&e),
                }
            }
        }
        ID_SAVE_LEX => {
            if let Some(p) = save_dialog("保存码表（备份）", &[("二进制码表", "*.lex")], "lex") {
                match app().lex.save_binary(&p) {
                    Ok(()) => {
                        app().lex_path = Some(p.clone());
                        if !app().opened.iter().any(|x| x == &p) {
                            app().opened.push(p.clone());
                        }
                        refresh_files();
                        set_status(&format!("已保存码表：{}", p));
                    }
                    Err(e) => message_err(&e),
                }
            }
        }
        ID_INSTALL_SYSTEM => match app().lex.to_bytes() {
            Ok(bytes) => {
                if app().lex.len() == 0 {
                    message_err(
                        "当前码表是空的，安装后会让系统五笔无字可打。\n\n请先「打开码表」或「导入文本」，再安装到系统。",
                    );
                    return;
                }
                if !win32::is_elevated() {
                    // 未提权：把码表写到临时文件，再以管理员权限重新启动本程序完成安装
                    let tmp = std::env::temp_dir().join("WubiLexRS_install.lex");
                    if let Err(e) = fs::write(&tmp, &bytes) {
                        message_err(&format!("写入临时文件失败：{}", e));
                        return;
                    }
                    let exe = std::env::current_exe().unwrap_or_default();
                    let params = format!("--install \"{}\"", tmp.display());
                    match win32::shell_execute_runas(&exe.to_string_lossy(), &params) {
                        Ok(()) => message(
                            "安装系统码表需要管理员权限，已请求 UAC 提权。\n\n请在弹窗中点击「是」，\n安装完成后会弹出结果提示。",
                        ),
                        Err(e) => message_err(&e),
                    }
                } else {
                    match settings::install_lex_bytes(&bytes) {
                        Ok((paths, skipped)) => {
                            let mut text = format!(
                                "已写入系统码表：\n{}\n\n输入法已自动重载：新窗口和安装前就已打开的窗口都会立即使用新码表。\n如果个别旧窗口仍然切不到五笔，点「设置 → 修复输入法」即可一键恢复，\n或者在该窗口按一次 Win+空格 切走再切回「微软五笔」。\n原文件已备份为 *.bak。",
                                paths.join("\n")
                            );
                            if !skipped.is_empty() {
                                text.push_str(&format!(
                                    "\n\n以下文件正被输入法占用，已跳过（不影响 Win10/11 使用）：\n{}",
                                    skipped.join("\n")
                                ));
                            }
                            message(&text);
                            refresh_files();
                        }
                        Err(e) => message_err(&e),
                    }
                }
            }
            Err(e) => message_err(&e),
        },
        ID_EXPORT_TXT | ID_EXPORT_CSV | ID_EXPORT_JSON => do_export(id),
        ID_DEDUPE => {
            let n = app().lex.dedupe_keep_best();
            refresh_entries();
            set_status(&format!("去重完成，移除 {} 条重复记录", n));
        }
        ID_TO_TRAD | ID_TO_SIMP => {
            let trad = id == ID_TO_TRAD;
            let n = app().lex.convert_simplified(trad);
            refresh_entries();
            set_status(&format!("简繁转换完成，{} 条词条有变化", n));
        }
        ID_STATS => {
            let s = app().lex.statistics();
            let mut msg = format!(
                "词条总数：{}\n不同编码：{}\n不同词条：{}\n1 码：{}\n2 码：{}\n3 码：{}\n4 码：{}\n\n首字母分布：\n",
                s.entries, s.codes, s.words, s.by_len[1], s.by_len[2], s.by_len[3], s.by_len[4]
            );
            for (i, n) in s.letters.iter().enumerate() {
                if *n > 0 {
                    msg.push_str(&format!("{}: {}  ", (b'a' + i as u8) as char, n));
                }
            }
            message(&msg);
        }
        ID_SEARCH_GO => {
            app().filter = edit_text(ID_SEARCH_EDIT);
            refresh_entries();
        }
        ID_SEARCH_CLEAR => {
            app().filter.clear();
            unsafe { set_text(GetDlgItem(app().hwnd, ID_SEARCH_EDIT), ""); }
            refresh_entries();
        }
        ID_ADD_ENTRY => {
            let code = edit_text(ID_ADD_CODE).trim().to_ascii_lowercase();
            let word = edit_text(ID_ADD_WORD).trim().to_string();
            if word.is_empty() {
                message_err("请填写「词条」内容。");
                return;
            }
            if code.is_empty() || code.len() > 4 || !code.chars().all(|c| c.is_ascii_lowercase()) {
                message_err("「编码」必须是 1~4 个英文字母（五笔编码）。");
                return;
            }
            let weight: u16 = edit_text(ID_ADD_WEIGHT).trim().parse().unwrap_or(crate::lex::DEFAULT_WEIGHT);
            let added = app().lex.add(&code, &word, weight);
            refresh_entries();
            refresh_files();
            if added {
                set_status(&format!("已新增：{} = {}（权重 {}）", code, word, weight));
            } else {
                set_status(&format!("已更新：{} = {} 的权重为 {}", code, word, weight));
            }
        }
        ID_SET_WEIGHT => {
            let pairs = selected_pairs();
            if pairs.is_empty() {
                message_err("请先在右侧「词条列表」里选中要修改的行（可按住 Ctrl 或 Shift 多选）。");
                return;
            }
            let weight: u16 = edit_text(ID_ADD_WEIGHT).trim().parse().unwrap_or(crate::lex::DEFAULT_WEIGHT);
            let n = app().lex.set_weight_pairs(&pairs, weight);
            refresh_entries();
            set_status(&format!("已把 {} 条记录的权重改为 {}", n, weight));
        }
        ID_EDIT_ENTRY => {
            let pairs = selected_pairs();
            if pairs.len() != 1 {
                message_err("请先在右侧列表里只选中一行，再点「修改选中」。");
                return;
            }
            let (old_code, old_word) = pairs[0].clone();
            let code = edit_text(ID_ADD_CODE).trim().to_ascii_lowercase();
            let word = edit_text(ID_ADD_WORD).trim().to_string();
            if word.is_empty() {
                message_err("请填写「词条」内容。");
                return;
            }
            if code.is_empty() || code.len() > 4 || !code.chars().all(|c| c.is_ascii_lowercase()) {
                message_err("「编码」必须是 1~4 个英文字母（五笔编码）。");
                return;
            }
            let weight: u16 = edit_text(ID_ADD_WEIGHT).trim().parse().unwrap_or(1);
            let removed = app().lex.remove_pairs(&[(old_code.clone(), old_word.clone())]);
            app().lex.add(&code, &word, weight);
            refresh_entries();
            refresh_files();
            set_status(&format!(
                "已修改 {} 条：{} = {} → {} = {}（权重 {}）",
                removed, old_code, old_word, code, word, weight
            ));
        }
        ID_DELETE_ENTRY => {
            let pairs = selected_pairs();
            if pairs.is_empty() {
                message_err("请先在右侧「词条列表」里选中要删除的行（可按住 Ctrl 或 Shift 多选）。");
                return;
            }
            let n = app().lex.remove_pairs(&pairs);
            refresh_entries();
            refresh_files();
            set_status(&format!("已删除 {} 条记录", n));
        }
        // 短语页：默认已自动载入系统短语；「保存」= 直接写入系统短语库并立即生效
        ID_PHRASE_SAVE => {
            let db = phrase_from_editor();
            if db.is_empty() {
                message_err("短语内容为空。每行一条，格式：编码=文本\n例如：zg=中国");
                return;
            }
            // 编码冲突时短语优先级最高：这里只统计并提示，不阻止保存
            let mut conflict = 0usize;
            for p in &db.items {
                if app().lex.entries.iter().any(|e| e.code == p.code) {
                    conflict += 1;
                }
            }
            match settings::install_phrase(&db) {
                Ok(paths) => {
                    let n = db.len();
                    app().phrase = db;
                    let mut msg = format!(
                        "已保存 {} 条短语到系统（立即生效）：\n{}",
                        n,
                        paths.join("\n")
                    );
                    if conflict > 0 {
                        msg.push_str(&format!(
                            "\n\n其中 {} 个编码与当前码表重复；按系统规则，短语优先于码表显示。",
                            conflict
                        ));
                    }
                    message(&msg);
                }
                Err(e) => message_err(&e),
            }
        }
        ID_PHRASE_ADD => match phrase_insert_from_edits() {
            Ok(()) => {
                let n = phrase_from_editor().len();
                set_status(&format!(
                    "已加入短语，当前共 {} 条；点「保存」写入系统并立即生效",
                    n
                ));
            }
            Err(e) => message_err(&e),
        },
        ID_PHRASE_SAMPLE => unsafe {
            let sample = "zg=中国\r\ngj=国家\r\nrm=人民\r\nwubi=五笔\r\n";
            set_text(GetDlgItem(app().hwnd, ID_PHRASE_EDIT), sample);
        },
        ID_QUERY_BTN => do_query(),
        ID_APPLY_SETTINGS => apply_settings(false),
        ID_RESTART_IME => apply_settings(true),
        ID_OPEN_IME_SETTINGS => {
            let _ = std::process::Command::new("cmd")
                .args(["/c", "start", "ms-settings:regionlanguage"])
                .spawn();
        }
        ID_PUNCT_TOGGLE => {
            let v = !settings::use_english_punctuation();
            settings::set_use_english_punctuation(v);
            let _ = settings::restart_ctfmon();
            sync_settings();
            set_status(settings::punctuation_label());
        }
        ID_REPAIR_IME => match settings::repair_system_lex() {
            Ok(lines) => message(&format!("修复输入法：\n\n{}", lines.join("\n"))),
            Err(e) => message_err(&e),
        },
        ID_TOGGLE_IME => toggle_ime(),
        ID_ABOUT => message(
            "WubiLexRS —— 微软五笔码表/短语辅助工具（Rust 重写版）\n\n\
             · 完全离线，不包含任何联网功能\n\
             · 支持 imscwubi 二进制码表读写、文本/CSV/JSON 导入导出\n\
             · 支持短语库编辑与安装\n\
             · 支持中英文标点、半角、候选数等微软输入法设置\n\n\
             原版 WubiLex 由 aardio 编写。本程序为独立重写实现。",
        ),
        _ => {}
    }
}

// ------------------------------------------------------------ 中英文切换

/// 一键切换输入法的中文 / 英文模式：给前台窗口发一次 Shift。
/// 英文模式下字母直接上屏，可以连续输入英文；不新增/删除任何键盘布局。
fn toggle_ime() {
    send_shift_toggle();
    set_status(
        "已发送 Shift：输入法在中文/英文模式之间切换；英文模式下可以连续输入英文，\
         再按一次 Ctrl+Alt+E 切回中文",
    );
}

// ------------------------------------------------------------ 窗口过程

unsafe extern "system" fn wndproc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            init_ui(hwnd);
            unsafe {
                RegisterHotKey(hwnd, HOTKEY_IME, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x45);
            }
            0
        }
        WM_HOTKEY => {
            if wparam as i32 == HOTKEY_IME {
                toggle_ime();
            }
            0
        }
        WM_SIZE => {
            if APP != ptr::null_mut() {
                let w = (lparam & 0xFFFF) as i32;
                let h = ((lparam >> 16) & 0xFFFF) as i32;
                layout(w, h);
            }
            0
        }
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as i32;
            if id != ID_TAB {
                do_command(id);
            }
            0
        }
        WM_NOTIFY => {
            if APP != ptr::null_mut() && lparam != 0 {
                let hdr = &*(lparam as *const NMHDR);
                let tab = GetDlgItem(hwnd, ID_TAB);
                if hdr.hwndFrom == tab && hdr.code as i32 == TCN_SELCHANGE {
                    let page = SendMessageW(tab, TCM_GETCURSEL, 0, 0) as u32;
                    show_page(page);
                } else if hdr.code as i32 == -101 /* LVN_ITEMCHANGED */
                    && hdr.hwndFrom == GetDlgItem(hwnd, ID_FILES)
                {
                    // 左侧码表列表选中行变化 → 更新下方完整路径
                    update_file_path_label();
                } else if hdr.code as i32 == -3 /* NM_DBLCLK */ && hdr.hwndFrom == GetDlgItem(hwnd, ID_FILES) {
                    // 双击左侧码表列表：载入对应文件
                    let lv = GetDlgItem(hwnd, ID_FILES);
                    let idx = SendMessageW(lv, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize) as i32;
                    if idx >= 0 {
                        let path = app().file_rows.get(idx as usize).cloned().flatten();
                        match path {
                            Some(p) if std::path::Path::new(&p).exists() => load_lex_file(&p),
                            Some(p) => message_err(&format!("文件不存在：{}", p)),
                            None => {}
                        }
                    }
                } else if hdr.code as i32 == -3 /* NM_DBLCLK */
                    && hdr.hwndFrom == GetDlgItem(hwnd, ID_ENTRIES)
                {
                    // 双击右侧词条：把编码/词条/权重填入下方编辑框，便于修改
                    let lv = GetDlgItem(hwnd, ID_ENTRIES);
                    let idx = SendMessageW(lv, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize) as i32;
                    if idx >= 0 {
                        if let Some((code, word)) = app().display_rows.get(idx as usize).cloned() {
                            let weight = app()
                                .lex
                                .entries
                                .iter()
                                .find(|e| e.code == code && e.word == word)
                                .map(|e| e.weight)
                                .unwrap_or(1);
                            set_text(GetDlgItem(hwnd, ID_ADD_CODE), &code);
                            set_text(GetDlgItem(hwnd, ID_ADD_WORD), &word);
                            set_text(GetDlgItem(hwnd, ID_ADD_WEIGHT), &weight.to_string());
                        }
                    }
                }
            }
            0
        }
        WM_DESTROY => {
            unsafe {
                UnregisterHotKey(hwnd, HOTKEY_IME);
            }
            PostQuitMessage(0);
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn register_window_class(hinstance: HINSTANCE) -> bool {
    unsafe {
        let class_name = wide(CLS);
        let icon = LoadIconW(0, 32512usize as LPCWSTR); // IDI_APPLICATION
        let cursor = LoadCursorW(0, 32512usize as LPCWSTR); // IDC_ARROW
        let wc = WNDCLASSW {
            style: 0x0002, // CS_HREDRAW | CS_VREDRAW
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: icon,
            hCursor: cursor,
            hbrBackground: 6isize, // COLOR_WINDOW + 1
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        let atom = RegisterClassW(&wc);
        // 类名指针需要常驻，借堆内存保活
        std::mem::forget(class_name);
        atom != 0
    }
}

fn run_gui() -> i32 {
    unsafe {
        let mut icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES | ICC_TAB_CLASSES | 0x0000_0400, // ICC_STANDARD_CLASSES
        };
        InitCommonControlsEx(&icc);
        let _ = &mut icc;

        let hinstance = GetModuleHandleW(ptr::null());
        if !register_window_class(hinstance) {
            return 1;
        }
        let class_name = wide(CLS);
        let title = wide(WINDOW_TITLE);
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            80,
            60,
            1120,
            760,
            0,
            0,
            hinstance,
            ptr::null_mut(),
        );
        if hwnd == 0 {
            return 1;
        }
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        msg.wParam as i32
    }
}

// ------------------------------------------------------------ 命令行模式

fn cli(args: &[String]) -> Option<i32> {
    if args.len() < 2 {
        return None;
    }
    match args[1].as_str() {
        "--info" => {
            let path = args.get(2)?;
            match lex::Lex::load_binary(path) {
                Ok(l) => {
                    let s = l.statistics();
                    println!("文件：{}", path);
                    println!("词条：{}", s.entries);
                    println!("编码：{}", s.codes);
                    println!("词条去重：{}", s.words);
                    println!("1码 {} / 2码 {} / 3码 {} / 4码 {}", s.by_len[1], s.by_len[2], s.by_len[3], s.by_len[4]);
                    Some(0)
                }
                Err(e) => {
                    eprintln!("错误：{}", e);
                    Some(2)
                }
            }
        }
        "--extract" => {
            let src = args.get(2)?;
            let dst = args.get(3)?;
            match lex::Lex::load_binary(src) {
                Ok(l) => match l.export_text(dst) {
                    Ok(()) => {
                        println!("已导出 {} 条到 {}", l.len(), dst);
                        Some(0)
                    }
                    Err(e) => {
                        eprintln!("错误：{}", e);
                        Some(2)
                    }
                },
                Err(e) => {
                    eprintln!("错误：{}", e);
                    Some(2)
                }
            }
        }
        "--convert" => {
            let src = args.get(2)?;
            let dst = args.get(3)?;
            let mut l = lex::Lex::new();
            if let Err(e) = l.import_text_file(src) {
                eprintln!("错误：{}", e);
                return Some(2);
            }
            match l.save_binary(dst) {
                Ok(()) => {
                    println!("已转换 {} 条 -> {}", l.len(), dst);
                    Some(0)
                }
                Err(e) => {
                    eprintln!("错误：{}", e);
                    Some(2)
                }
            }
        }
        "--install" => {
            let path = args.get(2)?;
            let data = match std::fs::read(path) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("读取失败：{}", e);
                    return Some(2);
                }
            };
            match settings::install_lex_bytes(&data) {
                Ok((paths, skipped)) => {
                    let mut msg = format!("已写入系统码表：\n{}", paths.join("\n"));
                    msg.push_str("\n\n输入法已自动重载（旧窗口也包含在内）。如仍有个别窗口切不到五笔，运行 WubiLexRS.exe --refresh-ime 即可。");
                    if !skipped.is_empty() {
                        msg.push_str(&format!(
                            "\n\n以下文件正被输入法占用，已跳过：\n{}",
                            skipped.join("\n")
                        ));
                    }
                    let title = wide("WubiLexRS 安装成功");
                    let text = wide(&msg);
                    unsafe {
                        MessageBoxW(0, text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONINFORMATION);
                    }
                    let _ = std::fs::remove_file(path);
                    Some(0)
                }
                Err(e) => {
                    let title = wide("WubiLexRS 安装失败");
                    let text = wide(&e);
                    unsafe {
                        MessageBoxW(0, text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR);
                    }
                    Some(2)
                }
            }
        }
        "--validate" => {
            let path = args.get(2)?;
            match std::fs::read(path) {
                Ok(d) => match crate::lex::Lex::validate_bytes(&d) {
                    Ok(()) => {
                        println!("校验通过（{} 字节）", d.len());
                        Some(0)
                    }
                    Err(e) => {
                        println!("校验失败：{}", e);
                        Some(1)
                    }
                },
                Err(e) => {
                    eprintln!("读取失败：{}", e);
                    Some(2)
                }
            }
        }
        "--phrase-info" => {
            let path = args.get(2)?;
            match phrase::PhraseDb::load_binary(path) {
                Ok(db) => {
                    println!("短语条数：{}", db.len());
                    for p in db.items.iter().take(20) {
                        println!("{}={} (candidate {})", p.code, p.text, p.candidate);
                    }
                    Some(0)
                }
                Err(e) => {
                    eprintln!("错误：{}", e);
                    Some(2)
                }
            }
        }
        "--kill-ime" => {
            for line in settings::kill_ime_debug() {
                println!("{}", line);
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
            let after = std::process::Command::new("tasklist")
                .args(["/fi", "imagename eq ChsIME.exe"])
                .creation_flags(0x08000000)
                .output();
            if let Ok(o) = after {
                println!("after:\n{}", String::from_utf8_lossy(&o.stdout).trim());
            }
            Some(0)
        }
        "--refresh-ime" => {
            win32::refresh_input_method(win32::preferred_chinese_layout());
            println!("已向所有窗口重新下发中文输入法");
            Some(0)
        }
        "--toggle-ime" => {
            win32::send_shift_toggle();
            println!("已发送 Shift：切换输入法中文/英文模式（英文模式可连续输入英文）");
            Some(0)
        }
        "--repair" => match settings::repair_system_lex() {
            Ok(lines) => {
                for l in lines {
                    println!("{}", l);
                }
                Some(0)
            }
            Err(e) => {
                eprintln!("错误：{}", e);
                Some(2)
            }
        },
        _ => None,
    }
}

/// 把单个参数拼回命令行：含空格时加引号，避免含中文路径/空格的路径被拆开。
fn quote_arg(s: &str) -> String {
    if s.contains(' ') || s.contains('\t') || s.contains('"') {
        format!("\"{}\"", s.replace('"', "\\\""))
    } else {
        s.to_string()
    }
}

/// 和原版 WubiLex 的 `//RUNAS//` 一致：没有管理员权限时自动请求提权重启自己。
/// 这样「安装到系统码表」就不会因为读写 C:\Windows\InputMethod 而报「拒绝访问」。
fn ensure_elevated(args: &[String]) {
    if win32::is_elevated() || args.iter().any(|a| a == "--elevated") {
        return;
    }
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return,
    };
    let mut params = String::from("--elevated");
    for a in args.iter().skip(1) {
        params.push(' ');
        params.push_str(&quote_arg(a));
    }
    if win32::shell_execute_runas(&exe.to_string_lossy(), &params).is_ok() {
        std::process::exit(0);
    }
}

fn main() {
    // 崩溃时把 panic 信息写到临时文件，便于排查（GUI 无控制台）
    std::panic::set_hook(Box::new(|info| {
        let text = format!("{}\n", info);
        let _ = std::fs::write(std::env::temp_dir().join("wubilex_rs_panic.log"), text);
    }));
    let args: Vec<String> = std::env::args().collect();
    if let Some(code) = cli(&args) {
        std::process::exit(code);
    }
    ensure_elevated(&args);
    let code = run_gui();
    std::process::exit(code);
}