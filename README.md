# WubiLexRS —— 五笔助手 Rust 重写版

用 Rust + 原生 Win32 API 重写的 [WubiLex](https://github.com/aardio/wubi-lex)（微软五笔码表 / 短语辅助工具）。
**完全离线**：源码中没有任何 HTTP / WinINet / 网络调用，程序不会联网，也没有在线更新功能。

> 本仓库（`jllioo0/wubi-rust`）是独立维护的 Rust 实现，不依赖、不引用原 aardio 仓库的任何资源或构建流程；
> 仅保留与微软五笔 `.lex` / `.lex` 短语库格式的兼容，以及原项目的出处说明（MIT）。

## 编译

需要 Rust 工具链（stable，MSVC 目标）与 Visual Studio Build Tools（含 Windows SDK）。

```bat
cargo build --release
```

产物：`target\release\WubiLexRS.exe`（单文件，约 364 KB，无第三方 crate，无需运行时依赖）。

## 功能

| 功能 | 说明 |
| --- | --- |
| 读取系统码表 | 解析 `C:\Windows\InputMethod\CHS\ChsWubi.lex`（imscwubi 二进制格式） |
| 打开码表 / 导入文本 | 左侧列表可打开多个 `.lex`；「导入文本」把文本码表（含 CSV/JSON 识别）载入当前视图；**选中左侧码表后，列表下方显示该文件的完整路径** |
| 词条编辑 | 右侧列表支持搜索、新增（编码/词条/权重）、修改选中、删除选中、批量改权重、去重 |
| 导入 / 导出 | 支持 WubiLex 文本码表、CSV、JSON，以及二进制 `.lex` 导出（可用于备份） |
| 保存为码表 | 当前码表 → imscwubi 二进制（写入前校验记录长度/编码长度，避免生成损坏文件） |
| 安装到系统 | 写入 `ChsWubi.lex`、`ChsWubiNew.lex`；写入前自动 `.bak` 备份、先完整解析校验；安装后重启 `ChsIME.exe` 让输入法重新加载新码表，并向所有已打开的窗口重新下发输入法，旧窗口无需重开即可使用 |
| 短语库 | 启动时自动载入系统自定义短语（`%AppData%\Microsoft\InputMethod\Chs\ChsWubiEUDPv*.lex`，mschxudp 格式）；可逐条新增/更新，点「保存」直接写回系统并立即生效（脚本启动时自动开启 EUDP、重启输入法）；编码冲突时短语优先于码表 |
| 修复输入法 | 校验系统码表结构：索引写错则重建索引（保留全部词条），文件损坏则从 `.bak` 恢复；兼容旧版本写坏的码表 |
| 反查 | 输入汉字 → 显示编码（支持 86/98 等系统码表） |
| 设置 | 中英文标点、半角、拼音混输、微软五笔 EUDP、开机启动、候选词数量（写注册表） |
| 中英文切换 | 快捷键 `Ctrl+Alt+E`（或设置页按钮）给当前窗口发一次 `Shift`，切换输入法的中文/英文模式；英文模式下可连续输入英文。不会新增/删除系统键盘布局 |

权重语义与原版一致：文本里的数字即界面权重，数值越大越靠前；底层写入文件时自动换算成 `imscwubi` 的原始 WORD（`0xFFFF - 权重`）。

原 aardio 版中的**联网功能全部移除**（在线码表下载、在线更新、字根图在线获取、百度联想词），死代码（`hotkey.aardio` 超级热键、`lexNetContents.aardio`）不再移植。

## 命令行（可选，用于批量处理与验证）

```bat
WubiLexRS.exe --info <码表>             输出码表统计
WubiLexRS.exe --extract <码表> <txt>    二进制码表导出为文本
WubiLexRS.exe --convert <txt> <码表>    文本码表转换为二进制
WubiLexRS.exe --install <码表>          安装到系统（需管理员权限，自动备份 .bak）
WubiLexRS.exe --refresh-ime             向所有已打开的窗口重新下发中文输入法（旧窗口切不到五笔时用）
WubiLexRS.exe --toggle-ime              给当前前台窗口发一次 Shift（切换输入法中文/英文模式）
WubiLexRS.exe --phrase-info <短语库>    输出短语库统计
```

示例（已验证：系统码表 95052 词条 / 79702 编码，导出→转换往返字节一致）：

```bat
WubiLexRS.exe --info "C:\Windows\InputMethod\CHS\ChsWubi.lex"
WubiLexRS.exe --extract "C:\Windows\InputMethod\CHS\ChsWubi.lex" out.txt
WubiLexRS.exe --convert out.txt out.lex
```

## 与 aardio 原版的差异

- 移除全部联网逻辑与在线更新，改为纯离线 + 手工更新。
- 修正原版缺陷：`outputMap` 未定义导致词频排序失效、短语库二进制分支缺少 `return`、`lexPath` 未定义、码表记录长度缺少越界校验、`=`/`==` 混用。
- 原版依赖管理员权限才能启动（`//RUNAS//`）；重写版仅在“安装到系统”操作时请求提权。
- 原版用 takeown/icacls 改系统文件 ACL；重写版在普通写入被拒时启用 `SeRestorePrivilege` 直接写入，**不改动系统 ACL、不改文件所有者**，对系统影响更小。

## 安全性说明

- 程序不发起任何网络请求，码表与短语全部来自本地文件。
- 安装系统码表前会完整解析校验；任何一步失败都不会留下半写入的文件。
- 写入前自动生成 `<目标>.bak`，可用它手工回滚。

## 代码结构

```
src/
  main.rs      窗口、控件、事件分发、命令行入口
  lex.rs       imscwubi 码表读写、文本/CSV/JSON 导入导出、统计
  phrase.rs    mschxudp 短语库读写
  settings.rs  注册表设置、系统码表路径、开机启动
  win32.rs     最小 Win32 FFI 声明与常用封装（零依赖）
```