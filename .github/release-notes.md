> [!WARNING]
> **测试版**：MinIME 还处在早期测试阶段，可能存在大量问题，不建议作为唯一的输入法使用。
> **Beta**: MinIME is at an early testing stage and may have many problems.

## 本版更新（0.2.3）

- **小键盘（补充）**：在系统键盘设置里把小键盘小数点设成 `dotoss` / `commaoss` 等选项时，这个键会产生普通的句点或逗号，
  0.2.2 认不出来、仍会换成「。」「，」。现在也按物理按键识别小键盘，任何布局下都输出原字符。
- **引擎没准备好时不再「吞字」**：引擎服务没有运行时，之前打的字母会全部消失；现在字母照常输入，并在光标处提示原因。
  还没下载官方文件时会自动打开「MinIME 设置」的引导页。
- **反馈问题更方便**：「MinIME 设置 → 关于 → 反馈问题 → 复制诊断信息」一键复制版本、系统、键盘布局、服务状态和最近的日志
  （已去掉用户名、主机名和设备标识），粘贴到 [Issue](https://github.com/viewv/minime/issues/new/choose) 里。
- 安装后的提示改为引导到「MinIME 设置」下载官方文件。

## 下载

| 发行版 | 文件 | 安装 |
|---|---|---|
| Arch Linux | `minime-git-*.pkg.tar.zst` | `sudo pacman -U minime-git-*.pkg.tar.zst` |
| Debian 13 | `minime_*debian13_amd64.deb` | `sudo apt install ./minime_*debian13_amd64.deb` |
| Ubuntu 26.10 | `minime_*ubuntu26.10_amd64.deb` | `sudo apt install ./minime_*ubuntu26.10_amd64.deb` |
| Fedora 44 | `minime-*.fc44.x86_64.rpm` | `sudo dnf install ./minime-*.fc44.x86_64.rpm` |

软件包只包含 MinIME 自己的程序，只支持 x86-64。`SHA256SUMS` 是各文件的校验值。

## 安装之后

1. **把 fcitx5 设为输入法**：KDE Plasma 在「系统设置 → 键盘 → 虚拟键盘」选 Fcitx 5；
   其他桌面：Debian / Ubuntu 运行 `im-config -n fcitx5`，Fedora 安装 `fcitx5-autostart`。然后注销重新登录。
2. **以普通用户身份运行**（不要加 sudo）：

   ```bash
   minime-fetch
   ```

   它从腾讯官方下载引擎、词库和整句模型（整句模型的服务器较慢，可能要几分钟），启动引擎服务，并把 MinIME 加进 fcitx5 的输入法列表。
3. 按 **Ctrl+Space** 切换到 MinIME 开始打字。

离线语音、跨设备、常见问题见 [README](https://github.com/viewv/minime#安装)。遇到问题欢迎提交 Issue。
