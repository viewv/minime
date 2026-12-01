#!/usr/bin/env python3
"""fcitx_key_test.py — 不用真键盘、不用切窗口，通过 fcitx5 的 D-Bus 输入法接口测 MinIME 插件的按键处理。

和 Qt / GTK 程序一样向 fcitx5 申请一个自己的输入上下文（org.fcitx.Fcitx.InputMethod1.CreateInputContext），
切到 MinIME，发按键（keysym），记下：
  - 插件有没有接管这个键（ProcessKeyEvent 返回 true）；没接管时程序会收到原来的键；
  - 上屏的文字（CommitString 信号）。
测的是**已经装好、fcitx5 已经加载**的插件。不影响你正在用的输入框。

用法:
  scripts/fcitx_key_test.py                 跑内置用例（小键盘、标点）
  scripts/fcitx_key_test.py nihao KP_Decimal 自己给一串键：字母/数字按字面，其余是 keysym 名（KP_1、period、space…）
"""
import sys
import time

import dbus
import dbus.mainloop.glib
from gi.repository import GLib

KEYSYM = {
    "space": 0x20, "period": 0x2E, "comma": 0x2C, "slash": 0x2F, "Return": 0xFF0D, "Escape": 0xFF1B,
    "BackSpace": 0xFF08, "KP_Enter": 0xFF8D, "KP_Decimal": 0xFFAE, "KP_Add": 0xFFAB, "KP_Subtract": 0xFFAD,
    "KP_Multiply": 0xFFAA, "KP_Divide": 0xFFAF, **{f"KP_{i}": 0xFFB0 + i for i in range(10)},
}


def keysym(tok):
    if tok in KEYSYM:
        return KEYSYM[tok]
    if len(tok) == 1:
        return ord(tok)
    raise SystemExit(f"不认识的键：{tok}")


class Tester:
    def __init__(self):
        dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
        self.bus = dbus.SessionBus()
        im = self.bus.get_object("org.fcitx.Fcitx5", "/org/freedesktop/portal/inputmethod")
        path, _ = dbus.Interface(im, "org.fcitx.Fcitx.InputMethod1").CreateInputContext(
            [("program", "minime-keytest"), ("display", "")])
        obj = self.bus.get_object("org.fcitx.Fcitx5", path)
        self.ic = dbus.Interface(obj, "org.fcitx.Fcitx.InputContext1")
        self.commits = []
        self.bus.add_signal_receiver(lambda s: self.commits.append(str(s)), "CommitString",
                                     "org.fcitx.Fcitx.InputContext1", path=path)
        self.ic.SetCapability(dbus.UInt64(0))
        self.ic.FocusIn()
        ctl = dbus.Interface(self.bus.get_object("org.fcitx.Fcitx5", "/controller"), "org.fcitx.Fcitx.Controller1")
        ctl.SetCurrentIM("minime")           # 只作用于当前焦点上下文（就是刚建的这个）
        self.pump(0.3)

    def pump(self, secs):
        ctx = GLib.MainContext.default()
        end = time.time() + secs
        while time.time() < end:
            ctx.iteration(False)
            time.sleep(0.01)

    def key(self, tok):
        k = keysym(tok)
        handled = bool(self.ic.ProcessKeyEvent(dbus.UInt32(k), dbus.UInt32(0), dbus.UInt32(0), False, dbus.UInt32(0)))
        self.ic.ProcessKeyEvent(dbus.UInt32(k), dbus.UInt32(0), dbus.UInt32(0), True, dbus.UInt32(0))
        self.pump(0.25)
        return handled

    def run(self, toks):
        """返回 (每个键是否被接管, 上屏的文字)；没被接管的可打印键算作程序收到原字符"""
        self.commits.clear()
        out, handled = [], []
        for t in toks:
            h = self.key(t)
            self.pump(0.15)
            handled.append(h)
            out.extend(self.commits)
            self.commits.clear()
            if not h:
                k = keysym(t)
                ch = chr(k) if k < 0x7F else {0xFFAE: ".", 0xFFAB: "+", 0xFFAD: "-", 0xFFAA: "*", 0xFFAF: "/",
                                              **{0xFFB0 + i: str(i) for i in range(10)}}.get(k, "")
                out.append(ch)
        self.key("Escape")
        return handled, "".join(out)

    def close(self):
        self.ic.FocusOut()
        self.ic.DestroyIC()


CASES = [
    # (按键, 期望屏幕上出现的文字, 说明)
    (["KP_Decimal"], ".", "没在打拼音：小键盘 . 出半角 ."),
    (["period"], "。", "没在打拼音：主键盘 . 出中文句号（中文标点模式）"),
    (["KP_1", "KP_2", "KP_Decimal", "KP_5"], "12.5", "小键盘输入小数"),
    (["KP_Divide", "KP_Add"], "/+", "小键盘 / + 不换成中文标点"),
    (["n", "i", "h", "a", "o", "KP_Decimal"], "你好.", "打拼音时按小键盘 .：上屏首选，后面跟 ."),
    (["n", "i", "h", "a", "o", "KP_1"], "你好", "打拼音时按小键盘 1：和主键盘 1 一样选第一个"),
]


def main():
    t = Tester()
    try:
        if len(sys.argv) > 1:
            h, out = t.run(sys.argv[1:])
            print(f"接管 {h}\n屏幕上：{out!r}")
            return 0
        bad = 0
        for toks, want, what in CASES:
            _, got = t.run(toks)
            ok = got == want
            bad += not ok
            print(f"{'✓' if ok else '✗'} {what}：{' '.join(toks)} → {got!r}" + ("" if ok else f"（应为 {want!r}）"))
        print("全部通过" if not bad else f"{bad} 项不对")
        return 1 if bad else 0
    finally:
        t.close()


if __name__ == "__main__":
    sys.exit(main())
