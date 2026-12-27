# power-guard（电源管家）

一个轻量级、**零第三方 crate 依赖**的 Windows 电源管理工具，使用 Rust + 原生 Win32 API 编写，支持防休眠 / 防关机守护、直接接管 Windows 电源方案时间（息屏 / 睡眠 / 休眠）、空闲自动关机、一键彻底息屏联动静音以及定时关机。

---

## 功能特性

- **禁止休眠 / 睡眠（默认开启，含策略冲突提示）**
  - 同时启用 `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED)` 与系统电源请求 `PowerCreateRequest / PowerSetRequest`，确保后台下载、编译、跑任务期间不断网不休眠。
  - 系统从挂起唤醒后自动重新声明电源请求。
  - 与当前 Windows 电源方案的自动睡眠 / 自动休眠时间存在冲突时，会在主界面状态栏、二级设置窗口及手动切换开关时给出明确冲突提示。
- **禁止关机 / 重启（默认开启，含冲突保护）**
  - 通过 `ShutdownBlockReasonCreate` 与 `WM_QUERYENDSESSION` 拦截系统关机 / 重启请求并提示原因。
  - 开启期间会同步暂停空闲自动关机并在界面提示冲突，防止后台任务被意外打断。
- **立即关闭屏幕（支持彻底断背光）+ 关屏自动静音**
  - 点击后延迟约 1.2 秒执行，留出松开鼠标 / 键盘的时间。
  - 优先临时修改当前电源方案显示器关闭超时为 1 秒，走系统原生空闲息屏管线以切断背光（D3）；4.5 秒内未检测到 `GUID_CONSOLE_DISPLAY_STATE` 断电则自动还原并回退至 `WM_SYSCOMMAND (SC_MONITORPOWER)`。
  - 通过原生 Core Audio COM 接口（`IMMDeviceEnumerator` / `IAudioEndpointVolume`）在息屏前自动静音，亮屏后按记录设备 ID 自动恢复声音（设备未就绪时每秒重试，最多 20 次）。
- **二级窗口：电源与休眠时间设置（持久修改）**
  - 可通过主窗口**顶部菜单栏**（`电源与休眠`）、主界面按钮（`电源与休眠时间...`）或托盘菜单打开独立二级窗口。
  - 直接读写当前活动 Windows 电源方案的**接通电源（AC）**与**使用电池（DC）**超时（单位：分钟，`0` 表示从不）：
    - 关闭显示器（息屏）
    - 系统自动睡眠
    - 系统自动休眠
  - 内置**空闲自动关机**：通过 `GetLastInputInfo` 监测键盘鼠标无操作时长，配置持久化保存在当前用户注册表 `HKCU\Software\PowerGuard`，支持唤醒 / 启动基线防误关保护。
  - 保存时若新设定的睡眠 / 休眠或空闲关机与主界面「禁止休眠 / 禁止关机」冲突，会弹窗提示并允许一键关闭对应拦截开关。
- **二级窗口：定时关机设置**
  - 可通过主窗口**顶部菜单栏**（`定时关机`）、主界面按钮（`定时关机...`）或托盘菜单打开独立二级窗口。
  - 支持**倒计时模式**（最长 720 小时 / 30 天）与**指定时刻模式**（24 小时制 `HH:MM`，早于当前时间自动顺延明天）。
  - 关闭二级窗口后定时任务仍在后台运行，主界面状态栏与托盘提示实时同步剩余时间；过期超过 5 分钟自动取消以防唤醒后误关机。
- **系统托盘、单实例、高 DPI 与轻量图标**
  - 最小化自动隐藏到系统托盘；左键还原主窗口，右键提供**扁平快捷菜单**（开关守护、一键息屏、打开两个二级设置窗口、取消定时关机、退出）。
  - 监听 `TaskbarCreated`，资源管理器重启后自动重建托盘图标；单实例互斥量防多开。
  - DPI 感知缩放；编译期由 `build.rs` 使用 SDF 抗锯齿渲染轻量多尺寸电源徽章图标（16 / 24 / 32 / 48）并嵌入 EXE。

---

## 目录结构

```text
keep-awake/
├── .github/
│   └── workflows/
│       └── build.yml      # GitHub Actions 云编译配置（生成 Windows EXE Artifact）
├── src/
│   ├── main.rs            # 程序入口、主窗口、状态汇总与清理逻辑
│   ├── win32.rs           # Win32 FFI 声明、结构体、GUID 与通用窗口/时间辅助函数
│   ├── state.rs           # 全局原子状态、控件/菜单/定时器 ID 与共享缓存
│   ├── power.rs           # Windows 电源方案读写、防休眠/防关机、息屏与空闲自动关机
│   ├── power_dlg.rs       # 二级窗口：电源与休眠时间设置及冲突提示
│   ├── schedule.rs        # 二级窗口：定时关机设置与后台倒计时逻辑
│   ├── audio.rs           # Core Audio COM 息屏静音与亮屏自动恢复
│   └── tray.rs            # 顶部菜单栏、系统托盘图标与扁平右键菜单
├── build.rs               # 编译期生成轻量电源徽章多尺寸 app.ico（16/24/32/48）并通过 rc.exe 链接为资源
├── Cargo.toml             # 包配置（power-guard）及 release 体积优化（opt-level = "z", lto, strip）
└── README.md
```

---

## 技术实现概要

- **纯原生 Win32 FFI**：`Cargo.toml` 无任何外部 crate 依赖，仅链接系统库 `kernel32`、`user32`、`gdi32`、`shell32`、`ole32`、`advapi32`、`powrprof`。
- **窗口结构**：
  - 主窗口（基准 `420 x 392`，含原生顶部菜单栏 `电源与休眠` / `定时关机` / `窗口`）
  - 二级窗口 1：`电源与休眠时间设置`（基准 `456 x 330`）
  - 二级窗口 2：`定时关机设置`（基准 `404 x 190`）
- **定时器管理（统一挂载于主窗口）**：
  - `TIMER_SCREEN_OFF (1)`：关屏延迟触发
  - `TIMER_SHUTDOWN_TICK (2)`：定时关机每秒刷新与触发检测
  - `TIMER_UNMUTE_RETRY (3)`：亮屏恢复声音设备重试
  - `TIMER_SCREEN_OFF_VERIFY (4)`：背光熄灭校验与兜底切换
  - `TIMER_IDLE_CHECK (5)`：空闲自动关机每秒检测

---

## 构建方式

### 1. GitHub Actions 云编译（推荐）

仓库已内置 [`.github/workflows/build.yml`](.github/workflows/build.yml)：
- 推送到 `main` / `master` 分支，或在 GitHub Actions 页面手动点击 **Run workflow** 触发构建。
- 在 `windows-latest` 环境编译 `x86_64-pc-windows-msvc` Release 版本，构建完成后在 Artifacts 中下载 `power-guard-windows-exe`（`power-guard.exe`，保留 30 天）。

### 2. 本地编译（需 Rust + Windows SDK）

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

生成的可执行文件位于：

```text
target\x86_64-pc-windows-msvc\release\power-guard.exe
```

> 注意：`build.rs` 依赖 Windows SDK 提供的 `rc.exe` 编译图标资源；未安装本地工具链时可直接使用 GitHub Actions 云编译。
