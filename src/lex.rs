//! 码表核心：微软 imscwubi 二进制码表读写，以及文本/CSV/JSON 导入导出。
//!
//! 二进制格式（小端）：
//!   0x00  "imscwubi"            8 字节魔数
//!   0x08  WORD majorVersion(=1)
//!   0x0A  WORD minorVersion(=1)
//!   0x0C  int  indexOffset(=0x40)   字母索引表偏移
//!   0x10  int  tableOffset(=0xA8)   记录表偏移
//!   0x14  int  fileSize             文件总长度
//!   0x18  int  unknown(=0x78563412)
//!   0x1C  36 字节保留
//!   0x40  26 * int  a..z 各自第一条记录的偏移（单调递增，无词的字母填后继偏移）
//!   0xA8  记录区：
//!         WORD length    = 16 + 词条 UTF-16 字节数
//!         WORD weight    候选权重原始值；程序内统一使用「界面权重 = 0xFFFF - 原始值」，
//!                        界面权重越大越靠前（与原版 WubiLex 的数值含义一致）
//!         WORD codeLength 编码字符数(1..=4)
//!         WORD code[4]    编码，每字符一个 UTF-16 码元
//!         ...             词条 UTF-16 字节
//!         2 字节 0
//!
//! 注意：保存时编码长度超过 4 会被拒绝，否则会写坏系统码表。

use std::fs;
use std::path::Path;

pub const MAGIC: &[u8; 8] = b"imscwubi";
/// 界面权重（0..=65535，越大越优先）。默认值对应文件里的原始值 0xF36B。
pub const DEFAULT_WEIGHT: u16 = 0xFFFF - 0xF36B;
const HEADER_SIZE: usize = 0xA8;
const INDEX_OFFSET: usize = 0x40;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub code: String,
    pub word: String,
    pub weight: u16,
}

impl Entry {
    pub fn new(code: &str, word: &str) -> Entry {
        Entry { code: code.to_string(), word: word.to_string(), weight: DEFAULT_WEIGHT }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Lex {
    pub entries: Vec<Entry>,
    /// 保存时是否沿用原文件里的记录顺序（导入文本时为 false，按编码排序写出）
    pub preserve_order: bool,
}

impl Lex {
    pub fn new() -> Lex {
        Lex { entries: Vec::new(), preserve_order: false }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    // ---------------------------------------------------------------- 二进制

    pub fn load_binary(path: &str) -> Result<Lex, String> {
        let data = fs::read(path).map_err(|e| format!("读取码表文件失败：{}（{}）", path, e))?;
        Self::from_bytes(&data)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Lex, String> {
        if data.len() < HEADER_SIZE {
            return Err("码表文件长度不足，不是有效的 imscwubi 码表".to_string());
        }
        if &data[0..8] != MAGIC {
            return Err("不是有效的 imscwubi 码表（文件头不匹配）".to_string());
        }
        let table_offset = read_u32(data, 0x10).unwrap_or(0) as usize;
        let file_size = read_u32(data, 0x14).unwrap_or(0) as usize;
        if table_offset < HEADER_SIZE || table_offset >= data.len() {
            return Err("码表文件头损坏：记录表偏移非法".to_string());
        }
        let end = if file_size > table_offset && file_size <= data.len() { file_size } else { data.len() };

        let mut lex = Lex { entries: Vec::new(), preserve_order: true };
        let mut pos = table_offset;
        while pos + 14 <= end {
            let length = read_u16(data, pos).unwrap_or(0) as usize;
            let weight = 0xFFFFu16.wrapping_sub(read_u16(data, pos + 2).unwrap_or(0));
            let code_len = read_u16(data, pos + 4).unwrap_or(0) as usize;
            if length < 16 || pos + length > end {
                return Err(format!("码表记录损坏：偏移 0x{:X} 记录长度 {} 非法", pos, length));
            }
            if code_len == 0 || code_len > 4 {
                return Err(format!("码表记录损坏：偏移 0x{:X} 编码长度 {} 非法", pos, code_len));
            }
            let mut code = String::new();
            for i in 0..code_len {
                let unit = read_u16(data, pos + 6 + i * 2).unwrap_or(0);
                code.push(char::from_u32(unit as u32).unwrap_or('?'));
            }
            let word_bytes = length - 16;
            let word_start = pos + 14;
            let word = decode_utf16le(&data[word_start..word_start + word_bytes]);
            lex.entries.push(Entry { code, word, weight });
            pos += length;
        }
        if lex.entries.is_empty() {
            return Err("码表文件里没有可读取的词条".to_string());
        }
        Ok(lex)
    }

    pub fn save_binary(&self, path: &str) -> Result<(), String> {
        let out = self.to_bytes()?;
        fs::write(path, &out).map_err(|e| format!("写入码表失败：{}（{}）", path, e))?;
        Ok(())
    }

    /// 序列化成 imscwubi 字节（安装到系统时直接用）
    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        // 编码里的字符数必须 <= 4，否则 Windows 输入法无法加载
        for e in &self.entries {
            let n = e.code.chars().count();
            if n == 0 || n > 4 {
                return Err(format!("编码「{}」长度非法（必须 1~4 个字符）", e.code));
            }
            if e.word.is_empty() {
                return Err(format!("编码「{}」对应的词条为空", e.code));
            }
        }

        let mut entries: Vec<&Entry> = self.entries.iter().collect();
        if !self.preserve_order {
            entries.sort_by(|a, b| a.code.cmp(&b.code).then(b.weight.cmp(&a.weight)));
        }

        let mut records: Vec<u8> = Vec::with_capacity(1 << 20);
        let mut starts: Vec<usize> = Vec::with_capacity(entries.len());
        for e in &entries {
            // 索引表存的是相对记录表起点(0xA8)的偏移，不是文件绝对偏移
            starts.push(records.len());
            let word16: Vec<u16> = e.word.encode_utf16().collect();
            let word_bytes = word16.len() * 2;
            let length = (16 + word_bytes) as u16;
            write_u16(&mut records, length);
            write_u16(&mut records, 0xFFFFu16.wrapping_sub(e.weight));
            write_u16(&mut records, e.code.chars().count() as u16);
            let mut units = [0u16; 4];
            for (i, ch) in e.code.chars().take(4).enumerate() {
                units[i] = ch as u32 as u16;
            }
            for u in units {
                write_u16(&mut records, u);
            }
            for u in word16 {
                write_u16(&mut records, u);
            }
            records.extend_from_slice(&[0u8, 0u8]);
        }

        let mut file_size = HEADER_SIZE + records.len();
        if file_size > u32::MAX as usize {
            return Err("码表过大".to_string());
        }

        let mut out: Vec<u8> = Vec::with_capacity(file_size);
        out.extend_from_slice(MAGIC);
        write_u16(&mut out, 1); // majorVersion
        write_u16(&mut out, 1); // minorVersion
        write_u32(&mut out, INDEX_OFFSET as u32);
        write_u32(&mut out, HEADER_SIZE as u32);
        write_u32(&mut out, file_size as u32);
        write_u32(&mut out, 0x7856_3412);
        out.resize(INDEX_OFFSET, 0);

        // 26 个首字母索引（相对记录表起点 0xA8 的偏移，必须单调递增）；
        // 无词条的字母指向后继字母起点，尾部缺失字母指向记录表末尾
        let mut index = vec![records.len() as u32; 26];
        for i in (0..26).rev() {
            let letter = (b'a' + i as u8) as char;
            let mut found = None;
            for (k, e) in entries.iter().enumerate() {
                let first = e.code.chars().next().unwrap_or(' ');
                if first == letter {
                    found = Some(starts[k] as u32);
                    break;
                }
            }
            match found {
                Some(v) => index[i] = v,
                None => {
                    if i < 25 {
                        index[i] = index[i + 1];
                    }
                }
            }
        }
        for v in index {
            write_u32(&mut out, v);
        }
        out.extend_from_slice(&records);
        file_size = out.len();
        let _ = file_size;
        Ok(out)
    }

    // ---------------------------------------------------------------- 文本

    /// 校验二进制码表的「26 字母索引表」是否符合 Windows 五笔的要求。
    ///
    /// 这是踩过的坑：索引表存的是**相对记录表起点（0xA8）的偏移**，
    /// 而不是文件绝对偏移；写成绝对偏移后文件仍能解析，但 Windows 五笔
    /// 二分查找会指到错位置，表现为「切到五笔也只能打英文」。
    pub fn validate_bytes(data: &[u8]) -> Result<(), String> {
        if data.len() < HEADER_SIZE {
            return Err("文件长度不足 0xA8 字节".to_string());
        }
        if &data[0..8] != MAGIC {
            return Err("文件头不是 imscwubi".to_string());
        }
        let file_size = read_u32(data, 0x14).ok_or("缺少文件长度字段")? as usize;
        if file_size != data.len() {
            return Err(format!(
                "文件长度字段 {} 与实际长度 {} 不一致",
                file_size,
                data.len()
            ));
        }
        let table_off = read_u32(data, 0x10).ok_or("缺少记录表偏移字段")? as usize;
        if table_off < HEADER_SIZE || table_off > data.len() {
            return Err(format!("记录表偏移非法：0x{:X}", table_off));
        }
        let records_len = data.len().saturating_sub(table_off) as u32;

        let mut idx = [0u32; 26];
        for (i, slot) in idx.iter_mut().enumerate() {
            *slot = read_u32(data, INDEX_OFFSET + i * 4).ok_or("索引表不完整")?;
        }
        if idx[0] != 0 {
            return Err(format!(
                "索引表第 1 项应为 0（相对偏移），实际是 0x{:X}",
                idx[0]
            ));
        }
        for i in 0..26 {
            if idx[i] > records_len {
                return Err(format!("索引 0x{:X} 超出记录区", idx[i]));
            }
            if i > 0 && idx[i] < idx[i - 1] {
                return Err("索引表不是递增的".to_string());
            }
        }
        // 非空区间的起点必须是一条合法记录，且首字母对得上
        for i in 0..26 {
            let empty = if i < 25 { idx[i] == idx[i + 1] } else { idx[i] == records_len };
            if empty {
                continue;
            }
            let off = table_off + idx[i] as usize;
            if off + 14 > data.len() {
                return Err(format!("索引 0x{:X} 指向文件外", idx[i]));
            }
            let rec_len = read_u16(data, off).unwrap_or(0);
            let code_len = read_u16(data, off + 4).unwrap_or(0);
            if rec_len < 16 || code_len < 1 || code_len > 4 {
                return Err(format!("索引 0x{:X} 处不是合法记录", idx[i]));
            }
            let first = read_u16(data, off + 6).unwrap_or(0) as u8;
            if first != b'a' + i as u8 {
                return Err(format!(
                    "索引 {} 指向的编码首字母是「{}」，与索引不符",
                    (b'a' + i as u8) as char,
                    if first.is_ascii_graphic() { first as char } else { '?' }
                ));
            }
        }
        Ok(())
    }

    pub fn import_text_file(&mut self, path: &str) -> Result<usize, String> {
        let bytes = fs::read(path).map_err(|e| format!("读取文本码表失败：{}（{}）", path, e))?;
        let text = decode_text_auto(&bytes);
        Ok(self.import_text_str(&text))
    }

    pub fn import_text_str(&mut self, text: &str) -> usize {
        let before = self.entries.len();
        let mut yaml_block = false;
        for raw in text.lines() {
            let line = raw.trim().trim_start_matches('\u{feff}').trim();
            if line.is_empty() {
                continue;
            }
            if line == "---" {
                yaml_block = !yaml_block;
                continue;
            }
            if yaml_block || line.starts_with('#') || line.starts_with("//") {
                continue;
            }
            for (code, word, weight) in parse_text_line(line) {
                self.entries.push(Entry { code, word, weight });
            }
        }
        self.preserve_order = false;
        self.entries.len() - before
    }

    pub fn export_text(&self, path: &str) -> Result<(), String> {
        let mut s = String::with_capacity(self.entries.len() * 16);
        for e in self.sorted_entries() {
            s.push_str(&format!("{}\t{}\t{}\r\n", e.code, e.word, e.weight));
        }
        fs::write(path, s.as_bytes()).map_err(|e| format!("写入文本失败：{}", e))
    }

    pub fn export_csv(&self, path: &str) -> Result<(), String> {
        let mut s = String::with_capacity(self.entries.len() * 20);
        s.push_str("code,word,weight\r\n");
        for e in self.sorted_entries() {
            s.push_str(&format!(
                "{},{},{}\r\n",
                csv_quote(&e.code),
                csv_quote(&e.word),
                e.weight
            ));
        }
        fs::write(path, s.as_bytes()).map_err(|e| format!("写入 CSV 失败：{}", e))
    }

    pub fn export_json(&self, path: &str) -> Result<(), String> {
        let mut s = String::from("[\r\n");
        for (i, e) in self.sorted_entries().iter().enumerate() {
            if i > 0 {
                s.push_str(",\r\n");
            }
            s.push_str(&format!(
                "  {{\"code\": \"{}\", \"word\": \"{}\", \"weight\": {}}}",
                json_escape(&e.code),
                json_escape(&e.word),
                e.weight
            ));
        }
        s.push_str("\r\n]\r\n");
        fs::write(path, s.as_bytes()).map_err(|e| format!("写入 JSON 失败：{}", e))
    }

    // ---------------------------------------------------------------- 操作

    /// 按编码排序；同一编码内权重大的在前（权重越大越优先）
    pub fn sorted_entries(&self) -> Vec<&Entry> {
        let mut v: Vec<&Entry> = self.entries.iter().collect();
        v.sort_by(|a, b| a.code.cmp(&b.code).then(b.weight.cmp(&a.weight)));
        v
    }

    /// 新增或更新一条词条；返回 true 表示新增，false 表示已有同编码同词条、只更新了权重。
    pub fn add(&mut self, code: &str, word: &str, weight: u16) -> bool {
        let code = code.to_ascii_lowercase();
        for e in self.entries.iter_mut() {
            if e.code == code && e.word == word {
                e.weight = weight;
                return false;
            }
        }
        self.entries.push(Entry { code, word: word.to_string(), weight });
        true
    }

    /// 删除所有匹配 (编码, 词条) 的记录，返回删除条数。
    pub fn remove_pairs(&mut self, pairs: &[(String, String)]) -> usize {
        let before = self.entries.len();
        self.entries.retain(|e| !pairs.iter().any(|(c, w)| *c == e.code && *w == e.word));
        before - self.entries.len()
    }

    /// 把匹配 (编码, 词条) 的记录权重设为 weight，返回修改条数。
    pub fn set_weight_pairs(&mut self, pairs: &[(String, String)], weight: u16) -> usize {
        let mut n = 0;
        for e in self.entries.iter_mut() {
            if pairs.iter().any(|(c, w)| *c == e.code && *w == e.word) {
                e.weight = weight;
                n += 1;
            }
        }
        n
    }

    pub fn find_by_code(&self, code: &str) -> Vec<&Entry> {
        let mut v: Vec<&Entry> = self.entries.iter().filter(|e| e.code == code).collect();
        v.sort_by(|a, b| b.weight.cmp(&a.weight));
        v
    }

    pub fn find_by_word(&self, word: &str) -> Vec<&Entry> {
        self.entries.iter().filter(|e| e.word == word).collect()
    }

    pub fn merge(&mut self, other: &Lex) {
        for e in &other.entries {
            self.entries.push(e.clone());
        }
        self.preserve_order = false;
    }

    /// 去掉完全重复（编码 + 词条 + 权重）的记录
    pub fn dedupe(&mut self) -> usize {
        let before = self.entries.len();
        let mut seen: std::collections::HashSet<(String, String, u16)> = std::collections::HashSet::new();
        self.entries.retain(|e| seen.insert((e.code.clone(), e.word.clone(), e.weight)));
        before - self.entries.len()
    }

    /// 同一编码 + 词条只保留权重最高的那条
    pub fn dedupe_keep_best(&mut self) -> usize {
        let before = self.entries.len();
        let mut map: std::collections::HashMap<(String, String), usize> = std::collections::HashMap::new();
        let mut keep: Vec<Entry> = Vec::with_capacity(self.entries.len());
        for e in self.entries.drain(..) {
            let key = (e.code.clone(), e.word.clone());
            if let Some(&idx) = map.get(&key) {
                if e.weight > keep[idx].weight {
                    keep[idx].weight = e.weight;
                }
            } else {
                map.insert(key, keep.len());
                keep.push(e);
            }
        }
        self.entries = keep;
        before - self.entries.len()
    }

    pub fn statistics(&self) -> Statistics {
        let mut codes = std::collections::HashSet::new();
        let mut words = std::collections::HashSet::new();
        let mut by_len = [0usize; 5];
        let mut letters = [0usize; 26];
        for e in &self.entries {
            codes.insert(e.code.clone());
            words.insert(e.word.clone());
            let n = e.code.chars().count();
            if (1..=4).contains(&n) {
                by_len[n] += 1;
            }
            if let Some(c) = e.code.chars().next() {
                if c.is_ascii_lowercase() {
                    letters[(c as u8 - b'a') as usize] += 1;
                }
            }
        }
        Statistics {
            entries: self.entries.len(),
            codes: codes.len(),
            words: words.len(),
            by_len,
            letters,
        }
    }

    /// 简体 / 繁体转换（调用系统 LCMapStringW，不依赖外部词典）
    pub fn convert_simplified(&mut self, to_traditional: bool) -> usize {
        let mut changed = 0;
        for e in &mut self.entries {
            if let Some(nw) = crate::win32::map_chinese(&e.word, to_traditional) {
                if nw != e.word {
                    e.word = nw;
                    changed += 1;
                }
            }
        }
        changed
    }
}

pub struct Statistics {
    pub entries: usize,
    pub codes: usize,
    pub words: usize,
    pub by_len: [usize; 5],
    pub letters: [usize; 26],
}

// ------------------------------------------------------------------ 辅助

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
    let units: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    String::from_utf16_lossy(&units)
}

fn decode_text_auto(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(&bytes[3..]).into_owned();
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units);
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units);
    }
    match String::from_utf8(bytes.to_vec()) {
        Ok(s) => s,
        Err(_) => crate::win32::decode_text(bytes),
    }
}

fn is_code_like(s: &str) -> bool {
    let n = s.chars().count();
    (1..=4).contains(&n) && s.chars().all(|c| c.is_ascii_alphabetic())
}

fn clean_code(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(c, '^' | '$' | '!' | '~'))
        .collect::<String>()
        .to_ascii_lowercase()
}

fn clean_word(s: &str) -> String {
    s.trim_matches(|c| matches!(c, '^' | '$' | '!' | '~')).to_string()
}

fn parse_weight(s: &str) -> Option<u16> {
    let t: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    if t.is_empty() || t.len() > 8 {
        return None;
    }
    let n: u32 = t.parse().ok()?;
    Some(n.min(0xFFFF) as u16)
}

/// 解析一行文本码表，返回 (编码, 词条, 权重)
fn parse_text_line(line: &str) -> Vec<(String, String, u16)> {
    // 1) 「编码=权重,词条」或「编码,权重=词条」这类等号格式
    if let Some(eq) = line.find(['=', '＝']) {
        let (left, right) = line.split_at(eq);
        let right = &right[eq - left.len() + 1..];
        if let Some((a, b)) = left.split_once([',', '，']) {
            // 编码,权重=词条
            let code = clean_code(a.trim());
            if is_code_like(&code) {
                let w = parse_weight(b).unwrap_or(DEFAULT_WEIGHT);
                let word = clean_word(right);
                if !word.is_empty() {
                    return vec![(code, word, w)];
                }
            }
        } else if let Some((w, word)) = right.split_once([',', '，']) {
            // 编码=权重,词条
            let code = clean_code(left.trim());
            if is_code_like(&code) {
                let weight = parse_weight(w).unwrap_or(DEFAULT_WEIGHT);
                let word = clean_word(word);
                if !word.is_empty() {
                    return vec![(code, word, weight)];
                }
            }
        }
        return Vec::new();
    }

    let tokens: Vec<&str> = line.split(|c: char| c == '\t' || c == ' ' || c == '　').filter(|t| !t.is_empty()).collect();
    if tokens.is_empty() {
        return Vec::new();
    }

    // 2) 编码 词条 [权重]
    let first = clean_code(tokens[0]);
    if is_code_like(&first) {
        let mut weight = DEFAULT_WEIGHT;
        let mut word_end = tokens.len();
        if tokens.len() >= 3 {
            if let Some(w) = parse_weight(tokens[tokens.len() - 1]) {
                weight = w;
                word_end -= 1;
            }
        }
        let word = clean_word(&tokens[1..word_end].join(" "));
        if !word.is_empty() {
            return vec![(first, word, weight)];
        }
        return Vec::new();
    }

    // 3) 词条 编码 [权重]
    if tokens.len() >= 2 {
        let second = clean_code(tokens[1]);
        if is_code_like(&second) {
            let mut weight = DEFAULT_WEIGHT;
            let mut word = clean_word(tokens[0]);
            if tokens.len() >= 3 {
                if let Some(w) = parse_weight(tokens[2]) {
                    weight = w;
                } else if is_code_like(&clean_code(tokens[2])) {
                    // 词条 编码1 编码2 ...（一词多码）
                    let mut out = vec![(second.clone(), word, weight)];
                    for t in &tokens[2..] {
                        let c = clean_code(t);
                        if is_code_like(&c) {
                            out.push((c, clean_word(tokens[0]), weight));
                        }
                    }
                    return out;
                }
            }
            // 一词多码（形如「词条 编码1 编码2」且后面没有权重）
            if tokens.len() > 2 && tokens[2..].iter().all(|t| is_code_like(&clean_code(t))) {
                return tokens[1..]
                    .iter()
                    .map(|t| (clean_code(t), word.clone(), weight))
                    .collect();
            }
            word.clear();
            return vec![(second, clean_word(tokens[0]), weight)];
        }
    }
    Vec::new()
}

fn csv_quote(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// 从文件扩展名推断是否需要按文本方式导入
pub fn is_text_lex(path: &str) -> bool {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(ext.as_str(), "txt" | "yaml" | "yml" | "ini" | "csv" | "json" | "md")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_binary() {
        let mut lex = Lex::new();
        lex.entries.push(Entry { code: "a".into(), word: "工".into(), weight: DEFAULT_WEIGHT });
        lex.entries.push(Entry { code: "aa".into(), word: "式".into(), weight: 100 });
        lex.entries.push(Entry { code: "b".into(), word: "子".into(), weight: 200 });
        let dir = std::env::temp_dir().join("wubilex_rs_test");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("t.lex");
        let p = path.to_str().unwrap().to_string();
        lex.save_binary(&p).unwrap();
        let back = Lex::load_binary(&p).unwrap();
        assert_eq!(back.entries.len(), 3);
        assert_eq!(back.entries[0].word, "工");
        assert_eq!(back.entries[2].code, "b");
    }

    #[test]
    fn parses_formats() {
        let mut lex = Lex::new();
        lex.import_text_str("a 工\naa 式\n工 aaa\na=1,工\n工 a\n");
        assert_eq!(lex.entries.len(), 5);
    }
}