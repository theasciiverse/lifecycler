"""Checks Lifecycler on any system, for the smoke workflow: food by key and by
mouse, day and night, mute, the line of keys, another window size, 256 colors,
the ways to leave, and the plain line where there is nothing to draw with.
Fails when something is not what it should be. No sound unless CHECK_SOUND is
set; Lifecycler writes no files.

    python play-check.py PATH/TO/lifecycler [--need-picture]
    (pip install pyte ptyprocess; on Windows pyte pywinpty)
"""
import os
import re
import signal
import subprocess
import sys
import tempfile
import threading
import time

import pyte

WINDOWS = sys.platform == "win32"
sys.stdout.reconfigure(line_buffering=True)
program = os.path.abspath(sys.argv[1])
need_picture = "--need-picture" in sys.argv
home = tempfile.mkdtemp()
base = {k: v for k, v in os.environ.items()
        if not k.startswith(("VTE_", "TERM_PROGRAM", "KITTY_", "GHOSTTY_", "WT_", "TMUX", "NO_COLOR"))}
base.update(HOME=home, TERM="xterm-256color", COLORTERM="truecolor", LANG="C.UTF-8", LOG_LEVEL="debug")
if "CHECK_SOUND" not in os.environ:
    base["LIFECYCLER_NO_SOUND"] = "1"
BLOCKS = set("▘▝▀▖▌▞▛▗▚▐▜▄▙▟")
NOTHING = "found nothing to draw with"


class Tank:
    count = 0

    def __init__(self, cols=100, rows=30, **settings):
        Tank.count += 1
        self.log = os.path.join(home, f"{Tank.count}.log")
        self.screen = pyte.Screen(cols, rows)
        self.stream = pyte.Stream(self.screen)
        self.rest, self.raw = "", ""
        self.keys_came = False  # pyte can fall behind by more than the line's eight seconds
        self.lock = threading.Lock()
        run = {k: v for k, v in dict(base, **settings).items() if v is not None}
        if WINDOWS:
            from winpty import PtyProcess
            script = os.path.join(home, f"{Tank.count}.cmd")
            with open(script, "w") as file:
                file.write(f"@{subprocess.list2cmdline([program])} 2>\"{self.log}\"\n@exit %errorlevel%\n")
            self.pty = PtyProcess.spawn(["cmd.exe", "/c", script], dimensions=(rows, cols), env=run)
        else:
            from ptyprocess import PtyProcessUnicode
            self.pty = PtyProcessUnicode.spawn(
                ["/bin/sh", "-c", 'exec "$1" 2>"$2"', "sh", program, self.log],
                dimensions=(rows, cols), env=run)
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        while True:
            try:
                text = self.pty.read(65536)
            except Exception:
                return
            for query, answer in (("\x1b[6n", "\x1b[1;1R"), ("\x1b[c", "\x1b[?62;22c")):
                if query in text:
                    self.pty.write(answer)
            self.raw = (self.raw + text)[-400000:]
            self.keys_came = self.keys_came or "q: quit" in self.raw[-len(text) - 200:]
            text = self.rest + text
            cut = text.rfind("\x1b")
            self.rest = ""
            if cut >= 0 and not re.match(r"\x1b(\[[0-9;:<>?=$ ]*[a-zA-Z~]|[^\[_\]P])", text[cut:]):
                text, self.rest = text[:cut], text[cut:]
            with self.lock:
                self.stream.feed(re.sub(r"\x1b\[([<>?=][0-9;]*u|\?[0-9;]*\$p|>[0-9;]*q)", "", text))

    def text(self):
        with self.lock:
            return "\n".join(self.screen.display)

    def logged(self):
        with open(self.log, encoding="utf-8", errors="replace") as file:
            return file.read()

    def light(self):
        """Mean brightness of the cells' backgrounds."""
        with self.lock:
            values = [sum(bytes.fromhex(cell.bg)) for row in range(self.screen.lines)
                      for cell in self.screen.buffer[row].values() if re.fullmatch("[0-9a-f]{6}", cell.bg)]
        return sum(values) / max(1, len(values))

    def fail(self, what):
        print(self.text())
        lines = self.logged().splitlines(True)
        print("".join(lines if len(lines) < 40 else lines[:20] + ["...\n"] + lines[-20:]))
        sys.exit(f"FAILED   {what}")

    def wait(self, what, seen, seconds=60):
        end = time.time() + seconds
        while time.time() < end:
            if seen():
                print(f"ok       {what}")
                return
            time.sleep(0.1)
        self.fail(what)

    def key(self, text):
        self.pty.write(text)

    def picture(self):
        return sum(c in BLOCKS for c in self.text()) > 250

    def leaves(self, how, code=0):
        end = time.time() + 30
        while self.pty.isalive():
            if time.time() > end:
                self.fail(f"it does not leave: {how}")
            time.sleep(0.1)
        if code is not None and self.pty.exitstatus != code:
            self.fail(f"{how}: exit status {self.pty.exitstatus}, not {code}")
        print(f"ok       {how}")


print("--- without a terminal, and with nothing to draw with")
out = subprocess.run([program], stdin=subprocess.DEVNULL, capture_output=True, text=True)
assert out.returncode == 1 and len(out.stderr.splitlines()) == 1 and "terminal" in out.stderr, out
print("ok       one line:", out.stderr.strip())
tank = Tank(80, 24, LIFECYCLER_RENDERER="none")
tank.wait("the line that says why", lambda: "nothing to draw with" in " ".join(tank.text().split()))
tank.key("x")
tank.leaves("any key leaves", 1)
if NOTHING not in tank.logged():
    tank.fail("the line is not on the error output")

print("--- the aquarium, 100x30")
tank = Tank()
tank.wait("something on the screen",
          lambda: tank.picture() or "nothing to draw with" in " ".join(tank.text().split()), 120)
if not tank.picture():
    if need_picture:
        tank.fail("no picture")
    tank.key("x")
    tank.leaves("no renderer on this machine: the line, and out", 1)
    print("all right, without a picture")
    sys.exit()
print("        ", re.search(r"drawing with .*", tank.logged())[0][:150])
tank.wait("the line of keys", lambda: tank.keys_came or "q: quit" in tank.text())
tank.wait("the tank is lit", lambda: tank.light() > 150)
tank.key("f")
tank.wait("food by key", lambda: re.search(r"pellets [1-9]", tank.logged()))
if not WINDOWS:
    tank.key("\x1b[<0;51;8M\x1b[<0;51;8m")
    tank.wait("food by mouse", lambda: re.search(r"click 50 7 at", tank.logged()))
day = tank.light()
tank.key(" ")
tank.wait("night", lambda: tank.light() < day * 0.7)
tank.key(" ")
tank.wait("day", lambda: tank.light() > day * 0.9)
tank.key("m")
tank.wait("muted", lambda: " muted " in tank.text())
tank.key("m")
tank.wait("not muted", lambda: " muted " not in tank.text())
tank.wait("the line of keys goes away", lambda: "q: quit" not in tank.text())
tank.key("h")
tank.wait("and comes back", lambda: "q: quit" in tank.text())
if not WINDOWS:
    for cols, rows in ((60, 20), (24, 30), (1, 1), (140, 45)):
        with tank.lock:
            tank.screen.resize(rows, cols)
            tank.screen.reset()
        tank.pty.setwinsize(rows, cols)
        want = cols * rows / 20
        tank.wait(f"{cols}x{rows}", lambda: sum(c in BLOCKS for c in tank.text()) >= want
                  or cols == 1 and tank.pty.isalive())
        time.sleep(0.5)
rates = re.findall(r"tank: (\d+) pictures/s", tank.logged())
print("         pictures a second:", " ".join(rates))
tank.key("q")
tank.leaves("q leaves")
if not WINDOWS and not ("\x1b[?1049l" in tank.raw and "\x1b[?25h" in tank.raw and "\x1b[?1000l" in tank.raw):
    tank.fail("the terminal is not given back")

print("--- 80x24, 256 colors")
tank = Tank(80, 24, COLORTERM=None if not WINDOWS else "256")
tank.wait("the picture", tank.picture, 120)
time.sleep(1)
if not WINDOWS and re.search(r"[34]8;2;", tank.raw):
    tank.fail("24-bit colors where the terminal has 256")
tank.key("\x03")
tank.leaves("Ctrl+C leaves")

if not WINDOWS:
    for name in ("SIGTERM", "SIGHUP"):
        tank = Tank(80, 24)
        tank.wait("the picture", tank.picture, 120)
        os.kill(tank.pty.pid, getattr(signal, name))
        tank.leaves(f"{name} ends it")
        if "\x1b[?1049l" not in tank.raw:
            tank.fail("the terminal is not given back")
    # The terminal's window is closed: nothing may stay behind. The signal comes a
    # moment later, when crossterm already reads the closed terminal for ever.
    import fcntl, pty, struct, termios
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))
    tank = subprocess.Popen(
        [program], stdin=slave, stdout=slave, stderr=subprocess.DEVNULL, env=base, start_new_session=True)
    os.close(slave)
    seen, end = b"", time.time() + 120
    while seen.count("▀".encode()) < 500 and time.time() < end:
        seen += os.read(master, 65536)
    end = time.time() + 4
    while time.time() < end:
        os.read(master, 65536)
    os.close(master)
    time.sleep(1)
    tank.send_signal(signal.SIGHUP)
    try:
        print("ok       closing the terminal ends it, exit code", tank.wait(10))
    except subprocess.TimeoutExpired:
        tank.kill()
        sys.exit("FAILED   closing the terminal ends it")
print("all right")
