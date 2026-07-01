# lazyterminal

**An interactive TUI tool** (built with Rust + [ratatui](https://github.com/ratatui/ratatui)) that beautifies your terminal end-to-end.

**一个交互式 TUI 工具**（基于 Rust 和 [ratatui](https://github.com/ratatui/ratatui)），一站式美化你的终端。

1. **Fonts / 字体** — download & install Nerd Fonts (default) or coding fonts (Cascadia Code, Maple Mono, JetBrains Mono, Fira Code, ...). Tries to install automatically; falls back to clear manual instructions. / 下载并安装 Nerd Fonts（默认）或编程字体（Cascadia Code、Maple Mono、JetBrains Mono、Fira Code 等）。优先自动安装，失败则给出清晰的手动指导。

2. **Prompt engines / 提示引擎** — Oh My Posh / Oh My Zsh / Oh My Fish / Starship, with official presets *and* hand-tuned `lazyterminal` presets. / 支持 Oh My Posh / Oh My Zsh / Oh My Fish / Starship，包含官方预设和精心调校的 `lazyterminal` 专属预设。

3. **CLI tools / CLI 工具** — pick from a catalog (tmux/zellij, yazi, thefuck, fastfetch/neofetch, lazygit, btop, eza, fd, fzf, bat, zoxide, ripgrep, atuin, delta, dust, procs, tldr, ...). / 从工具目录中挑选（tmux/zellij、yazi、thefuck、fastfetch/neofetch、lazygit、btop、eza、fd、fzf、bat、zoxide、ripgrep、atuin、delta、dust、procs、tldr 等）。

4. **Mirror strategy / 镜像策略** — pick "direct GitHub", "GitHub then mirrors", or "test it for me" — because some networks can't reach GitHub at all. A dozen+ mirrors are bundled. / 选择"直连 GitHub"、"GitHub 后回退镜像"或"自动测试最佳镜像"——因为某些网络环境完全无法访问 GitHub。内置十余个镜像。

5. **Safety check / 安全检查** — verifies every selected operation actually landed (binary present, shell rc wired, font registered, deps present) and reports what's missing. / 验证每个选中的操作是否真正生效（二进制是否存在、shell rc 是否配置、字体是否注册、依赖是否安装），并报告缺失项。

---

## What's New / 更新内容

| Feature / 功能 | Description / 说明 |
|---|---|
| **CLI flags / 命令行标志** | `--help`, `--version`, `--dry-run`, `--no-color`, `--lang`, `--config`, `--skip-mirror-probe` |
| **Config file / 配置文件** | `~/.lazyterminal/config.toml` — persistent settings across sessions, auto-saved on Done / 跨会话持久化配置，完成时自动保存 |
| **SHA-256 checksum / 校验和** | Verify every downloaded file's integrity / 验证每个下载文件的完整性 |
| **GPG verification / GPG 验证** | Standalone module exists (`src/gpg.rs`) but not yet wired into the install flow — planned / 独立模块已存在但尚未接入安装流程——计划中 |
| **CI/CD workflows / CI/CD 工作流** | Cross-platform test (Ubuntu, Windows, macOS), lint, fmt, doc, and release pipeline configured. Release not yet triggered by tags. / 跨平台测试、lint、格式化、文档和发布流水线已配置。尚未通过标签触发发布。 |
| **Tests / 测试** | 92 unit + integration tests covering config, CLI, verification, and wizard state / 92 个单元+集成测试覆盖配置、CLI、验证和向导状态 |
| **Code structure / 代码结构** | `tui.rs` refactored into `src/tui/` (mod, header, render) / `tui.rs` 重构为 `src/tui/` 目录（mod、header、render） |

---

## Quick start / 快速开始

```bash
cargo run --release
```

Navigate with `↑/↓`, select with `Space`/`Enter`, confirm with `Enter`, go back with `Esc`, toggle help with `?`, quit with `q`/`Ctrl+C`.

操作：`↑/↓` 导航，`Space`/`Enter` 选择，`Enter` 确认，`Esc` 返回，`?` 切换帮助，`q`/`Ctrl+C` 退出。

The wizard flow / 向导流程:

```
Language → Welcome → Mirror → Fonts → Prompt Engine → Preset → Tools → Review → Run → Verify
```

---

## CLI Options / 命令行选项

All flags are optional. Run `lazyterminal --help` for the full list.

所有标志均为可选——运行 `lazyterminal --help` 查看完整列表。

| Flag / 标志 | Short / 短形式 | Description / 说明 |
|---|---|---|
| `--help` | | Print help information and exit / 打印帮助信息并退出 |
| `--version` | | Print version information and exit / 打印版本信息并退出 |
| `--dry-run` | | Skip all side effects; print what would happen and exit / 跳过所有实际操作，仅打印将要执行的操作并退出 |
| `--no-color` | | Disable colored output / 禁用彩色输出 |
| `--lang` | `-l` | Override the interface language (e.g. `en`, `zh-CN`) / 覆盖界面语言（如 `en`、`zh-CN`） |
| `--config` | | Path to a custom config file / 自定义配置文件的路径 |
| `--skip-mirror-probe` | | Skip the mirror-probe step and use direct GitHub downloads / 跳过镜像探测步骤，直接使用 GitHub 下载 |

---

## Configuration / 配置

`lazyterminal` stores persistent settings in `~/.lazyterminal/config.toml`. A config file can also be specified on the fly with `--config`.

`lazyterminal` 将持久化设置保存在 `~/.lazyterminal/config.toml` 中。也可以通过 `--config` 临时指定一个配置文件。

```toml
# ~/.lazyterminal/config.toml

# Interface language override / 界面语言覆盖
lang = "zh-CN"

# Mirror strategy: "direct" | "mirror-first" | "test-it"
mirror_strategy = "direct"

# Selected fonts / 选中的字体
selected_fonts = ["JetBrainsMono", "FiraCode"]

# Last-chosen prompt engine / 上次选中的提示引擎
last_engine = "starship"

# Last-chosen preset / 上次选中的预设
last_preset = "pastel-powerline"

# Selected CLI tools / 选中的 CLI 工具
selected_tools = ["lazygit", "btop", "eza"]
```

Every field is optional; missing fields degrade to auto-detected defaults. CLI flags take precedence over config file values.

每个字段都是可选的；缺失的字段会回退到自动检测的默认值。命令行标志优先于配置文件。

---

## Safety / 安全验证

**SHA-256 checksum / 校验和** — every release artifact includes a `.sha256` checksum file. `lazyterminal` computes the hash of downloaded files and compares it against the expected value, rejecting corrupted or tampered downloads.

每个发布制品都附带 `.sha256` 校验文件。`lazyterminal` 计算下载文件的哈希值并与期望值对比，拒绝已损坏或被篡改的下载。

**GPG signature (planned) / GPG 签名（计划中）** — a standalone GPG verification module exists in `src/gpg.rs` but is not yet wired into the install flow. SHA-256 remains the primary verification mechanism.

独立的 GPG 验证模块已在 `src/gpg.rs` 中存在，但尚未接入安装流程。SHA-256 仍然是主要的验证机制。

---

## Languages / 语言

The **first** step picks an interface language. `lazyterminal` auto-detects your system locale and pre-selects it, but you can always switch. Both options show their own name so navigation works in any language:

**第一步**选择界面语言。`lazyterminal` 会自动检测你的系统区域设置并预选，但你随时可以切换。两个选项都显示自身的语言名称，因此导航在任何语言下都可用：

- **English**
- **简体中文**

Adding a locale = append a `Lang` variant + translation arms in `src/i18n.rs`. Brand names (Oh My Posh, Starship, lazygit, ...) stay verbatim everywhere.

新增语言 = 在 `src/i18n.rs` 中添加 `Lang` 变体 + 翻译分支。品牌名称（Oh My Posh、Starship、lazygit 等）在所有语言中保持原样。

---

## Why mirrors? / 为什么需要镜像？

GitHub raw / releases are blocked or throttled in many regions. `lazyterminal` can probe mirrors and route downloads through whichever responds, so the same flow works behind restricted networks.

GitHub 的 raw 内容和 releases 在许多地区被封锁或限流。`lazyterminal` 可以探测镜像并通过响应最快的镜像路由下载，因此在受限网络环境下也能正常工作。

---

## CI/CD

Workflows are configured in `.github/workflows/`:

| Workflow / 工作流 | What it does / 功能 |
|---|---|
| **CI** | Ubuntu, Windows, macOS — `cargo test`, `cargo clippy`, `cargo fmt`, `cargo doc`. Code coverage via `cargo-tarpaulin` + Codecov on Ubuntu. Runs on every push and PR. / 每次推送和 PR 时跨 3 平台运行测试、lint、格式化检查、文档构建。Ubuntu 上运行代码覆盖率报告。 |
| **Release** | Triggered on `v*` tags — builds binaries for all 3 platforms, generates SHA-256 checksums, publishes GitHub release with release notes. Configured but not yet triggered. / 配置完毕，尚未触发。 |
| **Dependabot** | Automated dependency updates / 自动依赖更新 |

92 tests (13 unit + 69 binary + 4 cli + 3 config + 3 verify integration) run across 3 OS targets on every push and PR.

92 个测试（13 单元 + 69 二进制 + 4 CLI + 3 配置 + 3 验证集成测试）在每次推送和 PR 时跨 3 个操作系统运行。

---

## Code quality / 代码质量

- `rustfmt.toml` and `clippy.toml` configured / 已配置
- Command injection hardening applied / 命令注入防护已应用
- Unsafe FFI usage documented / 不安全 FFI 用法已注释说明

---

## Notes / 备注

- Windows installers prefer `winget` / `scoop`, then `cargo`.
- macOS/Linux prefer `brew` / `apt` / `dnf` / `pacman` / `cargo` / `pipx`.
- Nothing is run with blind `sudo`; manual steps are surfaced when a package manager isn't available. / 不会盲目使用 `sudo`；当没有可用的包管理器时，会给出手动操作步骤。

- Build with / 构建方式: `cargo build --release`
- Binary / 二进制文件: `target/release/lazyterminal.exe` (Windows) or `target/release/lazyterminal` (macOS/Linux)
- Toolchain / 工具链: `stable-x86_64-pc-windows-gnu`