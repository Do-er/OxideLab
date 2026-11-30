---
trigger: always_on
glob:
description:
---

# Cargo Execution Constraints

- AI 严禁擅自执行可能打乱编译缓存、触发全量重新构建或显著增加本地编译时长的 Cargo 命令。
- 严禁 AI 执行的操作包括但不限于：
  - `cargo build`（无论是 debug 还是 --release）
  - `cargo run`
  - `cargo clean`
  - 修改或引入可能导致 Cargo 重新计算全局构建指纹（Fingerprint）的配置（例如修改 `config.toml` 中的 `linker`、`rustflags` 等全局编译选项）
- AI 进行代码修改后的编译与类型校验时，**仅允许执行快速检查命令**，且不带测试目标：
  ```bash
  cargo check -p oxideterm-gpui-app
  ```
- 禁止用独立 `CARGO_TARGET_DIR`、临时 worktree 或临时克隆绕开上述限制。判断补丁或分支能否合入时，只用 `git` 与源码级静态检查（`git apply --3way` 试摘、`git patch-id` 比对、符号 `grep`），不以编译结果代替。
- 不触发 Rust 编译的静态检查不受限制，例如 `python scripts/quality/audit_i18n.py`。
- 任何完整的二进制构建、客户端运行启动或正式打包，必须交由用户在终端自行掌控并执行。

## 测试目标（`cargo test`）的执行契约

- **默认不自动执行** `cargo test`、`cargo check --tests`、`cargo check --all-targets`、`cargo nextest`，也不执行任何会编译或运行 `#[cfg(test)]` 目标的命令。
- 代码改动需要测试验证时，AI 必须**明确告知用户需要执行的命令**，而不是只写“请运行测试”。命令要可直接粘贴执行，并收窄到受影响的 crate 与模块：
  - 单元测试在 lib 内：`cargo test -p <crate> --lib`
  - 只跑相关用例：`cargo test -p <crate> --lib <test_filter>`
  - 桌面端测试位于 `oxideterm-gpui-app` 的 `oxideterm-native` 二进制目标，需带 `--bin`。
- 告知命令时说明预期结果（如“预期 141 passed, 0 failed”）与失败时应反馈的内容，便于用户判断。
- **用户明确指示运行 `cargo test` 时，AI 可以自动执行**，包括用户针对某次改动回复“跑测试”“跑一下完整测试”“运行测试”等明确授权的表述。
- 授权仅覆盖该次指示的范围（指定的 crate、模块或用例）。用户未点名但明显属于同一次验证的后续命令可沿用一个明确的“跑测试”授权；越出该范围的新目标仍需再次确认。
- 用户要求“修复失败测试”时，视为授权运行定位该失败所必需的聚焦测试命令。修复阶段仍遵循集中修改后统一重跑，不逐次全量构建。
