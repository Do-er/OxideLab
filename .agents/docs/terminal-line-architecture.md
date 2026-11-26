# 终端行相关架构规范

> 状态：已落地核心不变量（逻辑行号、时间戳按物理行、滚动/窗口分离、折叠快照坐标归一化）。剩余已知边界见 5.7。
> 本规范定义终端行号、时间戳、滚动、命令标记与绘制的统一行坐标模型。

## 一、问题陈述

终端里同一份内容在不同视角下表现为不同"行"，当前代码多处混用，导致：

- 关闭自动换行后滑杆比例错乱、内容错位；
- 行号与时间戳在折行链上重复或缺失；
- 命令标记高亮、折叠按钮、悬停操作各自按不同公式换算坐标，互相漂移。

根因是缺少一个统一的行坐标模型：物理行、逻辑行、显示行三套坐标没有明确的所有者与转换边界。

## 二、三套坐标模型

### 2.1 物理行（Physical line）

- **定义**：alacritty 网格（grid）里的一行。一条长内容在自动换行下占用多个物理行。
- **所有者**：终端核心（`oxideterm-terminal`），在持有完整 grid 锁时产生。
- **用途**：滚动、身份、搜索、选区、命令标记的存储坐标。
- **现有字段**（`TerminalRow`，`oxideterm-terminal-model/src/lib.rs:206`）：
  - `source_id`：emulator 行身份，跨裁剪稳定；
  - `absolute_line`：网格行号，`<0` 表示在回滚历史中；
  - `wrapped`：本行是否为上一行的软折行续行；
  - `signature`：内容签名，缓存失效用。

### 2.2 逻辑行（Logical line）

- **定义**：一条完整内容。一条物理行若 `wrapped == true`，则与上一物理行同属一条逻辑行。
- **所有者**：终端核心，在出快照时（持完整 grid 锁）沿 `wrapped` 链划分。
- **用途**：行号、时间戳。
- **核心不变量**：
  - 逻辑行号只标在逻辑行**首物理行**；续行留白、不占号。
  - 时间戳按**每物理行**记录（`source_id` 为 key），渲染层对续行留白；折叠/展开不得 restamp 未变化的行。
  - 逻辑行号**全局单调**：从缓冲区最老逻辑行 = 1 递增；scrollback 裁剪后最老行变了，行号整体前移（类似文本编辑器被裁剪头部）。

### 2.3 显示行（Display line）

- **定义**：实际绘制在视口里的一行。
- **所有者**：`DisplayView`（`oxideterm-gpui-terminal/src/app/display_view.rs`）。
- **用途**：绘制、命中测试、鼠标上报前的坐标转换。
- **核心不变量**：
  - 自动换行、无命令折叠时，显示行 = 物理行，映射为恒等。
  - 关闭自动换行时，一条逻辑行的多个物理行合并为一条显示行。
  - 命令折叠时，被折叠的物理行从显示行序列中移除，用占位行替代。

## 三、三层坐标的职责边界

| 层 | 坐标 | 生产者 | 消费者 |
|---|---|---|---|
| 核心 | 物理行、逻辑行号 | grid 快照（持锁） | Pane、DisplayView |
| Pane | 时间戳、滚动状态 | `TerminalPane` | DisplayView、绘制 |
| 视图 | 显示行 | `DisplayView` | `TerminalElement`、命令标记、搜索高亮 |

**禁止**：视图层用 `logical_context` 的局部窗口反推逻辑行号——`logical_context` 只覆盖可见窗口，链头可能不在窗口内，会算错编号。逻辑行号必须在核心层、持完整 grid 锁时算好。

## 四、数据流向

```text
PTY / SSH（物理行 + WRAPLINE）
        ↓ 同一把锁内
物理快照（TerminalSnapshot：物理行 + 逻辑行号 + 宽字符拼接元数据）
        ↓
DisplayView（命令折叠 → 软折行拼接 → 显示快照 + DisplayMap）
        ↓
TerminalElement（按显示行、可见列排版与绘制）
```

## 五、关键合同

### 5.1 滚动偏移与窗口首行分离

- `TerminalSnapshot.display_offset`：**用户滚动锚点**，底部恒为 `0`，始终以物理行记录，作为滑杆比例、选区与命令标记的稳定基准。
- `TerminalSnapshot.window_display_offset()`：**快照实际首行**的物理偏移。关闭自动换行时为包含完整长行而向上补齐的物理行只体现在这里，与 `display_offset` 保持分离。
- **no-wrap 滚动与视口填充合同**：
  - 存在纵向滑杆（有 scrollback、内容超过一屏）时，滚轮与翻页通过 `scroll_logical_lines` / `scroll_display_logical` 按**逻辑行**步进，并以底部满屏窗口首行 `bottom_anchor` 为基准换算为物理 `display_offset`，使视口在任意滚动位置均填满显示行，向下回到 `bottom_anchor` 及以下时直接对齐 `display_offset = 0`。
  - 只有合并后的总逻辑行数少于一屏高度时，内容从顶部对齐排列并允许底部留白，且不显示纵向滑杆。
  - 所有 `TerminalBackend` 实现（含本地 PTY、SSH worker、SSH PTY、Mosh、Telnet、Serial 与 Playback）均需提供 `snapshot_incremental_with_window` 与 `snapshot_with_display_offset_and_window`，确保滚动路径与渲染路径使用一致的 `SnapshotWindow::LogicalLines` 窗口语义。

### 5.2 逻辑行号的计算位置

- 逻辑行号由核心层在出快照时计算，附在 `TerminalRow.logical_index` 字段上（续行共享链首号，padding 行为 0）。已落地于 `assign_logical_indices`（`oxideterm-terminal/src/local/pty.rs`），全量快照与增量快照路径都统一赋值。
- 计算必须持完整 grid 锁，沿 `wrapped` 链划分；链头超出回滚上限时，该链只能显示仍保留的部分，并标记为"不完整"，不得伪造已淘汰内容的行号。

### 5.3 时间戳归属

- 时间戳 store 的 key 用**每物理行的 `source_id`**（跨裁剪稳定）。续行的 label 由渲染层留白，因此只有链首显示时间戳。
- 语义为「该物理行最后一次被修改的时间」。折叠/展开是纯视图变换，不改变任何行的 `source_signature`，因此**不得 restamp** 未变化的行。
- 真实空白逻辑行（`source_id != 0`）也记录并显示时间戳；只有底部 padding 行（`source_id == 0`）不记录、不显示。
- 相关现有结构：`TerminalRowTimestampStore`（`oxideterm-gpui-terminal/src/app.rs:796`）。

### 5.4 宽字符拼接元数据

- 后端必须明确标记行尾是否为 `LEADING_WIDE_CHAR_SPACER`，`DisplayView` 拼接时删除该占位；不得通过空格字符或 `wide` 猜测。
- 真实空格与宽字符占位必须可区分。

### 5.5 拼接行身份与缓存

- 拼接行签名必须覆盖所有成员的 `source_id`、修订、内容、光标与活动输入状态，任一成员变化即失效。
- 未变化成员继续共享 `Arc<Vec<TerminalCell>>`，不复制整段历史。

### 5.6 坐标消费者统一接入 DisplayMap

点击、双击、三击、链接、搜索、命令标记、折叠控件、时间戳、光标、输入法、自动建议、触发器、鼠标上报、双向文本，**统一**通过 `DisplayView`/`DisplayMap` 做显示坐标 ⇄ 物理坐标转换，不得各自换算。

### 5.7 折叠快照是统一坐标系的显示快照

命令折叠产生的快照（`folded_snapshot`）必须是**单一坐标系**的显示快照：

- 所有行（占位行与普通行）的 `absolute_line` 一律用「可见坐标」——从缓冲区最老可见行 = 0 计数，折叠隐藏的行不占位。已落地：`folded_snapshot` 收尾统一归一化 `absolute_line`。
- 折叠快照的 `scrollback_lines`/`display_offset`/`window_display_offset()` 彼此自洽，`window_display_offset()` 不再因首行是占位行还是普通行而语义漂移。
- 命令标记高亮、折叠按钮、折叠摘要、悬停操作**全部**以折叠快照的显示坐标定位，禁止一半读物理快照、一半读显示快照。已落地：折叠按钮与摘要统一走 `displayed_row_for_physical_line`。

**已知边界（未实现）**：折叠快照的 `logical_index` 尚未按折叠后连续重算，折叠隐藏行之后的行号可能跳号；且跨出视口的 scrollback 历史里，软折续行信息核心层未完整保留，折叠计数在那段历史仍按物理行。若要补齐，需把逻辑行计数下沉到核心层、为完整 buffer 维护逻辑行映射。

**Why:** 折叠快照当前把占位行 `absolute_line` 写成可见坐标、普通行沿用物理坐标，导致 `window_display_offset()` 推导的窗口顶部随首行类型变化，命令高亮条与折叠按钮的位置/长度错位。

## 六、实施建议

1. **先立核心不变量**：逻辑行号、时间戳归属、滚动/窗口分离，用聚焦测试锁定。
2. **核心层**：`TerminalRow` 增加逻辑行号；快照增加宽字符拼接元数据与窗口首行语义。
3. **DisplayView**：先无折叠拼接，再迁移命令折叠（折叠边界对齐完整折行链）。
4. **视图层**：行号读 `logical_index`、续行留白；命令标记统一物理行→显示行映射。
5. **回归**：带多行历史、长行向上补齐、折叠、跨成员搜索的样例。

## 七、验收标准

- 关闭自动换行后，滑杆大小与位置与实际内容一致，滚轮与翻页按逻辑行步进并保持满屏填充（仅总逻辑行数不足一屏时顶部对齐留白且不显示滑杆），拖动落点对齐完整逻辑行。
- 行号只在逻辑行首行显示，续行留白且不占号；时间戳随续行修改更新。
- scrollback 裁剪后行号整体前移，不出现跳跃或重复。
- 命令标记高亮、折叠按钮、悬停操作在普通 / no-wrap / 折叠三种模式下坐标一致。
- 跨成员搜索匹配范围连续，跳转目标映射正确。
- 块选区在 no-wrap 下按显示列对齐，复制不插入额外换行。
