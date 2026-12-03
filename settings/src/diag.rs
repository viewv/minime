//! 诊断信息：用户反馈问题时一键复制，贴到 Issue 里。
//! 只收集排查需要的：版本、系统、键盘布局、官方文件和服务状态、主要设置、最近的服务日志。
//! 去掉个人信息：家目录和用户名换成 ~ / <user>，主机名换成 <host>，设备标识（UIN）和长数字 ID 打码，
//! 不带设备名、关联的手机、剪贴板和常用语内容。

use std::process::Command;

use crate::fetch;

fn run(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn os_name() -> String {
    std::fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|t| {
            t.lines()
                .find_map(|l| l.strip_prefix("PRETTY_NAME=").map(|v| v.trim_matches('"').to_string()))
        })
        .unwrap_or_else(|| "未知".into())
}

/// 键盘布局：fcitx5 的分组布局 + 桌面的 XKB 设置（KDE kxkbrc / GNOME gsettings / X11 setxkbmap）
fn keyboard() -> Vec<String> {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut out = Vec::new();
    if let Ok(t) = std::fs::read_to_string(format!("{home}/.config/fcitx5/profile")) {
        if let Some(l) = t.lines().find(|l| l.starts_with("Default Layout=")) {
            out.push(format!("fcitx5 分组布局：{}", l.trim_start_matches("Default Layout=")));
        }
    }
    if let Ok(t) = std::fs::read_to_string(format!("{home}/.config/kxkbrc")) {
        for key in ["LayoutList=", "VariantList=", "Options="] {
            if let Some(l) = t.lines().find(|l| l.starts_with(key)) {
                out.push(format!("KDE {l}"));
            }
        }
    }
    let g = run("gsettings", &["get", "org.gnome.desktop.input-sources", "xkb-options"]);
    if !g.is_empty() {
        out.push(format!("GNOME xkb-options：{g}"));
    }
    let x = run("setxkbmap", &["-query"]);
    for l in x.lines().filter(|l| l.starts_with("layout") || l.starts_with("variant") || l.starts_with("options")) {
        out.push(format!("X11 {}", l.split_whitespace().collect::<Vec<_>>().join(" ")));
    }
    out
}

/// minime.conf 里和输入行为有关的设置（不带 [Network] 的设备名等）
fn settings_conf() -> Vec<String> {
    let home = std::env::var("HOME").unwrap_or_default();
    let cfg = std::env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| format!("{home}/.config"));
    let Ok(t) = std::fs::read_to_string(format!("{cfg}/fcitx5/conf/minime.conf")) else {
        return vec!["（没有 minime.conf，全部默认）".into()];
    };
    let mut section = String::new();
    let mut out = Vec::new();
    for l in t.lines() {
        let l = l.trim();
        if l.starts_with('[') {
            section = l.to_string();
            continue;
        }
        if l.is_empty() || l.starts_with('#') || section == "[Network]" || l.contains("Name") {
            continue;
        }
        out.push(if section.is_empty() { l.to_string() } else { format!("{section} {l}") });
    }
    out
}

fn journal(unit: &str, n: &str) -> String {
    run("journalctl", &["--user", "-u", unit, "-n", n, "--no-pager", "-o", "short-iso"])
}

/// 去掉个人信息
fn scrub(s: &str) -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    let user = std::env::var("USER").unwrap_or_default();
    let host = std::fs::read_to_string("/etc/hostname").unwrap_or_default().trim().to_string();
    let mut t = s.to_string();
    if !home.is_empty() {
        t = t.replace(&home, "~");
    }
    if host.len() >= 2 {
        t = t.replace(&host, "<host>");
    }
    if user.len() >= 2 {
        t = t.replace(&user, "<user>");
    }
    // 7 位以上的数字（UIN、同步组号、设备 ID 等）打码；时间戳、进程号都比这短
    let mut out = String::with_capacity(t.len());
    let mut digits = String::new();
    for c in t.chars().chain(std::iter::once('\0')) {
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }
        if digits.len() >= 7 {
            out.push_str("<id>");
        } else {
            out.push_str(&digits);
        }
        digits.clear();
        if c != '\0' {
            out.push(c);
        }
    }
    out
}

pub fn collect(services: &[(&str, String)]) -> String {
    let mut s = String::new();
    let mut line = |k: &str, v: String| s.push_str(&format!("- {k}：{v}\n"));
    line("MinIME", env!("CARGO_PKG_VERSION").into());
    line("系统", os_name());
    line("内核", run("uname", &["-r"]));
    line(
        "桌面",
        format!(
            "{} / {}",
            std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
            std::env::var("XDG_SESSION_TYPE").unwrap_or_default()
        ),
    );
    line("fcitx5", run("fcitx5", &["--version"]));
    let mut s = s;
    s.push_str("\n键盘布局：\n");
    for k in keyboard() {
        s.push_str(&format!("- {k}\n"));
    }
    s.push_str("\n官方文件：\n");
    for (id, name, ..) in fetch::ITEMS.iter() {
        let (ok, other) = fetch::ready(id);
        let st = match (ok, other) {
            (true, Some(d)) => format!("就绪（{}）", d.display()),
            (true, None) => "已下载".into(),
            _ => "未下载".into(),
        };
        s.push_str(&format!("- {name}：{st}\n"));
    }
    s.push_str("\n服务：\n");
    for (name, st) in services {
        s.push_str(&format!("- {name}：{st}\n"));
    }
    s.push_str("\n设置（minime.conf）：\n");
    for l in settings_conf() {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n<details><summary>最近的服务日志</summary>\n\n```\n");
    s.push_str("== minime-engined\n");
    s.push_str(&journal("minime-engined.service", "40"));
    s.push_str("\n== minime-netd\n");
    s.push_str(&journal("minime-netd.service", "20"));
    s.push_str("\n== minime-asrd\n");
    s.push_str(&journal("minime-asrd.service", "10"));
    s.push_str("\n```\n</details>\n");
    format!("### MinIME 诊断信息\n\n{}", scrub(&s))
}
