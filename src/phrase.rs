//! 微软五笔短语库（mschxudp）读写。
//!
//! 文件结构（小端）：
//!   0x00  "mschxudp" 8 字节
//!   0x08  int magic = 0x00600002
//!   0x0C  int version
//!   0x10  int phraseOffsetStart = 64
//!   0x14  int phraseStart       = 64 + 4 * count
//!   0x18  int phraseEnd         写入总文件长度
//!   0x1C  int count
//!   0x20  int timestamp
//!   0x24  28 字节保留
//!   0x40  int[count] 每条记录相对 phraseStart 的偏移
//!   phraseStart 起为记录：
//!     WORD cbSize=16, WORD cbSize2=16, WORD offset(=16+编码UTF16字节+2)
//!     BYTE candidate, BYTE unknown=6, BYTE unknown2=0, BYTE deleted
//!     WORD reserved, INT reserved2
//!     编码 UTF-16 + 0x0000
//!     文本 UTF-16 + 0x0000

use std::fs;
use std::path::Path;

pub const MAGIC: &[u8; 8] = b"mschxudp";
pub const HEADER_SIZE: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Phrase {
    pub code: String,
    pub text: String,
    pub candidate: u8,
}

#[derive(Clone, Debug, Default)]
pub struct PhraseDb {
    pub items: Vec<Phrase>,
}

impl PhraseDb {
    pub fn new() -> PhraseDb {
        PhraseDb { items: Vec::new() }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn load_binary(path: &str) -> Result<PhraseDb, String> {
        let data = fs::read(path).map_err(|e| format!("读取短语库失败：{}（{}）", path, e))?;
        Self::from_bytes(&data)
    }

    pub fn from_bytes(data: &[u8]) -> Result<PhraseDb, String> {
        if data.len() < HEADER_SIZE || &data[0..8] != MAGIC {
            return Err("不是有效的 mschxudp 短语库".to_string());
        }
        let magic = read_u32(data, 0x08).unwrap_or(0);
        if magic != 0x0060_0002 {
            return Err("短语库版本不受支持（magic 不匹配）".to_string());
        }
        let offset_start = read_u32(data, 0x10).unwrap_or(HEADER_SIZE as u32) as usize;
        let phrase_start = read_u32(data, 0x14).unwrap_or(0) as usize;
        let phrase_end = read_u32(data, 0x18).unwrap_or(0) as usize;
        let count = read_u32(data, 0x1C).unwrap_or(0) as usize;
        if count == 0 || offset_start < HEADER_SIZE || phrase_start < offset_start || phrase_start >= data.len() {
            return Err("短语库头部损坏".to_string());
        }
        let end = if phrase_end > phrase_start && phrase_end <= data.len() { phrase_end } else { data.len() };

        let mut offsets = Vec::with_capacity(count + 1);
        for i in 0..count {
            let v = read_u32(data, offset_start + i * 4).ok_or("短语库偏移表损坏")? as usize;
            offsets.push(v);
        }
        let sentinel = if read_u32(data, 0x18).unwrap_or(0) as usize > phrase_start {
            read_u32(data, 0x18).unwrap_or(0) as usize - phrase_start
        } else {
            end.saturating_sub(phrase_start)
        };
        offsets.push(sentinel);

        let mut db = PhraseDb { items: Vec::new() };
        for i in 0..count {
            let pos = phrase_start + offsets[i];
            if pos + 16 > end {
                break;
            }
            let cb_size = read_u16(data, pos).unwrap_or(0);
            if cb_size != 16 {
                return Err(format!("短语记录格式不受支持（cbSize={}）", cb_size));
            }
            let off = read_u16(data, pos + 4).unwrap_or(0) as usize;
            let candidate = data.get(pos + 6).copied().unwrap_or(0);
            let deleted = data.get(pos + 9).copied().unwrap_or(0);
            if off < 16 || pos + off > end {
                continue;
            }
            let code = decode_utf16le(&data[pos + 16..pos + off]);
            let text_end = phrase_start + offsets[i + 1];
            let text = if text_end > pos + off && text_end <= data.len() {
                decode_utf16le(&data[pos + off..text_end])
            } else {
                String::new()
            };
            if deleted == 0 && !code.is_empty() {
                db.items.push(Phrase { code, text, candidate });
            }
        }
        Ok(db)
    }

    pub fn save_binary(&self, path: &str) -> Result<(), String> {
        let mut items: Vec<&Phrase> = self.items.iter().collect();
        items.sort_by(|a, b| a.code.cmp(&b.code).then(a.candidate.cmp(&b.candidate)));

        let mut records: Vec<u8> = Vec::new();
        let mut offsets: Vec<u32> = Vec::with_capacity(items.len());
        for p in &items {
            offsets.push(records.len() as u32);
            let code16: Vec<u16> = p.code.encode_utf16().collect();
            let text16: Vec<u16> = p.text.encode_utf16().collect();
            let off = 16 + (code16.len() + 1) * 2;
            write_u16(&mut records, 16);
            write_u16(&mut records, 16);
            write_u16(&mut records, off as u16);
            records.push(p.candidate.max(1));
            records.push(6);
            records.push(0);
            records.push(0);
            write_u16(&mut records, 0);
            write_u32(&mut records, 0);
            for u in code16 {
                write_u16(&mut records, u);
            }
            write_u16(&mut records, 0);
            for u in text16 {
                write_u16(&mut records, u);
            }
            write_u16(&mut records, 0);
        }

        let count = items.len();
        let phrase_start = HEADER_SIZE + count * 4;
        let mut out: Vec<u8> = Vec::new();
        out.extend_from_slice(MAGIC);
        write_u32(&mut out, 0x0060_0002);
        write_u32(&mut out, 1);
        write_u32(&mut out, HEADER_SIZE as u32);
        write_u32(&mut out, phrase_start as u32);
        write_u32(&mut out, 0); // phraseEnd，稍后回填
        write_u32(&mut out, count as u32);
        write_u32(&mut out, now_seconds());
        out.resize(HEADER_SIZE, 0);
        for v in &offsets {
            write_u32(&mut out, *v);
        }
        out.extend_from_slice(&records);
        let file_size = out.len() as u32;
        out[0x18..0x1C].copy_from_slice(&file_size.to_le_bytes());
        fs::write(path, &out).map_err(|e| format!("写入短语库失败：{}", e))
    }

    /// 文本短语格式：每行 `编码=文本`，也接受 `编码<TAB>文本`。
    pub fn load_text(&mut self, path: &str) -> Result<usize, String> {
        let bytes = fs::read(path).map_err(|e| format!("读取短语文本失败：{}（{}）", path, e))?;
        let text = String::from_utf8_lossy(&bytes).into_owned();
        Ok(self.import_text_str(&text))
    }

    pub fn import_text_str(&mut self, text: &str) -> usize {
        let before = self.items.len();
        for raw in text.lines() {
            let line = raw.trim().trim_start_matches('\u{feff}');
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (code, rest) = if let Some(pos) = line.find(['=', '=']) {
                (&line[..pos], &line[pos + 1..])
            } else if let Some(pos) = line.find('\t') {
                (&line[..pos], &line[pos + 1..])
            } else {
                continue;
            };
            let code = code.trim().to_lowercase();
            if code.is_empty() {
                continue;
            }
            let text = rest.trim().to_string();
            if text.is_empty() {
                continue;
            }
            self.items.push(Phrase { code, text, candidate: (before + self.items.len() - before) as u8 + 1 });
        }
        self.items.len() - before
    }

    pub fn export_text(&self, path: &str) -> Result<(), String> {
        let mut items: Vec<&Phrase> = self.items.iter().collect();
        items.sort_by(|a, b| a.code.cmp(&b.code).then(a.candidate.cmp(&b.candidate)));
        let mut s = String::new();
        for p in items {
            s.push_str(&format!("{}={}\r\n", p.code, p.text));
        }
        fs::write(path, s.as_bytes()).map_err(|e| format!("写入短语文本失败：{}", e))
    }

    pub fn dedupe(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.items.retain(|p| seen.insert((p.code.clone(), p.text.clone())));
    }

    pub fn find_by_text(&self, text: &str) -> Vec<&Phrase> {
        self.items.iter().filter(|p| p.text == text).collect()
    }
}

/// 系统短语库候选路径（WubiLex 同时维护 v1/v2 两个文件）
pub fn system_phrase_paths() -> Vec<String> {
    let appdata = std::env::var("APPDATA").unwrap_or_default();
    let dir = format!("{}\\Microsoft\\InputMethod\\Chs", appdata);
    vec![format!("{}\\ChsWubiEUDPv1.lex", dir), format!("{}\\ChsWubiEUDPv2.lex", dir)]
}

pub fn system_phrase_dir() -> String {
    let appdata = std::env::var("APPDATA").unwrap_or_default();
    format!("{}\\Microsoft\\InputMethod\\Chs", appdata)
}

fn read_u16(buf: &[u8], off: usize) -> Option<u16> {
    if off + 2 <= buf.len() {
        Some(u16::from_le_bytes([buf[off], buf[off + 1]]))
    } else {
        None
    }
}

fn read_u32(buf: &[u8], off: usize) -> Option<u32> {
    if off + 4 <= buf.len() {
        Some(u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]))
    } else {
        None
    }
}

fn write_u16(buf: &mut Vec<u8>, v: u16) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn write_u32(buf: &mut Vec<u8>, v: u32) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn decode_utf16le(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&u| u != 0)
        .collect();
    String::from_utf16_lossy(&units)
}

fn now_seconds() -> u32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as u32).unwrap_or(0)
}

pub fn is_phrase_binary(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("lex"))
        .unwrap_or(false)
}