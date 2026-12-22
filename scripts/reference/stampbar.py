"""The booth's stamp bar on desktop, milestone 4f (docs/milestone-4.md,
"4f"): play.day.booth.StampBar with its two stamps (Stamp) and the pieces of
the bar (BarPiecesEnt). Used by boothscreen.py. Places are in booth
coordinates (the booth is at y 103 on the screen) unless said otherwise.

Left out: the reason stamp and its button (later days), what the ink does to
a page (no paper that takes ink before milestone 5; `inks` lists where each
ink would land), vibration (phones).
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from PIL import Image  # noqa: E402
from stater import Interp, Stater  # noqa: E402

BOOTH_Y = 103
BAR_X, BAR_Y = 570.0, 24.0       # Layout.stampBar
SHOWN = 10.0                     # how much of the closed bar shows
EDGE_GRACE = 10.0                # Layout.stampBarEdgeGrace
SCREEN_W = 570.0
UP_Y, DOWN_Y = -19.0, -4.0       # the stamp in the bar
FOOT_Y = 20.0                    # its foot in the stamp
HANDLE_DOWN = 10.0
PRESSED = 1.0                    # seconds it stays down


def inside(r, x, y):
    return r[0] <= x < r[0] + r[2] and r[1] <= y < r[1] + r[3]


class Moved:
    """An object whose properties a state moves."""


class Stamp:
    def __init__(self, assets, name, x, play, apply_ink):
        size = lambda f: Image.open(os.path.join(assets, f)).size
        self.name, self.x = name, x
        self.foot_picture = "StampBot%s.png" % name
        self.foot, self.handle_size = size(self.foot_picture), size("StampTop.png")
        self.ink = size("Ink%s.png" % name)
        self.handle_x = float(math.floor((self.foot[0] - self.handle_size[0]) * 0.5))
        # Where the ink lands: in the stamp across, in the bar down.
        self.ink_x = 2.0
        self.ink_y = self.foot[1] + DOWN_Y + FOOT_Y - self.ink[1] - 2.0
        self.at, self.handle = Moved(), Moved()
        self.at.y = self.handle.y = 0.0
        self.stater = Stater()
        up = self.stater.add("up")
        up.interp_duration = 0.2
        up.targets = [(self.handle, {"y": Interp("LINEAR", 0.0).seg(0.0, 0.5)}),
                      (self.at, {"y": Interp("LINEAR", UP_Y).seg(0.5, 1.0)})]
        up.funcs = [[("AT_INTERP", 0.2), lambda: play("stamp-up"), False]]
        down = self.stater.add("down")
        down.interp_duration, down.duration, down.after = 0.1, PRESSED, "up"
        down.targets = [(self.handle, {"y": Interp("LINEAR", HANDLE_DOWN).seg(0.5, 1.0)}),
                        (self.at, {"y": Interp("LINEAR", DOWN_Y).seg(0.0, 0.5)})]
        down.funcs = [[("AT_INTERP", 0.1), lambda: play("stamp-down"), False],
                      [("AT_INTERP", 0.6), lambda: apply_ink(self), False]]
        self.stater.go("up", True)

    def react(self, inp, bar_x):
        x, y = bar_x + self.x, BOOTH_Y + BAR_Y + self.at.y
        p = inp.pointer_over(self, (x, y, float(self.foot[0]), self.foot[1] + FOOT_Y))
        if p is None:
            return
        lx, ly = p.world[0] - x, p.world[1] - y
        if not (inside((self.handle_x, self.handle.y) + self.handle_size, lx, ly)
                or inside((0.0, FOOT_Y) + self.foot, lx, ly)):
            return
        p.set_cursor("HAND")
        if p.just_down:
            p.capture(self)
            if self.stater.cur.name != "down":
                self.stater.go("down")

    def draw(self, page, bar_x):
        x, y = bar_x + self.x, BOOTH_Y + BAR_Y + self.at.y
        page.picture(self.foot_picture, x, y + FOOT_Y)
        page.picture("StampTop.png", x + self.handle_x, y + self.handle.y)


class StampBar:
    def __init__(self, assets, play):
        self.top = Image.open(os.path.join(assets, "StampBarTop.png")).convert("RGBA")
        self.mid_h = Image.open(os.path.join(assets, "StampBarMid.png")).size[1]
        self.width, self.top_h = self.top.size
        self.bar = Moved()
        self.bar.x, self.bar.input = 0.0, True
        self.inks = []
        self.stamps = [Stamp(assets, "Approved", 160.0, play, self.apply_ink),
                       Stamp(assets, "Denied", 40.0, play, self.apply_ink)]
        self.stater = Stater()
        off = lambda: setattr(self.bar, "input", False)
        opened = self.stater.add("open")
        opened.interp_duration = 0.75
        opened.targets = [(self.bar, {"x": Interp("BOUNCEBACK", BAR_X - self.width, 0.1, 1)}),
                          (self.bar, {"input": Interp("STEP", True, 0.25)})]
        opened.funcs = [["ENTER", lambda: play("stampbar-open"), False], ["EXIT", off, False]]
        closed = self.stater.add("closed")
        closed.interp_duration = 0.6
        closed.targets = [(self.bar, {"x": Interp("BOUNCEBACK", BAR_X - SHOWN, 0.05, 1)}),
                          (self.bar, {"input": Interp("STEP", True, 0.5)})]
        closed.funcs = [["ENTER", lambda: play("stampbar-close"), False], ["EXIT", off, False]]
        self.stater.go("closed", True)

    def apply_ink(self, stamp):
        """Stamp.applyInk: the ink's corner on the screen."""
        self.inks.append([stamp.name, int(math.floor(self.bar.x + stamp.x + stamp.ink_x)),
                          int(math.floor(BOOTH_Y + BAR_Y + stamp.ink_y))])

    def update(self, dt):
        """StampBar.update, then its children: the stamps."""
        self.stater.step(dt)
        for stamp in self.stamps:
            stamp.stater.step(dt)

    def hit(self, x, y):
        """BarPiecesEnt.react's test, in the bar's coordinates."""
        if not 0.0 <= x < self.width:
            return 0.0 <= y < self.top_h + self.mid_h
        if self.top_h <= y < self.top_h + self.mid_h:
            return True
        return 0.0 <= y < self.top_h and self.top.getpixel((int(x), int(y)))[3] != 0

    def react(self, inp):
        if not self.bar.input:
            return
        for stamp in reversed(self.stamps):
            stamp.react(inp, self.bar.x)
        left = min(self.bar.x, SCREEN_W - EDGE_GRACE)
        height = self.top_h + self.mid_h + 20
        p = inp.pointer_over(self, (left, BOOTH_Y + BAR_Y, 10000.0, float(height)))
        if p is None or not self.hit(p.world[0] - self.bar.x, p.world[1] - BOOTH_Y - BAR_Y):
            return
        p.set_cursor("HAND")
        if p.just_down:
            p.capture(self)
            self.stater.go("closed" if self.stater.cur.name == "open" else "open")

    def draw(self, page):
        x, y = self.bar.x, BOOTH_Y + BAR_Y
        page.picture("StampBarTop.png", x, y)
        page.picture("StampBarBot.png", x, y + self.top_h + self.mid_h)
        for stamp in self.stamps:
            stamp.draw(page, x)
        page.picture("StampBarMid.png", x, y + self.top_h)

    def state(self):
        a, d = self.stamps
        return [self.stater.cur.name, self.bar.x, self.bar.input, a.stater.cur.name, a.at.y, a.handle.y,
                d.stater.cur.name, d.at.y, d.handle.y, [list(i) for i in self.inks]]
