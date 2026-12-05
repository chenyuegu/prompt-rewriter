# 贡献指南

感谢你考虑为 Prompt Rewriter 做贡献。简体中文或英文都可以。

## 报告问题

- 缺陷请用「缺陷报告」模板，写上 Windows 版本、复现步骤、预期行为。
- 涉及目标应用的，注明应用名称与版本。
- 漏洞不要开公开 issue，见 [安全策略](./SECURITY.md)。

## 提交改动

1. Fork 仓库，从 `main` 拉分支：`feature/<主题>` 或 `fix/<主题>`。
2. 按[开发约定](#开发约定)完成改动，保证检查全部通过。
3. 发起 pull request，填完模板里的清单。

提交信息用 [Conventional Commits](https://www.conventionalcommits.org/zh-hans/)：以 `feat:`、`fix:`、`docs:`、`chore:` 等类型开头，后面跟一句简短说明。

## 开发约定

环境搭建与构建命令见 [README](./README.md#开发)。

提交前这些检查必须通过：

```powershell
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

前端单独构建：`pnpm build`。持续集成跑的是同一组检查。

代码风格：

- 前端是纯 JavaScript，不用 TypeScript。Vue 组件用 `<script setup>`，状态用 `reactive({...})` 按功能域组织。
- 文件名写清职责与所属域，用 kebab-case，如 `rewrite-ipc.js`；不用 `api.js` 这类裸名。
- 前端与 Rust 之间的调用只走 `src/api/*-ipc.js`。
- 枚举值一律大写。
- Rust 一个职责一个文件；注释只写代码推不出来的东西，越短越好。
- 界面是单色风格，设计 token 只在 `src/styles/tokens.css` 定义。

## 行为边界

工具会向其他应用的输入框注入按键。改动写回流程时，保持这三条：

- 只发 `Ctrl+A`、`Ctrl+V`，放在同一批 `SendInput` 里。
- 写回前复查焦点与文本，变了就不写。
- 剪贴板先快照，核验后再恢复。
