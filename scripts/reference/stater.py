"""app.Stater, app.State, app.Interp and app.Clock as the booth's screens
use them (docs/booth-screen.md, "The curves"): a state machine whose states
move named properties of objects along curves. Moved out of boothscreen.py
for milestone 4f, which added the functions tied to a blend's progress
(TimedFunc.AT_INTERP) and a curve on part of the time (Interp.seg).
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from introscreen import lerp_scale  # noqa: E402

DT = 1.0 / 60.0
MAX_DT = 0.1                     # app.Clock.maxDeltaTime


# --- app.Interp ---------------------------------------------------------

class Interp:
    """app.Interp: a target value b reached along a curve."""

    def __init__(self, kind, b, *params):
        self.kind, self.b, self.params = kind, b, params
        self.t0, self.t1 = 0.0, 1.0

    def seg(self, t0, t1):
        """The curve runs from t0 to t1 of the blend's time."""
        self.t0, self.t1 = t0, t1
        return self

    def get(self, a, interp):
        t = lerp_scale(interp, self.t0, self.t1, 0.0, 1.0)
        if self.kind == "STEP":
            return a if t < self.params[0] else self.b
        if self.kind == "LINEAR":
            return lerp(a, self.b, t)
        if self.kind == "SMOOTHERSTEP":
            e0, e1 = self.params
            d = max(0.0, min(1.0, (t - e0) / (e1 - e0)))
            return lerp(a, self.b, ((d * 6.0 - 15.0) * d + 10.0) * d * d * d)
        if self.kind == "BOUNCEBACK":
            perc, count = self.params
            n1 = float(count + 1)
            half = float(count) + 0.5
            k = math.floor(half * t + 0.5)
            first = 1.0 / n1
            kk = float(int(k)) / n1
            amp = 1.0
            if first <= kk:
                amp = (kk - first) * (0.0 - perc) + perc
            c = math.cos(half * math.pi * t)
            return lerp(a, self.b, 1.0 - abs(c) * amp)
        raise ValueError(self.kind)


def lerp(a, b, t):
    """app.Interp.lerp for numbers, else a below t 0.5 and b from it."""
    if isinstance(a, bool) or isinstance(b, bool):
        return a if t < 0.5 else b
    return (b - a) * t + a


# --- app.Stater ---------------------------------------------------------

class State:
    def __init__(self, name):
        self.name = name
        self.interp_duration = 0.0
        self.duration = -1.0
        self.after = None
        self.step_time = 0.0
        self.funcs = []                # [when, func, done]; when: ENTER, STEP, EXIT, ("AT", t) or ("AT_INTERP", t)
        self.targets = []              # (object, {prop: value or Interp})

    def enter(self, snapshot):
        for f in self.funcs:
            if f[0] == "ENTER":
                f[1]()
            f[2] = False
        self.step_time = 0.0
        self.apply(snapshot, 0.0 if snapshot is not None else 1.0)

    def exit(self):
        for f in self.funcs:
            if f[0] == "EXIT":
                f[1]()

    def step(self, dt):
        self.step_time = dt + self.step_time
        for f in self.funcs:
            if f[0] == "STEP":
                f[1]()
            elif f[0][0] == "AT" and not f[2] and f[0][1] <= self.step_time:
                f[2] = True
                f[1]()

    def snapshot(self):
        return [(obj, {p: getattr(obj, p) for p in props}) for obj, props in self.targets]

    def apply(self, snapshot, interp):
        t = 1.0 if interp is None else interp
        for f in self.funcs:                     # runInterpFuncs, before the targets
            if f[0][0] == "AT_INTERP" and not f[2] and f[0][1] <= t:
                f[2] = True
                f[1]()
        for obj, props in self.targets:
            for prop, default in props.items():
                value = default
                if snapshot is not None:
                    for sobj, sprops in snapshot:
                        if sobj is obj and prop in sprops:
                            value = sprops[prop]
                            break
                if isinstance(value, Interp):
                    value = value.b
                if isinstance(default, Interp):
                    value = default.get(value, t)
                else:
                    value = lerp(value, default, t)
                setattr(obj, prop, value)


class Stater:
    def __init__(self):
        self.states = {}
        self.cur = None
        self.snapshot = None
        self.countdown = 0.0

    def add(self, name):
        s = State(name)
        self.states[name] = s
        return s

    def go(self, name, instant=False):
        new = self.states[name]
        self.countdown = 0.0
        if self.cur is not None:
            self.cur.exit()
        else:
            instant = True
        if not instant:
            self.snapshot = new.snapshot()
            self.cur = new
            new.enter(self.snapshot)
            self.countdown = new.interp_duration
            if self.countdown == 0.0:
                new.apply(None, None)
        else:
            self.cur = new
            new.enter(None)
            new.apply(None, None)
        # needsStep is not modelled: every state here either blends or has
        # targets that are already in place.
        if self.countdown == 0.0:
            new.apply(self.snapshot, 1.0)

    def step(self, dt):
        s = self.cur
        if self.countdown == 0.0:
            if s.duration < 0.0 or s.after is None or s.step_time < s.duration:
                s.step(dt)
            else:
                self.go(s.after)
        else:
            t = 1.0 - self.countdown / s.interp_duration
            s.apply(self.snapshot, min(1.0, t))
            if 1.0 <= t:
                self.countdown = 0.0
                if s.duration == 0.0 and s.after is not None:
                    self.go(s.after)
            else:
                self.countdown = self.countdown - dt
                if self.countdown == 0.0:
                    self.countdown = -1.0


class Clock:
    """app.Clock with a fixed frame: dt 0 on the first update, then the time
    since the last update (the frame, and any frames it missed), capped."""

    def __init__(self):
        self.started = False
        self.dt = 0.0
        self.missed = 0.0

    def update(self):
        since = self.missed + DT
        self.dt = 0.0 if not self.started else (MAX_DT if MAX_DT < since else since)
        self.missed = 0.0
        self.started = True

    def skip(self):
        self.missed = self.missed + DT
