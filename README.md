# Prompt Rewriter

[English](./README.en.md)

**Windows 上的全局提示词改写工具。** 在任意应用的输入框里按下 `Ctrl+Alt+E`，把草稿改写成更清楚的提示词并原地替换；按一次 `Ctrl+Z` 就能撤销。

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![CI](https://github.com/chenyuegu/prompt-rewriter/actions/workflows/ci.yml/badge.svg)](https://github.com/chenyuegu/prompt-rewriter/actions/workflows/ci.yml)
![Platform](https://img.shields.io/badge/platform-Windows%2011-0078D6)

> **状态：开发中，尚无发布版本。** 仓库里目前是应用骨架，改写流程按下方路线图逐项实现。

## 为什么做它

有的输入框没有「发送前改写」的入口，插件层也补不上。Prompt Rewriter 不依赖任何应用的调试接口或插件机制，直接从操作系统层面读写当前获得焦点的输入框。

## 规划中的能力

| 能力 | 说明 |
| --- | --- |
| 全局快捷键 | 默认 `Ctrl+Alt+E`，可在设置里改 |
| 改写 | 调用你自己配置的 API 服务商，支持 Anthropic Messages 与 OpenAI 兼容两种协议 |
| 原地写回 | 剪贴板加一批按键（`Ctrl+A` → `Ctrl+V`），在目标编辑器里是一次历史操作：`Ctrl+Z` 撤销，`Ctrl+Y` 重做 |
| 写回前复查 | 焦点或文本变了就不写，不覆盖你正在输入的内容 |
| 剪贴板保护 | 写入前快照，核验后恢复原内容 |
| 守卫 | 默认跳过终端与 Office 正文、密码框、只读框 |
| 常驻 | 托盘驻留、开机自启；API Key 存 Windows 凭据管理器 |

## 设计

```
Ctrl+Alt+E
  → 守卫：前台窗口 · 焦点是否为可编辑文本 · 输入法是否有未上屏内容
  → 读取草稿
  → 调服务商改写
  → 复查焦点与文本，没变才继续
  → 快照剪贴板 → 写入改写稿 → 发一批按键 Ctrl+A → Ctrl+V
  → 轮询核验文本 → 恢复剪贴板
```

## 路线图

| # | 阶段 | 状态 |
| --- | --- | --- |
| 1 | 脚手架、构建、托盘、快捷键 | 已完成 |
| 2 | Windows 平台层：UI Automation、按键注入、剪贴板 | 未开始 |
| 3 | 改写流水线与自检 | 未开始 |
| 4 | 服务商调用、配置与凭据 | 未开始 |
| 5 | 设置界面与悬浮条 | 未开始 |
| 6 | 开机自启、单实例、日志 | 未开始 |
| 7 | NSIS 安装包与验收 | 未开始 |

现在能跑起来的部分：启动后驻留托盘，注册 `Ctrl+Alt+E`，触发时只在控制台记一条日志；设置窗口是占位页。

## 开发

### 环境

| 项 | 要求 |
| --- | --- |
| 操作系统 | Windows 11，x64 |
| Rust | stable，宿主三元组 `x86_64-pc-windows-msvc`，含 `rust-src`、`rust-analyzer` 组件 |
| MSVC | VS 2022 Build Tools，含 x64 工具链与 Windows SDK |
| WebView2 | Windows 11 自带 |
| Node | `^20.19.0` 或 `>=22.12.0` |
| pnpm | 以 `package.json` 的 `packageManager` 为准 |

### 命令

```powershell
pnpm install
```

安装前端依赖。开发模式启动：

```powershell
pnpm tauri dev
```

构建主程序与安装包：

```powershell
pnpm tauri build
```

产物在 `src-tauri/target/release/`：主程序 `prompt-rewriter.exe` 可以直接运行，安装包在 `bundle/nsis/`。

提交前在 `src-tauri/` 目录下跑这三条，持续集成跑的是同一组：

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

只构建前端用 `pnpm build`。内存较小的机器上，release 构建可能因并行编译耗尽内存，调低 `src-tauri/.cargo/config.toml` 里的 `jobs`。

### 项目结构

```
prompt-rewriter/
├── src/            前端：Vue 3，纯 JavaScript
│   ├── main.js
│   ├── App.vue
│   └── styles/     tokens.css（设计 token）· base.css
└── src-tauri/      核心：Rust + Tauri 2
    ├── tauri.conf.json
    ├── icons/
    └── src/
        ├── lib.rs      装配
        ├── tray.rs     托盘
        └── hotkey.rs   全局快捷键
```

## 贡献

见 [CONTRIBUTING.md](./CONTRIBUTING.md)。缺陷与功能建议请提 issue。

## 许可证

[MIT](./LICENSE)。

默认系统提示词迁自 cc-prompt，其核心内容来自 cc-prompt-enhance-mod，两者均以 MIT 许可发布。声明见 [THIRD_PARTY_NOTICES.md](./THIRD_PARTY_NOTICES.md)。

## 免责声明

本项目是独立工具，与 Anthropic、OpenAI 没有关联，也未获其背书。Claude、Anthropic、OpenAI 等名称与商标归各自所有者。软件按「现状」提供，使用风险自担。
