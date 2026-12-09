//! 微软输入法设置（注册表）读写、码表安装、短语安装、开机启动。

use crate::phrase::PhraseDb;
use crate::win32::{self, HKEY_CURRENT_USER};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::Path;

pub const CHS_SETTINGS: &str = "Software\\Microsoft\\InputMethod\\Settings\\CHS";
pub const CANDIDATE_KEY: &str = "Software\\Microsoft\\InputMethod\\CandidateWindow\\CHS\\2";
pub const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
pub const APP_NAME: &str = "WubiLexRS";

/// 程序被 Windows 降为低完整性时的统一提示：放在同步盘/沙盒目录的 exe 会遇到。
pub const LOW_INTEGRITY_MSG: &str = "程序目前运行在「低完整性级别」，Windows 不允许它修改系统码表。\n\n\
常见原因：WubiLexRS.exe 放在同步盘（如 Synology Drive / OneDrive）或被沙盒接管的目录里。\n\
解决办法：把 WubiLexRS.exe 复制到桌面或 C:\\WubiLexRS 这类普通目录，再双击运行。";

pub fn get_dword(sub: &str, name: &str, default: u32) -> u32 {
    win32::read_dword_value(HKEY_CURRENT_USER, sub, name).unwrap_or(default)
}

pub fn set_dword(sub: &str, name: &str, value: u32) -> bool {
    win32::write_dword_value(HKEY_CURRENT_USER, sub, name, value)
}

/// 是否「中文输入时使用英文标点」
pub fn use_english_punctuation() -> bool {
    get_dword(CHS_SETTINGS, "UseEnglishPunctuationsInChineseInputMode", 0) == 1
}

pub fn set_use_english_punctuation(enabled: bool) -> bool {
    set_dword(CHS_SETTINGS, "UseEnglishPunctuationsInChineseInputMode", if enabled { 1 } else { 0 })
}

/// 半角输入模式
pub fn half_width_input() -> bool {
    get_dword(CHS_SETTINGS, "HalfWidthInputModeByDefault", 0) == 1
}

pub fn set_half_width_input(enabled: bool) -> bool {
    set_dword(CHS_SETTINGS, "HalfWidthInputModeByDefault", if enabled { 1 } else { 0 })
}

/// 拼音混输
pub fn pinyin_mix() -> bool {
    get_dword(CHS_SETTINGS, "PinyinMixEnable", 0) == 1
}

pub fn set_pinyin_mix(enabled: bool) -> bool {
    set_dword(CHS_SETTINGS, "PinyinMixEnable", if enabled { 1 } else { 0 })
}

/// 候选数：3~9，0 表示固定宽度
pub fn max_candidates() -> u32 {
    get_dword(CANDIDATE_KEY, "MaxCandidates", 0)
}

pub fn set_max_candidates(n: u32) -> bool {
    let n = if n == 0 { 0 } else { n.clamp(3, 9) };
    let ok = set_dword(CANDIDATE_KEY, "MaxCandidates", n);
    ok && set_dword(
        CANDIDATE_KEY,
        "EnableFixedCandidateCountMode",
        if n > 0 { 1 } else { 0 },
    )
}

/// 启用微软五笔（EUDP，短语库才会被系统读取）
pub fn enable_wubi_eudp(enabled: bool) -> bool {
    set_dword(CHS_SETTINGS, "Enable Wubi EUDP", if enabled { 1 } else { 0 })
}

/// 重启 ctfmon.exe，让注册表里的输入法设置立即生效。
pub fn restart_ctfmon() -> Result<(), String> {
    let _ = std::process::Command::new("taskkill")
        .args(["/f", "/im", "ctfmon.exe"])
        .creation_flags(0x08000000)
        .status();
    std::thread::sleep(std::time::Duration::from_millis(400));
    let sysroot = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    let ctfmon = format!("{}\\System32\\ctfmon.exe", sysroot);
    std::process::Command::new(&ctfmon)
        .creation_flags(0x08000000)
        .spawn()
        .map_err(|e| format!("重启输入法服务失败：{}", e))?;
    Ok(())
}

pub fn startup_enabled() -> bool {
    win32::read_string_value(HKEY_CURRENT_USER, RUN_KEY, APP_NAME).is_some()
}

pub fn set_startup(enabled: bool, exe: &str) -> bool {
    if enabled {
        let cmd = format!("\"{}\" /tray", exe);
        win32::write_string_value(HKEY_CURRENT_USER, RUN_KEY, APP_NAME, &cmd)
    } else {
        let name = win32::to_wide(APP_NAME);
        unsafe { win32::RegDeleteValueW(HKEY_CURRENT_USER, name.as_ptr()) == 0 }
    }
}

pub fn is_elevated() -> bool {
    win32::is_elevated()
}

/// 系统五笔码表的两个目标路径（WubiLex 会同时维护新旧两个文件名）
pub fn target_lex_paths() -> Vec<String> {
    let sysroot = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    vec![
        format!("{}\\InputMethod\\CHS\\ChsWubiNew.lex", sysroot),
        format!("{}\\InputMethod\\CHS\\ChsWubi.lex", sysroot),
    ]
}

pub fn find_system_lex() -> Option<String> {
    for p in target_lex_paths() {
        if Path::new(&p).exists() {
            return Some(p);
        }
    }
    None
}

fn run_quiet(program: &str, args: &[&str]) {
    let _ = std::process::Command::new(program)
        .args(args)
        .creation_flags(0x08000000)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

/// 调试用：逐个结束输入法进程并返回 taskkill 的真实输出。
pub fn kill_ime_debug() -> Vec<String> {
    let mut out = Vec::new();
    for name in ["ChsIME.exe", "ctfmon.exe", "TextInputHost.exe"] {
        let r = std::process::Command::new("taskkill")
            .args(["/f", "/im", name])
            .creation_flags(0x08000000)
            .output();
        out.push(match r {
            Ok(o) => format!(
                "{} exit={} out={}",
                name,
                o.status.code().unwrap_or(-1),
                String::from_utf8_lossy(&o.stdout).trim().replace('\r', "").replace('\n', " | ")
            ),
            Err(e) => format!("{} 启动失败={}", name, e),
        });
    }
    out
}

/// 结束占用码表文件的输入法进程，让系统立即释放 `.lex` 句柄。
/// 注意：`TabletInputService` 不接受 STOP 控制（会报 1052），所以这里的做法
/// 与原版 WubiLex 一样是「杀 ctfmon/ChsIME 后立刻写」——IME 会自动重新拉起，
/// 时间窗口只有一两百毫秒，因此必须紧接着写、并在失败时反复重试。
fn release_lex_locks() {
    for name in ["ChsIME.exe", "ctfmon.exe", "TextInputHost.exe"] {
        run_quiet("taskkill", &["/f", "/im", name]);
    }
    // 不 sleep：IME 被结束到重新拉起只有几十毫秒，必须紧接着抢写
}

/// 写入单个系统码表文件：遇到「文件被占用」(os error 32/33) 时
/// 反复「结束输入法进程 → 立刻重写」，直到抢到句柄窗口。
fn write_lex_file_with_retry(target: &str, data: &[u8]) -> std::io::Result<()> {
    let mut last: Option<std::io::Error> = None;
    for _ in 0..20u32 {
        match crate::win32::write_file_privileged(target, data) {
            Ok(()) => return Ok(()),
            Err(e) => {
                let code = e.raw_os_error().unwrap_or(0);
                crate::win32::install_log(&format!(
                    "write_lex_file_with_retry: path={} code={:?} msg={}",
                    target, code, e
                ));
                // 32 = 共享冲突；33 = 文件被锁定
                if code != 32 && code != 33 {
                    return Err(e);
                }
                last = Some(e);
                release_lex_locks();
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
    }
    Err(last.unwrap_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::Other, "写入失败：文件一直被占用")
    }))
}

/// 写完码表后重新拉起输入法进程（失败也无妨，系统会在切换输入法时自动启动）。
fn restart_ime_processes() {
    let sysroot = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    let ctfmon = format!("{}\\System32\\ctfmon.exe", sysroot);
    if !Path::new(&ctfmon).exists() {
        return;
    }
    let _ = std::process::Command::new(&ctfmon)
        .creation_flags(0x08000000)
        .spawn();
    std::thread::sleep(std::time::Duration::from_millis(300));
}

/// 把内存里的码表写成系统码表；需要管理员权限。会先备份原文件。
/// 返回 (已写入的文件, 被占用而跳过的文件)；`ChsWubi.lex` 必须成功。
pub fn install_lex_bytes(data: &[u8]) -> Result<(Vec<String>, Vec<String>), String> {
    if crate::win32::is_low_integrity() {
        return Err(LOW_INTEGRITY_MSG.to_string());
    }
    if !is_elevated() {
        return Err("安装系统码表需要管理员权限，请以管理员身份重新运行本程序".to_string());
    }
    // 先做一次完整解析校验，避免把损坏的码表写进系统导致微软五笔不可用
    let check = crate::lex::Lex::from_bytes(data)?;
    if check.entries.is_empty() {
        return Err("码表内容为空，已取消安装".to_string());
    }
    // 再校验索引表：索引写错时文件能加载但查不到词条，输入法会「只能打英文」
    crate::lex::Lex::validate_bytes(data)
        .map_err(|e| format!("码表索引校验失败，已取消安装：{}", e))?;
    let targets = target_lex_paths(); // [ChsWubiNew.lex, ChsWubi.lex]
    // 记住用户当前使用的输入法：停用五笔 profile 后 Windows 会切到别的输入法（通常是微软拼音），
    // 安装结束后要恢复，否则用户会以为「怎么打字出来是拼音」。
    let prev_layout = crate::win32::current_input_layout();
    // 1) 先停用「微软五笔」输入法 profile：IME 会释放 .lex 句柄，且随后重新启用时
    //    会重新加载码表，让安装立即生效（这一步和原版 WubiLex 的 reset() 等价）。
    let tip_off = match crate::win32::set_wubi_tip(false) {
        Ok(()) => true,
        Err(e) => {
            crate::win32::install_log(&format!("停用五笔 profile 失败：{}", e));
            false
        }
    };
    std::thread::sleep(std::time::Duration::from_millis(250));
    // 2) 再结束 ctfmon/ChsIME（受保护进程结束不掉时无副作用），抢句柄窗口
    release_lex_locks();
    let mut written = Vec::new();
    let mut skipped = Vec::new();
    let mut fatal: Option<String> = None;
    for (idx, target) in targets.iter().enumerate() {
        if Path::new(target).exists() {
            let bak = format!("{}.bak", target);
            if let Ok(old) = fs::read(target) {
                let _ = crate::win32::write_file_privileged(&bak, &old);
            }
        }
        match write_lex_file_with_retry(target, data) {
            Ok(()) => written.push(target.clone()),
            Err(e) => {
                // Win10/11 实际使用的是 ChsWubi.lex；ChsWubiNew.lex 仅供旧版本，失败可跳过
                if idx == targets.len() - 1 {
                    fatal = Some(format!("写入 {} 失败：{}", target, e));
                    break;
                }
                skipped.push(format!("{}（{}）", target, e));
            }
        }
    }
    // 3) 恢复五笔 profile 与输入法进程
    if tip_off {
        if let Err(e) = crate::win32::set_wubi_tip(true) {
            crate::win32::install_log(&format!("恢复五笔 profile 失败：{}", e));
        }
    }
    restart_ime_processes();
    // 4) 把用户原来的输入法切回来（Win+空格 的效果），否则会一直停留在微软拼音上
    std::thread::sleep(std::time::Duration::from_millis(150));
    crate::win32::restore_input_layout(prev_layout);
    if let Some(e) = fatal {
        return Err(e);
    }
    Ok((written, skipped))
}

/// 安装短语库到系统（%AppData%\Microsoft\InputMethod\Chs\ChsWubiEUDPv1.lex）
pub fn install_phrase(db: &PhraseDb) -> Result<Vec<String>, String> {
    if crate::win32::is_low_integrity() {
        return Err(LOW_INTEGRITY_MSG.to_string());
    }
    let dir = crate::phrase::system_phrase_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("创建目录失败：{}", e))?;
    let mut written = Vec::new();
    for target in crate::phrase::system_phrase_paths() {
        if Path::new(&target).exists() {
            let _ = fs::copy(&target, format!("{}.bak", target));
        }
        db.save_binary(&target)?;
        written.push(target);
    }
    // 让系统读取 EUDP 短语库
    enable_wubi_eudp(true);
    let _ = restart_ctfmon();
    Ok(written)
}

pub fn open_folder(path: &str) {
    let _ = std::process::Command::new("explorer")
        .arg(path)
        .creation_flags(0x08000000)
        .spawn();
}

/// 简繁转换开关的显示文案
pub fn punctuation_label() -> &'static str {
    if use_english_punctuation() {
        "中英文标点：英文（数字后的标点也是英文）"
    } else {
        "中英文标点：中文（数字后的标点跟随中文标点）"
    }
}

pub fn ctrl_alt_help() -> &'static str {
    "提示：Windows 输入法自带 Ctrl + . 切换中英文标点；本程序改动的是同一个全局开关。"
}

/// 「修复输入法」：检查系统码表是否损坏或索引写错，能修就修，然后重启输入法进程。
///
/// 覆盖两类实际踩过的问题：
/// 1. 旧版本程序写出的码表索引是绝对偏移 → Windows 五笔查不到词条（表现为只能打英文）；
/// 2. 码表被写坏/写了一半 → 直接无法加载，此时用同一个目录下最新的 `*.bak` 恢复。
pub fn repair_system_lex() -> Result<Vec<String>, String> {
    if crate::win32::is_low_integrity() {
        return Err(LOW_INTEGRITY_MSG.to_string());
    }
    if !is_elevated() {
        return Err("修复系统码表需要管理员权限，请以管理员身份重新运行本程序".to_string());
    }
    let mut log: Vec<String> = Vec::new();
    for target in target_lex_paths() {
        let name = Path::new(&target)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| target.clone());
        let data = match fs::read(&target) {
            Ok(d) => d,
            Err(_) => {
                log.push(format!("{}：文件不存在，尝试从备份恢复", name));
                if restore_from_backup(&target, &mut log) {
                    continue;
                }
                log.push(format!("{}：没有可用备份，跳过", name));
                continue;
            }
        };
        match crate::lex::Lex::validate_bytes(&data) {
            Ok(()) => {
                log.push(format!("{}：正常（{} 字节，结构与微软原版一致）", name, data.len()));
            }
            Err(problem) => {
                // 先尝试「重新序列化」：能解析说明词条还在，重建索引即可保住用户自己的码表
                match crate::lex::Lex::from_bytes(&data) {
                    Ok(mut lex) if !lex.entries.is_empty() => {
                        let n = lex.len();
                        lex.preserve_order = true;
                        match lex.to_bytes() {
                            Ok(fixed) => {
                                let _ = crate::win32::write_file_privileged(&format!("{}.bak", target), &data);
                                match write_lex_file_with_retry(&target, &fixed) {
                                    Ok(()) => log.push(format!(
                                        "{}：索引错误（{}），已重建索引修复，保留 {} 条词条",
                                        name, problem, n
                                    )),
                                    Err(e) => log.push(format!(
                                        "{}：索引错误（{}），重建后写入失败（{}），可能是输入法正占用该文件，请关闭输入法后再试",
                                        name, problem, e
                                    )),
                                }
                            }
                            Err(e) => {
                                log.push(format!("{}：索引错误，且重建失败：{}", name, e));
                            }
                        }
                    }
                    _ => {
                        log.push(format!("{}：文件已损坏（{}），尝试从备份恢复", name, problem));
                        if !restore_from_backup(&target, &mut log) {
                            log.push(format!("{}：没有可用备份，需要重新安装一次码表", name));
                        }
                    }
                }
            }
        }
    }
    restart_ime_processes();
    crate::win32::install_log("修复输入法完成");
    log.push(String::new());
    log.push("已重启输入法进程。安装前就打开的程序，请按 Win+空格 切换一次输入法（或重开该程序）才会重新读取码表。".to_string());
    Ok(log)
}

/// 从 `<目标文件>.bak` / `<目标文件>.bak-*` 里找最新一个能通过校验的副本写回去。
fn restore_from_backup(target: &str, log: &mut Vec<String>) -> bool {
    let path = Path::new(target);
    let (dir, base) = match (path.parent(), path.file_name()) {
        (Some(d), Some(b)) => (d.to_path_buf(), b.to_string_lossy().to_string()),
        _ => return false,
    };
    let prefix = format!("{}.bak", base);
    let mut candidates: Vec<(std::time::SystemTime, std::path::PathBuf)> = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            let fname = e.file_name().to_string_lossy().to_string();
            if fname == prefix || fname.starts_with(&format!("{}-", prefix)) {
                if let Ok(md) = e.metadata() {
                    if let Ok(mt) = md.modified() {
                        candidates.push((mt, e.path()));
                    }
                }
            }
        }
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0)); // 最新的在前
    for (_, p) in candidates {
        let data = match fs::read(&p) {
            Ok(d) => d,
            Err(_) => continue,
        };
        if crate::lex::Lex::validate_bytes(&data).is_ok()
            && crate::lex::Lex::from_bytes(&data).map(|l| !l.entries.is_empty()).unwrap_or(false)
        {
            if write_lex_file_with_retry(target, &data).is_ok() {
                log.push(format!(
                    "{}：已用备份 {} 恢复（{} 字节）",
                    path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
                    p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
                    data.len()
                ));
                return true;
            }
        }
    }
    false
}