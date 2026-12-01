> [!WARNING]
> **FreeBSD 实验版**：本发布来自 `exp/bsd` 实验分支，仅支持 **FreeBSD / GhostBSD amd64（x86-64）**，
> 目前处于早期实验阶段，可能存在未发现的问题，不建议作为唯一的输入法使用。
>
> **Experimental FreeBSD Build**: This pre-release is built from the `exp/bsd` branch for **FreeBSD / GhostBSD amd64 (x86-64)** only.

## 本版说明（0.2.2-bsd.1）

同步主线 MinIME 0.2.2 更新：

- **小键盘按键处理修复**：中文标点模式下小键盘按键（含 XKB `kpdl` 映射下产生普通 `period` / `comma` 的物理小键盘键）不再转换成中文标点；组合中小键盘数字键 `1`–`9` 正常选词，其余小键盘符号先上屏当前候选再跟原字符。
- **代码清理**：移除已冻结的旧 Wine 桥接残余代码与脚本。
- **FreeBSD amd64 实验适配**：包含原生 PE 装载器与 Win32 兼容层、`minime-engined`（含整句模型 CPU AVX2 与 Vulkan 动态加载）、`fcitx5-minime` 插件、`minime-netd`（云输入与同步）与 `minime-asrd`（离线语音，支持 SoX `rec` OSS 录音回退）。

### 已知限制

- 暂不包含图形设置程序 `minime-settings`（上游 GPUI 在 FreeBSD 上暂无法编译），请使用 `fcitx5-configtool` 或直接编辑 `~/.config/fcitx5/conf/minime.conf`。
- 无 systemd 服务管理与 socket 激活，需要通过 `~/.config/autostart/` 或会话脚本启动后台服务（`minime-asrd` 使用常驻模式 `minime-asrd daemon`）。
- 跨设备剪贴板同步在 X11 下不可用（依赖 Wayland `wl-clipboard`）；其余联网功能不受影响。
- Vulkan 后端尚未在 FreeBSD 实机验证；没有 Vulkan 驱动时引擎会自动回退到 CPU 后端（要求 CPU 支持 AVX2 / FMA / F16C）。

## 下载

| 目标系统 | 原生 `.pkg`（推荐） | 通用压缩包 `.tar.xz` |
|---|---|---|
| FreeBSD 14 / GhostBSD (amd64) | `minime-0.2.2_freebsd14_amd64.pkg` | `minime-0.2.2_freebsd14_amd64.tar.xz` |
| FreeBSD 15 (amd64) | `minime-0.2.2_freebsd15_amd64.pkg` | `minime-0.2.2_freebsd15_amd64.tar.xz` |

软件包只包含 MinIME 自己的程序，只支持 amd64。`SHA256SUMS` 是各文件的校验值。

## 安装与使用

1. **安装软件包与建议的桌面依赖**：

   ```sh
   # 安装 MinIME（FreeBSD 14 / GhostBSD 示例；FreeBSD 15 请换用 freebsd15 包）
   sudo pkg install ./minime-0.2.2_freebsd14_amd64.pkg
   # 如果因 GhostBSD / 仓库 ABI 差异不方便用 pkg，也可以先装依赖再直接解压：
   # sudo pkg install fcitx5 python3 7-zip curl
   # sudo tar -C / -xf minime-0.2.2_freebsd14_amd64.tar.xz

   # 建议安装的界面、输入模块和中文字体
   sudo pkg install fcitx5-configtool fcitx5-gtk3 noto-sans-sc noto-emoji
   fc-cache -fv
   ```

2. **以普通用户身份下载官方文件**（不要加 sudo）：

   ```sh
   minime-fetch --no-setup
   ```

3. **配置环境变量、开机自启与添加输入法**：
   在 `~/.xprofile` 中设置 `GTK_IM_MODULE=fcitx`、`QT_IM_MODULE=fcitx`、`XMODIFIERS=@im=fcitx`，在 `~/.config/autostart/` 中自启 `fcitx5` 与 `minime-engined`，注销重登录后用 `fcitx5-configtool` 添加 `MinIME`。

完整步骤、云输入开启方法和常见问题见 [FreeBSD / GhostBSD 使用文档](https://github.com/viewv/minime/blob/exp/bsd/docs/bsd.md)。
