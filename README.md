# HashTools

一个用 Rust 编写的哈希计算 / 校验工具，提供**命令行**与**图形界面**两种形态。
支持 md5、sha1、sha224、sha256、sha384、sha512、**sm3（国密）**、blake3，
可对文件、标准输入或文本计算哈希，并对期望值做一致性校验。

## 快速开始

```bash
cargo build --release                      # 命令行版：target/release/HashTools.exe
cargo build --release -p hashtools-gui     # 图形界面：target/release/HashToolsGUI.exe
```

### 命令行

```bash
# 列出支持的算法
HashTools list

# 计算标准输入（默认 sha256）
echo -n "abc" | HashTools hash

# 计算文件，一次输出多个算法
HashTools hash -a md5,sha256,blake3 ./README.md

# 国密 SM3
echo -n "abc" | HashTools hash -a sm3

# 大写输出
HashTools hash -a sha512 -u ./README.md

# 校验（算法按哈希长度自动推断）
HashTools verify ./README.md <期望的哈希值>

# 校验国密 SM3（32 字节长度与 sha256 相同，需显式指定算法）
HashTools verify -a sm3 ./README.md <期望的 SM3 值>
```

退出码约定：`hash` / `list` 成功为 `0`；`verify` 通过为 `0`、不匹配为 `1`；
运行期错误（文件打不开、算法名非法等）为 `1` 且错误信息写入标准错误。

### 图形界面

```bash
cargo run -p hashtools-gui --release
# 或直接运行 target/release/HashToolsGUI.exe
```

界面分两个页签：

- **哈希计算**：选文件（可拖入窗口）或输入文本 → 勾选算法（可多选）→ 计算。
  大文件在后台线程流式读取，带百分比进度条，结果逐行显示并可单独/一键复制。
- **哈希校验**：给定期望哈希 → 自动按长度推断算法（也可手动指定）→ 比对并显示
  通过 / 失败、期望值与实际值、耗时。

右上角可切换浅色/深色主题。中文依赖系统字体（Windows 优先微软雅黑，其次黑体/等线/宋体），
找不到时标题栏会提示「未找到中文字体」，界面仍可运行。

> **关于黑色 cmd 窗口**：Rust 默认把程序编译成 Windows **console 子系统**，双击时会先分配一个
> 控制台窗口。`gui/src/main.rs` 里的 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`
> 让 release 构建标记为 GUI 子系统（PE `Subsystem = 2`），双击不再出现黑窗；debug 构建仍保留控制台，
> 方便查看日志与 panic 回溯。因此「要日志」用 `cargo run -p hashtools-gui`，「要干净窗口」用
> `cargo build --release -p hashtools-gui`。

## 目录结构

```
HashTools/
├── Cargo.toml            # 工作区根 + 核心包：lib + bin 双目标、依赖、lint 规则
├── README.md
├── src/                  # 核心库与命令行
│   ├── main.rs           # 入口层：解析参数 → 调用库 → 翻译退出码
│   ├── lib.rs            # 库根：模块声明与对外导出
│   ├── app.rs            # 应用层：组装 Config、分发子命令
│   ├── cli.rs            # 接口层：clap derive 参数定义
│   ├── config.rs         # 基础层：默认值、算法解析策略
│   ├── error.rs          # 基础层：thiserror 统一错误
│   ├── source.rs         # 基础层：文件 / stdin 统一读取、分块喂数据、进度回调
│   ├── hasher/
│   │   ├── mod.rs        # 领域层：Algorithm 枚举、HashEngine trait、工厂
│   │   ├── digest_engine.rs  # digest 生态（md-5 / sha1 / sha2 / sm3）适配
│   │   └── blake_engine.rs   # blake3 适配
│   └── commands/
│       ├── mod.rs
│       ├── hash.rs       # hash 子命令
│       ├── verify.rs     # verify 子命令
│       └── list.rs       # list 子命令
├── gui/                  # 图形界面（独立 crate，不污染 CLI 依赖）
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs       # eframe 启动、窗口配置
│       ├── app.rs        # 根状态、页签切换、主题、拖放文件
│       ├── fonts.rs      # 中文字体探测与加载
│       ├── worker.rs     # 后台计算线程 + 进度 channel
│       └── ui/
│           ├── mod.rs    # 共享小工具（SourceKind、字节格式化）
│           ├── hash_panel.rs     # 哈希计算页签
│           └── verify_panel.rs   # 哈希校验页签
└── tests/
    └── cli.rs            # 集成测试：以真实进程验证命令行行为
```

## 架构说明

- **工作区分层**：`hashtools`（核心库 + CLI）与 `hashtools-gui`（图形界面）是两个 crate，
  GUI 通过 `path` 依赖复用核心库的公开 API。CLI 的依赖里不含任何图形库，
  `HashTools.exe` 仍然是 800 KB 级别；GUI 单独构建成 15 MB 左右的单文件 exe。
- **GUI 复用而非重写**：算法枚举、流式读取、错误类型全部来自核心库，
  GUI 只新增「后台线程 + 进度回调 + 界面状态」三件事。
- **进度回调下沉到库层**：`source::hash_reader_with_progress` 让 CLI 与 GUI 共用同一套
  分块读取逻辑，回调由调用方决定是渲染进度条还是忽略。
- **线程模型**：计算跑在 `std::thread`，通过 `mpsc::channel` 回传 `Progress` / `Finished` /
  `Failed`，UI 每帧 `try_recv` 非阻塞消费并 `request_repaint`，因此大文件不会卡死窗口。

## 分层约定

| 层 | 模块 | 允许依赖 |
| --- | --- | --- |
| 入口层 | `main.rs` | clap、库层 |
| 应用层 | `app.rs` | cli、commands、config |
| 接口层 | `cli.rs` | clap、commands 的参数结构 |
| 业务层 | `commands/*` | hasher、source、config、error |
| 领域层 | `hasher/*` | 仅标准库与摘要算法库 |
| 基础层 | `source`、`config`、`error` | 标准库、thiserror |

依赖方向自上而下，领域层不感知命令行与文件系统，因此可以脱离 CLI 单独测试。

GUI 侧同样分层：`main`（窗口）→ `app`（根状态/页签/主题）→ `ui/*`（页签绘制）→
`worker`（后台线程）→ 核心库。`ui` 层不直接做 IO，一切计算都交给 `worker`。

## 扩展方式

- **新增算法**：在 `hasher::Algorithm` 增加变体 → 在 `hasher::create` 接上引擎 →
  若算法 API 与 `digest` 不同，仿照 `blake_engine.rs` 写一个适配器。
- **新增子命令**：在 `commands/` 建模块并提供 `run(args, &Config) -> Result<ExitCode>` →
  在 `commands/mod.rs` 声明 → 在 `cli::Command` 增加变体 → 在 `app::App::run` 增加分支。
- **改默认值**：只改 `config.rs`，业务代码无需变动；后续接配置文件或环境变量也从此处扩展。

## 开发命令

```bash
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
cargo build --release                      # 全部成员
cargo build --release -p hashtools-gui     # 仅 GUI
cargo build --release -p hashtools         # 仅 CLI
```

## 说明

- 大文件按 64 KiB 分块流式读取，内存占用恒定；多算法共用同一次读取，输入只被消费一次。
- `verify` 在未指定 `--algorithm` 时按哈希长度推断算法；sha256 / sm3 / blake3 同为 32 字节，
  此时默认推断为 sha256，需要其余两者请显式指定 `-a sm3` 或 `-a blake3`。

## 国密支持

| 算法 | 标准 | 输出 | 用途 | 状态 |
| --- | --- | --- | --- | --- |
| SM3 | GB/T 32905-2016（GM/T 0004-2012） | 256 位 | 消息摘要，可替代 sha256 | 已支持，`-a sm3` |
| SM4 | GB/T 32907-2016 | 128 位分组 | 对称加密（分组密码） | 未支持（非哈希，需密钥/模式/填充语义） |
| SM2 | GB/T 32918 | — | 椭圆曲线签名 / 加密 | 未支持（非哈希） |

SM3 已通过 GB/T 32905-2016 附录 A 的两组标准测试向量，并与 `openssl dgst -sm3` 结果逐字节一致：

```
$ printf 'abc' | HashTools hash -a sm3
66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0  <stdin>
$ printf 'abc' | openssl dgst -sm3
SM3(stdin)= 66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0
```

SM3 走的是标准 `digest` trait，直接复用 `DigestEngine`，没有新增适配器。
依赖固定在 `sm3 = "0.4"`：0.5 系列改用 digest 0.11，与本项目 md-5/sha1/sha2 的 digest 0.10 不兼容。

若后续要加 SM4，建议单独开 `cipher` 子命令（`-m ecb/cbc/gcm`、`-k`、`-iv`、padding 策略），
而不是塞进 `hash` 语义里——分组密码和摘要的输出/校验模型不同。
