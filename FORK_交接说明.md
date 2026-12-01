# minzi1001 / 岛仔 fork 交接说明

更新日期：2026-12-01。本文记录本 fork 自己的改动、本机构建方式和验证边界，供后续同步原作者版本时使用。

## 1. 当前基线与仓库

| 项目 | 当前值 |
| --- | --- |
| 自己的仓库 | <https://github.com/minzi1001/xiaotang-daozai> |
| 原作者仓库 | <https://github.com/Renly1994/xiaotang-daozai> |
| 本地目录 | `D:\Rust_Projects\xiaotang-daozai` |
| 当前分支 | `main`，属于自己的 fork |
| 原作者基线 | `v0.6.72`，提交 `d7659dc647293a3465897c13800e5dc9f9a778fb` |
| 本地合并提交 | `52b6c6d`，保留原本的本地提交历史，并合入上述版本 |
| 升级前备份分支 | `backup/local-0.6.66-animation-before-0.6.72`，本地保留 |

远程配置：

- `origin` 的 fetch / push 地址都是自己的 `minzi1001/xiaotang-daozai`。
- `upstream` 用于读取原作者代码；其 push 地址为 `disabled://original-author-push-blocked`。
- `remote.pushDefault=origin`、`branch.main.pushRemote=origin`。
- 推送明确指定 `git push origin HEAD:refs/heads/main`，不使用 `--force`、`--all` 或 `--tags`。

原作者 `AGENTS.md` 中的 `D:\A-TangHao\…` 和 `D:\daozai-build\…` 是原作者机器的工作树安排。本 fork 的本地路径与测试程序入口以本文及当前用户明确给出的工作区要求为准。

## 2. 我自己的关键改动

### 2.1 悬停立即展开

原版流程包含常规模式约 200 ms、极简模式约 400 ms 的悬停等待，期间先轻微预膨胀。等待的用途是降低误触；本 fork 按用户偏好取消这一步，鼠标进入有效岛体范围后直接设置展开宽高目标，由弹簧完成动画。

保留原来的展开弹簧、轻微过冲、可中途打断的连续运动，以及移开后 120 ms 的收起缓冲。普通模式、极简模式和浏览器自动极简模式使用相同的立即展开原则；极简模式的岛外浏览器标签栏仍应正常接收鼠标。

静态低频帧唤醒、开始展开或收起的首帧，限制传给形变弹簧的时间步长，避免把此前空闲的一大段时间算入新动画，造成首帧跳跃。

### 2.2 仅在短暂形变时适配屏幕刷新率

新增 `FramePacer`，通过 Windows 当前窗口所在屏幕读取刷新率，刷新率未知时回退 60 Hz。读取依附现有的屏幕定位刷新，不在每个动画帧里枚举屏幕。

- 展开、收起等面板尺寸尚未稳定时，按屏幕刷新间隔调度。
- 以帧起点计算下一次截止时间，扣除本帧已经消耗的工作时间，避免“渲染耗时 + 再完整等待一帧”。
- 只在短暂形变期间请求 `timeBeginPeriod(1)`；结束、隐藏或退出时平衡释放。
- 静止界面、音乐、宠物等持续动效继续使用上游低频策略，不将应用长期锁到屏幕最高刷新率。
- 调度频率是目标值，不保证实际 GPU、读回及桌面合成能够达到同等显示帧率。

### 2.3 立即展开后的点击兼容

取消等待会让常驻入口更早淡出或移动。使用 `resident_press` 保存开始于常驻态的按下操作，并在淡出期间维持入口命中坐标，让天气、额度等入口的“按下 → 展开 → 松开”仍然生效。

展开稳定后，后续点击正常交给展开面板，不能让已隐藏的常驻入口继续拦截。侧边停靠的入口定位也作对应处理。

### 2.4 与 0.6.72 新渲染流程的衔接

以原作者 0.6.72 为底重新接入上述优化，保留其局部画面读回、交互截图、最终稳定帧交付、页面高度弹簧和宽常驻条同步收窄等逻辑。

特别保留截图交付帧的免等待规则：截图已经按截止时间等待过，紧接着负责交付画面的那一帧不能再额外睡一帧，否则会降低动画帧率。上游 `SWELL` 常量仍用于轮廓余量，不代表恢复了预膨胀阶段。

### 2.5 改动文件清单

相对原作者 `v0.6.72`，产品源码及测试只在以下六个文件存在差异；本文是额外新增的 fork 说明。

| 文件 | 自己的改动 |
| --- | --- |
| [src/app.rs](src/app.rs) | 立即展开、首帧时间步长、形变状态输出、常驻点击保护、宽条轨迹衔接 |
| [src/frame_pacing.rs](src/frame_pacing.rs) | 短暂形变的刷新率调度、截图交付帧规则、高精度定时生命周期及单元测试 |
| [src/main.rs](src/main.rs) | 将调度器接入帧循环、截图截止时间、屏幕变化与重绘请求 |
| [src/native.rs](src/native.rs) | 读取窗口所在显示器的当前刷新率 |
| [src/layered.rs](src/layered.rs) | 仅新增高刷新率读回回归测试，生产读回逻辑保持上游版本 |
| [src/ui_tests.rs](src/ui_tests.rs) | 更新等待行为的旧预期，增加立即展开、点击保护、多刷新率及恢复低频的回归检查 |

`Cargo.toml`、`Cargo.lock`、`build.rs`、插件、材质、无线电量等其余产品代码保持原作者 0.6.72。早期提交 `8012a1f` 的 D 盘 SDK 搜索改动仍可在历史中找到，但其代码差异已在本次合并中撤回；本机资源编译通过构建环境完成。

`compare/`、`界面分析.md`、`.codegraph/` 是原有本地未跟踪资料，不包含在本次提交和推送内。

## 3. OLED 像素偏移

功能仍在，使用原作者 [src/oled_shift.rs](src/oled_shift.rs) 的实现：开启后每 45 秒移动 1 个物理像素，范围为 ±3 像素。收起、静止且没有交互时移动，展开、点击、拖拽时暂停；不改变用户保存的岛体位置。

本 fork 只随取消悬停等待移除了已经不存在的等待状态判断，没有重写 OLED 策略。该功能用于减轻静态像素长期停留，不能承诺完全避免烧屏。

## 4. 本地编译和程序入口

### 4.1 交付结果

- 程序：`target/x86_64-pc-windows-msvc/release/daozai.exe`。
- 同时编译：`target/x86_64-pc-windows-msvc/release/daozai-codex-adapter.exe`。
- 桌面入口：`岛仔－当前测试版.lnk`，指向本仓库上述 Release 程序。
- 本轮 `daozai.exe` 的 FileVersion / ProductVersion 都是 `0.6.72`。
- 本轮 SHA256：`CF90898B16F6AA325ADAFA28A90C40C8E92BE9CBBCF406589C0EF6DCD1E6B531`。
- 已核对图标、快捷方式目标、启动进程路径及启动响应。隔离数据目录中的试运行实例已关闭。

### 4.2 构建要求

使用 PowerShell、MSVC Rust 工具链及原作者锁定的依赖；Release 启用 `sdk-js,sdk-material`，并按原作者脚本构建和内置 Halo 无线电量组件，不省略这些功能。

本机 `CARGO_HOME=D:\Rust\.cargo`、`RUSTUP_HOME=D:\Rust\.rustup`。Halo 构建要求 Python 3.12 x64；上轮通过 `uv` 将它安装在 `target/sync-0.6.72-python/`，`target/halo-battery/venv/` 是原作者构建脚本创建的环境。这些目录都是可再生成的构建工具及产物。

上游 `build.rs` 仅从 C 盘标准 SDK 路径查找 `rc.exe`，本机实际使用：

```text
D:\Windows Kits\10\bin\10.0.26100.0\x64\rc.exe
```

因此本机用该 `rc.exe` 编译原始 `app.rc`，通过构建期链接参数加入图标和版本资源。不要因为日志里出现上游“未找到 rc.exe”就认为最终 EXE 一定缺少资源，应检查实际交付文件。以后若标准 C 盘 SDK 可被上游找到，应交给上游脚本处理，避免再手工重复链接资源。

### 4.3 本机重建命令

上轮完整构建命令保存在本地 `target/sync-0.6.72-build.ps1`，不随 Git 分发。以下是在本机 D 盘 SDK 环境下重新准备并构建的等价步骤，建议在新的 PowerShell 窗口执行：

```powershell
Set-Location 'D:\Rust_Projects\xiaotang-daozai'
$ErrorActionPreference = 'Stop'
$env:CARGO_BUILD_JOBS = '2'

# 若已安装可用的 Python 3.12 x64，也可以将 pythonLocation 直接设为其目录。
uv python install 3.12 --install-dir target/sync-0.6.72-python
if ($LASTEXITCODE) { throw 'Python 准备失败' }
$env:pythonLocation = (Get-ChildItem target/sync-0.6.72-python -Directory |
    Where-Object Name -Like 'cpython-3.12*-windows-x86_64-none' |
    Select-Object -First 1).FullName
& ./vendor/halo-battery/build.ps1
if ($LASTEXITCODE) { throw 'Halo 构建失败' }
$env:DAOZAI_BUNDLED_HALO = Join-Path $PWD 'target/halo-battery/dist/daozai-halo.exe'

$resource = Join-Path $PWD 'target/sync-0.6.72.res'
& 'D:\Windows Kits\10\bin\10.0.26100.0\x64\rc.exe' /nologo /fo $resource app.rc
if ($LASTEXITCODE) { throw '资源编译失败' }
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$env:CARGO_ENCODED_RUSTFLAGS = @(
    '-C', 'target-feature=+crt-static',
    "--remap-path-prefix=$cargoHome=cargo", "--remap-path-prefix=$PWD=daozai",
    '-C', 'link-arg=/PDBALTPATH:%_PDB%', '-C', "link-arg=$resource"
) -join [char]0x1f
$trimPaths = @((Join-Path $PWD 'target'), $PWD.Path, $cargoHome, $env:USERPROFILE) |
    Select-Object -Unique
$trimFlags = $trimPaths | ForEach-Object { '"/d1trimfile:' + $_ + '"' }
$env:CL = (@($env:CL) + $trimFlags) -join ' '

cargo +stable-x86_64-pc-windows-msvc build --locked --release `
    --features sdk-js,sdk-material --bin daozai --bin daozai-codex-adapter `
    --target x86_64-pc-windows-msvc
if ($LASTEXITCODE) { throw 'Release 构建失败' }
```

若要执行原项目全量 Rust 测试，在同一构建环境中使用：

```powershell
cargo +stable-x86_64-pc-windows-msvc test --locked --all-targets `
    --features record,sdk-js,sdk-material --target x86_64-pc-windows-msvc `
    -- --test-threads=1
```

这会重新生成较大的 Debug / 测试产物。不要为了验证一次文档修改而重新跑完整编译或全量测试。

## 5. 验证结果与已知限制

本轮记录来自 2026-12-01 的本机检查，不等于所有硬件和所有上游功能已验收：

- Release 成功编译，带上游插件、材质与内置 Halo；版本、图标及隔离启动响应通过。
- 16 项悬停定向复测全部通过，包括底部停靠、自动极简模式、宽条原边缘悬停与动画中途不再产生输入的情况。
- 多刷新率形变及恢复低频、展开期间常驻点击、极简立即展开、OLED 暂停偏移和高频读回的 5 项定向检查通过。
- `FramePacer` 的 3 项单元测试通过。它们与其他测试分组有重叠，不应简单相加作为总数。
- 其余可执行程序、集成测试及示例测试合计 42 项通过、1 项跳过。
- 首轮库全量回归：1885 通过、150 跳过、3 失败。后续更新并通过了浏览器极简模式原本要求等待的旧测试预期；邮件失败项在独立临时数据目录单独复测通过，未修改上游邮件代码。
- 额度测试 `quota_ui::tests::kiro_pool_details_include_monthly_reset_and_overage_once` 仍失败：上游写死时间戳 `1796083200`，即 2026-12-01 00:00 UTC；测试执行时它已过去，原逻辑显示“等待刷新”，旧断言却要求“重置”。对应代码和测试均保持上游版本。
- 没有在更新该测试预期后重新跑一次整个库全量回归，不宣称全量测试全绿。没有实测高刷屏最终显示帧率或进行主观流畅度验收。

本地构建和验证日志位于 `target/sync-0.6.72-*.log`，汇总为 `target/sync-0.6.72-verification.txt`。它们不进 Git，清理整个 `target` 前如需历史证据应先备份。

## 6. target 为什么变大、如何清理

2026-12-01 清理前按文件逻辑大小统计，`target` 共 **27.009 GiB**（不是程序 EXE 的大小）：

| 目录 | 占用 | 说明 |
| --- | ---: | --- |
| `target/x86_64-pc-windows-msvc/debug` | 23.41 GiB | Debug、测试和依赖产物；其中 `deps` 约 12.68 GiB、`incremental` 约 9.55 GiB |
| `target/debug` | 0.74 GiB | 主机端构建脚本等 Debug 产物 |
| `target/x86_64-pc-windows-msvc/release` | 2.40 GiB | 已交付程序及 Release 依赖缓存 |
| `target/release` | 0.36 GiB | 主机端 Release 构建缓存 |
| 其余目录 | 约 0.1 GiB | Halo、构建 Python、日志及隔离试运行数据等 |

Cargo 通常复用相同配置的产物，不是每编译一次就复制一个完整项目。不过升级依赖、切换特性、Debug / Release、目标平台、编译器或 `RUSTFLAGS` 时会出现不同产物；旧版本依赖、符号和增量缓存可能继续留在磁盘。这次同时做了版本升级、新功能组合、Debug 测试和 Release 编译，因此占用明显增加。

本次使用 Cargo 原生命令清理上述两个 Debug 目录，实际释放 **24.149 GiB**，清理后 `target` 剩余约 **2.860 GiB**。已交付 Release 程序、Release 缓存、Halo、构建 Python 和验证日志均保留，程序 SHA256 与清理前一致。后续只运行程序不需要 Debug 目录；再次调试或测试时，Cargo 会重新生成它们，第一次会慢一些。

本机已经验证过的定向清理方式（先关闭构建及测试进程）：

```powershell
Set-Location 'D:\Rust_Projects\xiaotang-daozai'
cargo +stable-x86_64-pc-windows-msvc clean --profile dev --target x86_64-pc-windows-msvc
cargo +stable-x86_64-pc-windows-msvc clean --profile dev `
    --target-dir 'D:\Rust_Projects\xiaotang-daozai\target\x86_64-pc-windows-msvc'
```

本次 Cargo 版本的第一条命令只清掉根下 `target/debug`；第二条明确指定生成物根目录，清理其 `debug` 子目录。不要把它改成不带 profile 的全量 `cargo clean`：那会同时移除桌面快捷方式指向的 Release 程序，需要重新构建才能启动。

如确实需要彻底回收构建缓存，可以先另外备份交付文件，再做全量清理。本次没有改变上游 Cargo 的 debug / incremental 配置，也没有清理 `D:\Rust\.cargo` 的全局下载缓存。

## 7. 下次同步原作者时

1. 确认工作区状态，只保留自己当前要处理的改动，先建立本地回退分支。
2. 从 `upstream` 获取明确的版本标签，记录其真实提交；不要仅按本机可能过期的远程分支名判断版本。
3. 以新上游渲染流程为底重新衔接六个动画文件，尤其检查截图截止时间、交付帧是否重复等待、最后一帧是否提交、宽条轨迹和常驻入口点击。
4. 保留上游新增功能、依赖和构建特性；只对自己的动画差异及相关测试作调整。
5. 按需做定向回归与 Release 编译，核对快捷方式、版本、图标、SHA256；将未通过或未执行的检查如实记录。
6. 对照上游检查差异：`git diff <上游标签> HEAD --stat`，避免将旧版整文件覆盖到新版。
7. 核对远程后，只把当前 `main` 推送到自己的 `origin`。本机备份分支和未跟踪比较资料不一起推送。
