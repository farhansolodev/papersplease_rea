# Milestone 4: the booth, no travelers

Milestone 4 (`DESIGN.md`, "Milestones") is day 1's screen: the booth, the
desk and console, the border scene's still picture, dragging the rulebook,
docking, the stamp bar, the clock, their sounds and the ambient loops; since
2026-11-04 also the pause screen (milestone 3d folded in, the user's
decision). On 2026-11-04 the user chose to plan milestones 4 and 5 at once,
as "day 1 playable", and gave the go-ahead for this split (`PROGRESS.md`,
step 16):

| Part | What you can try | State |
|---|---|---|
| **4a** | The booth at the start of day 1 (`?page=day`): the opening card typing the date and falling away, the booth as its constructor builds it, the border's background and blinking booth button, the ambient sounds | **Built 2026-11-05** (below), tried by the user the same day |
| **4b** | The shutter switch and the pause screen (Escape, RESUME, the settings rows, MAIN MENU and its confirm box) | **Built 2026-11-26** (below), not yet tried by the user |
| **4c** | The rulebook moves: docked, dragged closed and open, thrown, back to its dock, opened on its contents page, its sounds | **Built 2026-11-26** (below), not yet tried by the user |
| **4d** | The rulebook's pages: links, page turns, every page of day 1 | **Built 2026-12-22** (below), not yet tried by the user |
| **4e** | The day's other papers at the start: the bulletin open on the desk, the transcript | **Built 2026-12-22** (below), not yet tried by the user |
| **4f** | The stamp bar and its stamps (the clock and the ink on a page moved to milestone 5) | **Built 2026-12-22** (below), not yet tried by the user |
| 5a, 5b | Travelers (milestone 5) | Not started |

## 4a: How to try it

From the project folder:

```
python -I scripts/build_web.py
python -I scripts/serve.py 8080
```

Then open `http://localhost:8080/?page=day` and click "Click to start". You
should see:

1. **A black booth** under the border scene's picture, with **"November
   23rd, 1982" typing on** in the middle (a soft typing sound every third
   letter).
2. **About 6 seconds after the start**, a short sound (`booth-intro`) and
   **the black card falls down out of the booth in about a second**, with a
   small bounce near the bottom.
3. **The booth**: the closed shutter (grey slats) in the traveler's window
   with its switch in the top right corner; the counter below; the console
   at the bottom left with the date "82.11.23", "00" travelers and a small
   clock at 6:00 (minute hand up, hour hand down); the dark desk with "DRAG
   DOCUMENTS HERE" at its bottom; the edge of the stamp bar at the right.
4. **The booth button on the border scene** (the little booth above the
   window) **blinks** with a white ring, about one and a third times a
   second.
5. **Sound**: the border's ambient noise; by the code the booth's hum is
   also heard at full level (`audio-layer.md`, "one ambient plays at its
   full level at first"; not compared with the game).

Nothing takes clicks yet (4b): the shutter switch, the booth button and the
desk do nothing. No figures walk at the border (milestone 6). A reload starts
the day again.

## 4a: What was built

- `port/core/src/stater.rs`: the game's general state machine
  (`app.Stater`, `app.State`) and the curves `STEP`, `LINEAR` and
  `BOUNCEBACK` (`app.Interp`), as read in full for this step
  (`booth-screen.md`, "The state machine's rules"). Generic over the
  properties and functions of its owner. The screen-change fader
  (`fade.rs`, milestone 3b) keeps its own copy of the same rules.
- `port/core/src/gdate.rs`: the game's date type (Julian day, months from
  0), its text format and the long date (`Lang.formatVerboseDate`), ported
  from `scripts/reference/gdate.py`.
- `port/core/src/picture.rs`: `Affine` and `Picture::draw_affine`
  (`Image.draw`), for the console clock's hands.
- `port/core/src/day.rs`: `DayScreen` for 4a: the booth's pieces in their
  drawing order, its states `off`, `intro`, `empty`, the border's `off` and
  `ready-to-call`, the walk-in figure's distance (it starts the intro), the
  clocks' first-frame rule, the ambient loops.
- `port/core/src/reveal_text.rs`: a `visible` switch (the intro's leave
  function hides the card's text).
- `port/core/src/game.rs`: `GameScreen::Day`, `Game::new_day`; a screen's
  song is now optional (the day screen asks for none, so the music fades
  out).
- The host's `?page=day` (`port/web/src/main.rs`), the page's note
  (`port/www/index.html`).
- The start pack: the booth's 12 pictures, `CheckpointBack.png`,
  `OuterBooth.png`, and the texts `booth_dragdocs`, `date_verbose`,
  `month_1` to 12, `day_1` to 31 (`scripts/build_assets/build_pack.py`).
- `scripts/reference/boothscreen.py`: the Python reference, written from
  the code before the Rust.
- `port/core/tests/day.rs`, and `port/core/tests/common/mod.rs` (the small
  JSON reader moved out of `tests/intro.rs`, which now uses it too).
- The browser check's step 1h (`scripts/checks/web_offline_check.mjs`).

## 4a: Decisions (mine, reversible)

- **The test address `?page=day`** starts the game on day 1's screen, as
  `?page=intro` does for the intro (an instant screen change on the first
  frame). The original reaches the day from the day-1 newspaper (milestone
  6).
- **The walk-in figure is kept as a distance only**: its path
  (`enter-right`, 60 units at speed 10) decides when the booth's intro
  starts, but it is not drawn. All border figures come with milestone 6.
- **The game's own sub-clocks** (the booth's and the border's
  `app.Clock`) give 0 on their first update and the fixed step after; the
  original's give the real time between updates (`border-view.md`, "The
  game's clock"), which with the fixed step is the step.

## 4a: Checks

- `cargo test -p pp_core`: 95 unit tests (new: the curves, a blend, the
  dates), and every earlier comparison still identical.
- `tests/day.rs`: the game's first 520 frames on `?page=day` against
  `boothscreen.py`: every frame's booth and border states, whether the card
  shows and its exact y (floats compared exactly), the letters shown and
  the button's look; the frames the 10 sound starts fall on (`border-ambient`
  and `booth-ambient` on frame 1, `text-reveal` on 7 frames, `booth-intro`
  on 362); six pictures byte for byte (frames 40, 362, 382, 410, 433, 451):
  all identical. A deliberate fault (the bounce's 0.2 made 0.21) made it
  fail with 3,420 bytes different, as it should.
- The browser check (`node scripts/checks/web_offline_check.mjs 8080`,
  headless Edge), 1 run after one fix to the step itself (below): all steps
  passed; step 1h: the card with the whole date identical to the
  reference, the booth identical outside the blinking button, `booth-intro`
  started.
- A look in the app's browser pane: the card, then the booth with the
  button blinking.

## 4a: Measurements

- WebAssembly 26,514,780 bytes; start pack 2,076,617 bytes (56 files, about
  12 KB more than 3c).
- In the hidden headless page the booth appeared 60 s after the card was
  complete (the page runs slowly while hidden, as in 3b); in the pane, which
  was also not in front, about 40 s after the start.

## 4a: Findings (by the code; nothing compared with the game)

Written up in `booth-screen.md`; the ones that show on screen:

- **The opening card stays about 6 seconds**: the first border figure walks
  60 units at 10 units a second, and the booth's intro starts when it
  arrives (frame 362 at 60 frames a second: frame 1 moves nothing, because
  a new clock's first update gives no time).
- **The date sits 10 pixels higher than it would on one line**: a story
  day's title is the empty text, not missing, so the card's text is the
  date plus a line break, two lines high.
- **The weight readout never shows "---"**: the console is made with "---",
  but the booth's first update sets the weight to the empty text (no
  traveler), which differs from the never-set weight and so replaces it.
- **The card falls in 61 frames** (from 363 to 423), along
  `BOUNCEBACK(0.2, 1)`: down to the bottom at a third of the second, back up
  by 20% (about 43 pixels) at two thirds, down again at the end.

## 4a: Not tested

- **By the user, in detail.** The user tried 4a on 2026-11-05 and said
  "all good" (which browser, and whether the sounds were listened to, not
  recorded).
- Against the running game: everything is code reading.
- Firefox; Chrome by hand; a window in front at a real 60 frames a second.
- The ambient sounds by ear (their volumes are only the code's rules).
- Days other than 1 (the date, the features, the secret-police start).

## 4a: Dead ends and failures

- The browser check's new step failed on its first run with "canvas is
  1280 x 720, not 570 x 320": it read the canvas before the page had
  resized it. The step now waits through that, as the intro's step
  effectively did by waiting for the song first.
- Three of my own unit-test expectations were wrong at first (a bounce
  back of 10 instead of 20, a blend one frame shorter, a timer one frame
  earlier: the last two are float sums of 1/60 landing a hair short). The
  tests now state the real values; the code was not changed for them.

## 4b: The plan (2026-11-26, written before building)

**The split.** The old 4b (rulebook, shutter switch, pause screen) is cut
in two, because the rulebook alone needs a new reading (`BoothEnv`'s text
lookup for the day's rule texts, the page player on the desk) and the
other two are read already. So: **4b = the shutter switch and the pause
screen**, **4c = the rulebook**, **4d = the clock running, the stamp bar,
stamping** (the old 4c). My decision, recorded in `DESIGN.md`; milestone
5 is unchanged.

**What 4b builds** (read on 2026-11-26 in `decompiled/all/`: the whole
`Shutter` class, `Booth.shutterSwitch_onClick`,
`BoothEngine.closeShutter`, `app.Num.smootherstep` and its constants,
`Game.update`'s pause test, the five functions of `Game`'s `paused`
state, `app.Clock.pauseForOneFrame` and `update`, `GameTransition`'s
`setPause` and `fadeToMainMenu`, `applyTransition`'s `SET_PAUSE`, the
whole `PauseScreen`, the whole `Confirm`, `Frame.buildTiles`):

1. **The shutter switch.** Once the booth's intro has begun (the `off`
   state's leave function gives the booth's parts input back), a click on
   the switch toggles the shutter, unless the booth is `busy-with-border`
   (never in 4b). Opening: state `open`, `shutter-rise`, the switch's
   look `up`, `openT` to 1 over 1.0 s along `SMOOTHERSTEP(0, 1)`
   (6t^5 - 15t^4 + 10t^3; the constants 1, 6, 15, 10 read from the DLL).
   Closing: first `BoothEngine.closeShutter`, which does something only
   with a traveler (none in 4b), then state `closed`, `shutter-drop`, the
   look `down`, `openT` to 0 over 0.35 s along `BOUNCEBACK(0.1, 1)`. The
   strips and the shadow follow `set_openT` (`booth-screen.md`). Behind
   an open shutter with nobody there, by the code, nothing is drawn (the
   wall picture is made but never drawn, `booth-screen.md`), so the
   window shows the black under everything; not compared with the game.
2. **Escape pauses.** First thing in `Game.update`: if the screen can be
   paused (the day and the intro screens), Escape went down this frame
   and the game's state is `on`, Escape is masked until it is let go and
   the state goes to `paused`. Entering `paused`: the effects are paused
   (the song plays on), the pause screen is made, the current screen is
   hidden (switch 1: not updated, not drawn, no input), `button-drop`.
   Every frame of `paused`, from the first: the game clock is paused for
   the frame (`pauseForOneFrame`: no time passes for the rest of the
   frame). Leaving: effects resumed, the pause screen removed, the screen
   shown, `hover-up`. The booth's and the border's own clocks are not
   updated while hidden, so their first update after a pause gives the
   time since their last update, capped at 0.1 s (`app.Clock`'s
   `maxDeltaTime`); the port gives the paused time plus the step, capped.
3. **The pause screen** (desktop): the header "PAUSED"; the menu
   centred on y 270 with RESUME and MAIN MENU (**QUIT left out, the
   user's decision**: the code's own menu helper then places two buttons,
   tops 246 and 270); RESUME is the back button (Escape presses it on
   release); the settings list in its `Pause` form (Fullscreen, Nudity,
   Music, Sound), centred left to right and between the header's bottom
   and RESUME's top.
4. **MAIN MENU** opens the confirm box (`Confirm.show` with an empty
   message): a black cover at alpha 0.5 over the whole screen,
   `ConfirmBox.png` as a nine-slice frame (borders 10) 244 wide and 98
   high at (163, 111), a red MAIN MENU button at (220, 131) and CANCEL at
   (220, 170). The box blocks all input under it for the frame. CANCEL
   (or Escape, its back button) hides it; MAIN MENU freezes it and fades
   to the title (leaving `paused` first, which shows the day again under
   the fade; the day is lost, as in the original).
5. **Full screen's first Escape** (`DESIGN.md`): in Chrome and Edge the
   page asks the Keyboard Lock interface for Escape while in full screen,
   so Escape reaches the game and pauses without leaving full screen;
   holding Escape leaves it, as the browser shows. In other browsers
   (Firefox has no Keyboard Lock) the page passes the Escape it could not
   keep to the game as one press, so the first Escape both leaves full
   screen and pauses.

**Checks planned:** unit tests (the curve, the clock catch-up, the
pause's frames); a new Python reference `pausescreen.py` for the pause
screen and the confirm box, compared byte for byte; `boothscreen.py`
extended with a scripted run (a click on the switch, Escape, RESUME,
the switch again) compared frame by frame in `tests/day.rs`; the browser
check's new step 1i; a look in the app's pane.

## 4b: How to try it

From the project folder:

```
python -I scripts/build_web.py
python -I scripts/serve.py 8080
```

Then open `http://localhost:8080/?page=day` and click "Click to start".
Wait for the black card to fall away (about 6 seconds), then:

1. **Click the shutter switch** (the little lever at the top right of the
   traveler's window, above the counter). You hear a click and the shutter
   rolls up over about a second, smoothly, with its sound; the lever flips
   up. **The window behind it is black**: by the code nothing is drawn
   there while nobody stands in the booth (`booth-screen.md`; not compared
   with the game). Click again: the shutter drops in about a third of a
   second with a small bounce and its sound, and the lever flips down.
2. **Press Escape**: the pause screen, with a short sound. "PAUSED" at the
   top, the rows Fullscreen, Nudity, Music and Sound, and RESUME and MAIN
   MENU below. The booth's ambient sound stops; nothing moves under the
   pause. The rows work as on the settings screen.
3. **Press Escape again** (or click RESUME): back to the booth, with a
   short sound, and everything carries on where it was (a shutter caught
   half way finishes its move).
4. **Escape, then MAIN MENU**: a box with a red MAIN MENU and CANCEL over a
   darkened pause screen. **Escape or CANCEL** closes the box; the red
   MAIN MENU fades to the title (the day is lost, as in the original).
5. **In full screen** (the start screen's box, or Fullscreen on the pause
   screen): in Chrome and Edge, Escape pauses and the window stays in full
   screen; holding Escape leaves full screen, as the browser says at the
   top. In Firefox the first Escape leaves full screen and also pauses.

The intro (`?page=intro`) can be paused too. Nothing else on the day
screen takes clicks yet: the booth button on the border, the desk and the
stamp bar come with 4c, 4d and milestone 5. A reload starts the day again.

## 4b: What was built

- `port/core/src/day.rs`: the shutter (`Shutter`'s two states, `openT`,
  the strips and the shadow placed by it), the switch taking clicks from
  the intro on (`Booth.shutterSwitch_onClick`), the screen's `react`; its
  own clocks now give the time of the frames they missed, at most 0.1 s
  (`app.Clock`'s `maxDeltaTime`).
- `port/core/src/num.rs`, `stater.rs`: `smootherstep` and the curve
  `SMOOTHERSTEP`.
- `port/core/src/fade.rs`: the game's `paused` state (no target, no
  blend, no duration; enter, every frame and leave events).
- `port/core/src/game.rs`: the pause key first in the frame (Escape on a
  screen that can be paused, while `on`; the key masked until let go), the
  `paused` state's functions (effects paused, the pause screen made, the
  screen hidden, `button-drop`; the game clock held every frame; on
  leaving effects resumed, the screen shown, `hover-up`), the pause
  screen's update, input and drawing, RESUME and MAIN MENU.
- `port/core/src/pause.rs` (new): `PauseScreen` and `Confirm` with the
  nine-slice frame (`Frame.buildTiles`).
- `port/core/src/settings_screen.rs`: the settings list (`SettingsMenu`)
  taken out of the settings screen so both screens use it, with its two
  forms; the header, the standard button and the menu column as helpers.
  The settings screen is drawn exactly as before (its test still passes).
- `port/core/src/pages.rs`: a stretched picture piece (for the frame).
- `port/web/src/platform.rs`, `main.rs`; `port/www/index.html`: Escape in
  full screen (Keyboard Lock in Chrome and Edge, the lost Escape handed to
  the game elsewhere).
- `port/www/audio.js`: a sound started while its category is paused now
  plays (a correction, below).
- The start pack: `PushButtonRed.png`, `ConfirmBox.png` and the texts
  `menu_paused`, `menu_resume`, `menu_mainmenu`, `confirm_cancel`.
- `scripts/reference/pausescreen.py` (new); `boothscreen.py` extended
  with the shutter, the clocks' catch-up and an input script;
  `fontpage.py` draws a colour given as four floats.
- `port/core/tests/pause.rs` (new); `tests/day.rs` extended.
- The browser check's step 1i (`scripts/checks/web_offline_check.mjs`).

## 4b: Decisions (mine, reversible)

In `DESIGN.md`, "Decided by me": the split of the old 4b into 4b and 4c
(and the old 4c renamed 4d); the pause screen's two buttons placed by the
menu helper on y 270; Escape in full screen. Also:

- **The paused frames count for the booth's own clocks**: the port's
  sub-clocks add up the steps of the frames they were not updated in and
  give at most 0.1 s, as the original's real-time clocks do; the exact
  value after a long pause in the original is `(0.1 + t) − t` for its
  system time t, a hair off 0.1, which the port does not copy.
- **A new confirm box per MAIN MENU**, as the original (CANCEL forgets the
  box; the hidden old one draws nothing and takes no input, so the port
  drops it).

## 4b: Checks

- `cargo test -p pp_core` (with `CARGO_HOME` set to `.cargo-home`): 99
  unit tests (new: the curve, the nine-slice frame, the menu centre, the
  `paused` state's events), and every earlier comparison still identical
  (the settings screen after its rewrite, the intro, 4a's day start).
- `tests/day.rs` against `boothscreen.py`: **720 frames**, now with the
  reference's input script played as real presses (the switch clicked on
  frame 512 and let go on 515, Escape on 532, Escape again on 592 to 595,
  the switch again on 672 to 675): every frame's booth and border states,
  the card, the letters, the button's look, **the shutter's state and its
  openT (floats compared exactly), the switch's look, whether paused, the
  game clock, the booth's own clock** (which gains 0.1 s on frame 596, the
  first after the pause, while the game clock gains 1/60); the frames of
  **20 sound starts** (`shutter-rise`, `shutter-drop`, `button-down`,
  `button-up`, `button-drop`, `hover-up` among them); **nine pictures**
  byte for byte (three new: the shutter opening, open, closing): all
  identical. A deliberate fault (SMOOTHERSTEP's 6 made 6.01) made it fail,
  as it should.
- `tests/pause.rs` against `pausescreen.py`: the pause screen
  (`pause_a`) identical; then a game on day 1 driven by real presses:
  Escape pauses (state `paused`, effects paused, `button-drop`), letting
  go does not press RESUME, no game time passes; a click on MAIN MENU
  opens the confirm box, drawn identical to `pause_b`; Escape presses
  CANCEL (the box goes, still paused); MAIN MENU and the red MAIN MENU
  leave the pause (`hover-up`, effects resumed) and the title is built on
  the 70th frame after the click, as every faded screen change.
- The browser check (`node scripts/checks/web_offline_check.mjs 8080`,
  headless Edge): **passed in full on the fourth run** (5 minutes). Its
  new step 1i, on the day page step 1h leaves: Escape gave the pause
  screen, identical to `pause_a` but for the cursor; MAIN MENU the confirm
  box, identical to `pause_b` but for the cursor; Escape CANCEL (the pause
  screen again); Escape RESUME (the booth again, identical but for the
  blinking button and the cursor); a click on the switch the open shutter
  (identical to `shutter_open` but for the blinking button and around the
  switch and cursor); the sounds `button-down`, `button-up`, `hover-up`,
  `shutter-rise` started (`button-drop` checked on the pause). Every
  earlier step passed as before. The three failed runs were faults in the
  check, not the build ("Dead ends" below).
- A look in the app's browser pane (`?page=day`, a real mouse and keys,
  sound not heard): the card, then the booth; a click on the switch
  raised the shutter (the lever up, the window black); Escape showed the
  pause screen; MAIN MENU the confirm box over it; Escape closed the box,
  Escape again went back to the booth with the shutter still open; a
  click closed it. The tab was closed afterwards.

## 4b: Measurements

- WebAssembly 26,527,498 bytes (12,718 more than 4a); start pack
  2,077,310 bytes (58 files).

## 4b: Findings (by the code; nothing compared with the game)

- **The empty confirm box doubles its button gap**: with no message the
  buttons are 20 apart, not 10 (`screens.md` part 3, corrected).
- **The shutter keeps the game's time, the booth's clocks do not**: after
  a pause the booth's and the border's own clocks jump by up to 0.1 s
  (their real-time cap), while the shutter, the typing and the blink,
  which use the game's clock, carry on smoothly. The pause itself holds
  the game's clock from its first frame.
- **An open shutter with nobody there shows black** (`booth-screen.md`).
- **RESUME is not pressed by the Escape that paused**: the key is masked
  until let go; the next Escape presses it on release.

## 4b: Not tested

- **By the user.** Nothing of 4b was tried by the user yet.
- Against the running game: everything is code reading.
- **Keyboard Lock and the Firefox hand-over**: headless Edge cannot show
  full screen to the check, and I cannot press keys in a real full-screen
  window; both paths are written from the browsers' documentation only.
- Firefox; Chrome by hand; the sounds by ear.
- Pausing the intro (`?page=intro`): built by the same rule (it calls
  `enablePause`), not checked.
- The pause screen's rows by hand (they are the settings screen's, which
  were tried in 3b).

## 4b: Dead ends and failures

- Two shell here-documents broke on quotes while editing (as `CLAUDE.md`
  warns); the edits were redone with scripts written by the file tools.
- The first `pausescreen.py` drew the red button's text with no alpha
  byte (`0xCC2E2E`), so it was invisible; the reference now uses
  `0xFFCC2E2E` (the port forces button text opaque, so it was right).
- **The first browser run failed in step 1h** ("booth_normal: not
  reached, 3,315 bytes differ in [0,108,177,209]", the window): the
  reference's input script then clicked the switch on frame 422, before
  4a's snapshot `booth_normal` (frame 433), so that picture showed a
  half-open shutter while the browser, with nobody clicking, showed it
  closed. The script now starts 150 frames after the intro (the run is
  720 frames), and 4a's snapshots are on their 4a frames again. Not a
  fault in the build.
- **The second run failed in step 1i** after CANCEL ("pause_a: not
  reached, 243 bytes differ in [278,278,292,295]"): with the mouse over
  MAIN MENU the game draws its hand cursor, which sits further left than
  the arrow the check allowed for. The allowance is now wider.
- **The third run passed 1i and every step to 1c, then stopped in step 2**
  with "hung for 5 minutes": that is the check's own limit on the whole
  run, which step 1i's extra minute pushed past; raised to 10 minutes.
  The fourth run passed everything in 5 minutes.
- My first version of `tests/pause.rs` drew the pause screen from a
  second copy of the pack, whose made pictures would have had other
  numbers; it now uses the game's own gallery.

## 4c: The plan (2026-11-26, written before building)

**Another split.** The old 4c (the rulebook: docked, dragged, opened,
its pages and links, back to its dock, its sounds) is too large for one
build: the port has no desk item and no page layout yet, and the
rulebook's later pages need the day's rule texts and the fact pictures
(passports, seals, issuing cities). And a day opens with two more papers
than the rulebook: the bulletin, open on the desk (`reveal="ondesk:120,2"`,
day 1's tutorial pages), and the transcript. So, my decision (recorded in
`DESIGN.md`):

- **4c = the rulebook moves**: a desk item, closed at its dock, dragged
  closed and open, thrown, back to its dock, opened on its contents page;
- **4d = the rulebook's pages**: its links, page turns and every page of
  day 1 (the rule texts, the map, the region pages, the booth page);
- **4e = the day's other papers at the start**: the bulletin and the
  transcript;
- **4f = the clock running, the stamp bar, stamping** (the old 4d).

**What 4c builds** (read on 2026-11-26 in `decompiled/all/`:
`Booth.engine_onPapersAdded` whole, the `Paper` constructor whole,
`DeskItem.react` and `update` whole, `updateCustomDrag`'s use of the
pointer and of `TouchDrag`, `getInnerVisualAt`, `TouchDrag` whole,
`app.Clock` whole; the rest of `DeskItem`, `DockPoint` and
`PaperInnerVisuals` as `desk-movement.md`, `desk-pictures.md` and
`page-layout.md` describe them):

1. **The rulebook is made with the booth.** `BoothEngine.start` adds the
   day's papers; each becomes a `Paper` under the papers' root entity
   (after the desk and its hint, before the console's top picture). The
   rulebook's reveal is `DOCKED` (it has `dock="true"` and no `reveal`):
   it starts at its dock home, (113, 174) in the booth, closed, and
   becomes `NORMAL` on its first update. Its closed picture is
   `RulesOuter.png` as it is (26 x 34; a docking paper is not turned or
   halved). It shows page 0 (`home`, the contents) when opened: the day
   has no `OpenToPage`. It takes no input while the booth is `off` (the
   booth's input switch), so from the intro on.
2. **Pressing it**: `startCustomDrag` lifts a closed docked paper to its
   home less 6 pixels and plays `toTop` (`paper-totop`) when it is already
   on top of the papers, which it always is in 4c (alone; 4e adds the
   bulletin over it, and then the first press is silent).
3. **Dragging it** (one frame late, as the game: `react` records the
   pointer, the next `update` moves the paper): over the counter column
   it stays closed, held by its dock point's drag clamp; over the desk
   (x 178 and right) it opens, centred on the cursor if the drag started
   closed, held by the desk clamp, with the drag shadow (the page in
   black at half opacity, 4 right and 4 down) once it has moved;
   `paper-dragstart` the first time the cursor is more than 1 pixel from
   where the press was. `TouchDrag` keeps the drag's speed with its own
   clock.
4. **Letting it go**: `paper-dragstop` if it moved. Closed, it goes home
   along its dock's return path (rise to just above the home, slide
   across, drop with gravity; `paper-dragstop` twice on landing, as the
   sound set `paper` names it for both `drop` and `dragStop`). Open on
   the desk, it slides on with the drag's speed, shrinking to 0.75 each
   1/60 s, until under 1 pixel a second. A press that moved under 4
   pixels is a click on the mark under the cursor: **following a link is
   4d**; in 4c a click does nothing more.
5. **Its pictures and clips**: the closed picture cut to the counter
   column (`boothOuter`, 0..178); the open page and its marks cut to
   `boothInnerClip` (x 180 and right), the page's rectangle in common.
   The contents page is laid out by `PaperInnerVisuals`' rules: the page
   picture with its marker pixels painted over, the five dots and five
   button texts placed on the marker pixels (rounded boxes in the text
   colour, letters in the page's back colour), the `home` corner and the
   `next` corner; the four tabs left out (no `RULEBOOK_TABS` upgrade); a
   mark whose link names a page the day has not is left out. The day's
   page mask comes from `Facts.xml`'s `<rulebook>` and day 1's rules
   (`RuleNeedPassport;RuleArstotzkaOnly;`): no `docs` and no
   `confiscation` page, so the Documents and Confiscation entries are
   not drawn.
6. **The cursor**: the hand over the closed rulebook and over a mark with
   a link on the open page (unless the drag has moved 4 pixels), the
   arrow elsewhere on it.
7. Left out on purpose: the bulletin and the transcript (4e), page turns
   (4d), the rulebook's tilt draw from the booth's generator (made by the
   `Paper` constructor even for a paper drawn untilted; nothing else
   draws from that generator before milestone 5, so it changes nothing
   yet), the inspect mode (not on day 1), the drawer (not on day 1).

**Checks planned:** unit tests (the page mask, the marker pixels, the
clamps, the dock path, `TouchDrag`); `boothscreen.py` extended with the
rulebook (`deskmove.py` and `pages.py` underneath) and an input script
given per frame (the mouse's place, its button, Escape), compared frame
by frame in `tests/day.rs` (the rulebook's place, placement, state,
shadow and the cursor every frame, the sounds, new pictures byte for
byte); the browser check's new step 1j (drag the rulebook onto the desk,
then back to its dock); a look in the app's pane.

## 4c: How to try it

From the project folder:

```
python -I scripts/build_web.py
python -I scripts/serve.py 8080
```

Then open `http://localhost:8080/?page=day` and click "Click to start".
Wait for the black card to fall away (about 6 seconds). Then:

1. **The rulebook lies at its dock**: the small closed book in the slot
   on the console, at the bottom of the counter, right of the console's
   middle. The mouse over it shows the hand.
2. **Press it and hold**: it lifts out of its slot (a quiet paper sound),
   and as soon as you move it pops up above the console. Drag it around
   the counter: it stays closed and cannot go lower than the top of the
   console. Let go: it rises, slides back across and drops into its slot
   with a paper sound.
3. **Drag it onto the desk** (the dark area on the right): it opens on
   its contents page ("CONTENTS", with Basic Rules, Regional Map and Booth
   Info as dark buttons, a dog-ear at the bottom right), centred on the
   mouse, with a soft dark shadow while you drag. Let go: it stays. The
   mouse over a button shows the hand; **clicking a button does nothing
   yet** (turning pages is 4d). The Documents and Confiscation entries
   are missing on purpose: day 1 has no such pages.
4. **Throw it**: press on the page and fling it sideways, letting go
   while moving: it slides on a little and stops. It cannot leave the
   desk: at least 70 x 30 pixels of it always stay on the desk, and the
   part over the counter is hidden.
5. **Drag it back over the counter**: it closes as soon as the mouse
   crosses the desk's left edge; let go and it goes back to its slot.

The bulletin and the transcript, which day 1 also has, are not on the
desk yet (4e). A reload starts the day again.

## 4c: What was built

- `port/core/src/paper.rs` (new): `Papers.xml` read tag by tag (papers,
  pages, marks with the paper's and page's inherited attributes, the
  sound sets); the rulebook's page mask from `Facts.xml`'s `<rulebook>`;
  `PaperNav`; the marker pixels (positions and the painting over);
  `PaperInnerVisuals` for texts (link buttons rounded, colours swapped)
  and literal pictures.
- `port/core/src/desk.rs` (new): a docking desk item: closed or open, the
  `DOCKED` reveal, the press (lifted 6, `toTop`), the drag one frame late
  (the dock's drag clamp, the desk clamp, centring when the placement
  changes, rounding, `dragStart`, the shadow), the release (`dragStop`),
  the way home, the throw (`TouchDrag` with its own frame-counted clock),
  `worldRect`, picking the mark under the cursor (`compareProximity`),
  the cursor, the quads with their clip rectangles.
- `port/core/src/day.rs`: the rulebook made with the booth (contents page
  laid out, the page picture copied, the shadow picture made), updated
  after the shutter, reacting before the switch, drawn between the desk's
  hint and the console's top picture; a frame counter that runs under the
  pause too (for the papers' own clocks).
- `port/core/src/raster.rs`: a quad may carry an alpha factor (`fade`,
  for the shadow's exact 0.5) and a clip rectangle (`clip`: only the
  pixels whose centre is inside are drawn, which are the pixels the
  game's proportional cut of the quad and its picture piece leaves; the
  texel each pixel reads does not change).
- `port/core/src/pages.rs`: `Gallery::sheet_index`; a tinted clipped piece.
- The start pack: `data/Papers.xml`, `data/Facts.xml` and five pictures
  (`papers/RulesOuter.png`, `RulesInnerHome.png`, `RulesTocDot.png`,
  `RulesGoHomeBase.png`, `RulesGoNext.png`).
- `scripts/reference/rulebook.py` (new, on `deskmove.py`, `pages.py`,
  `deskpics.py`); `boothscreen.py` with the rulebook and an input given
  frame by frame (written to `timeline.json` as `input`), 1,250 frames;
  `fontpage.py` quads with a clip rectangle; `deskmove.py` corrected
  (below).
- `port/core/tests/day.rs`: plays the reference's input frame by frame;
  compares the rulebook and the cursor every frame and the paper sounds.
- The browser check's step 1j; `DAY_REFERENCE` is now
  `extracted/previews/m4c` (the pause pictures stay in `m4b`).

## 4c: Decisions (mine, reversible)

In `DESIGN.md`, "Decided by me": the new split (4c to 4f), day 1's rules
as a constant, the tilt draw left for milestone 5, the quad's float alpha.
Also:

- **A clip rectangle limits a quad's pixels** instead of cutting its
  picture piece: the game cuts both by the same proportion, which leaves
  every pixel's texel as it was, so the pixels drawn are the same; a
  fractional cut (a closed paper sliding home across x 178) would need
  fractional picture pieces otherwise. Both the reference and the port
  do it this way; the only difference from the game's own arithmetic
  could be a float rounding at a texel boundary (not seen; assumed).
- **The papers' clocks count frames** (`TouchDrag`'s `app.Clock`: frames
  since its last update times the step, at most 0.1 s), as the booth's
  own clocks already do (4b).

## 4c: Checks

- `cargo test -p pp_core` (with `CARGO_HOME` set to `.cargo-home`): **108
  unit tests** (new: `Papers.xml` with inheritance, the page mask, the
  marker pixels, `PaperNav`, the desk clamp, the dock clamp, the way home,
  the throw's slowing down, `compareProximity`), and every earlier
  comparison still identical (title, settings, intro, pause).
- `tests/day.rs` against `boothscreen.py` (`extracted/previews/m4c`):
  **1,250 frames**, the input given per frame (4b's clicks, then the
  rulebook: hovered, pressed and dragged closed over the counter, let go
  and home; dragged onto the desk, held still, let go; the hand over
  "Basic Rules"; thrown; dragged back over the counter, home; a click at
  its dock): every frame's 4a and 4b values and **the rulebook's x, y
  (floats compared exactly), placement, state, dragging, shadow, and the
  cursor**; **36 sound starts**; **17 pictures** byte for byte (eight new:
  lifted, dragged closed, going home, opening with its shadow, open,
  thrown, closing, home). A deliberate fault (the throw's decay 0.75 made
  0.76) made it fail on `rulebook_thrown` (10,668 bytes); with the first,
  gentler throw it had **not** failed (below), so the throw was made
  faster.
- The browser check (`node scripts/checks/web_offline_check.mjs 8080`,
  headless Edge): **passed in full on the second run** (5 min 43 s). The
  first stopped in step 1g, before the new step, on the song (below).
  Step 1j: the switch closed the shutter (`booth_normal`, but for the
  blinking button and around the switch and cursor); the rulebook pressed
  at its dock and moved to (400, 200) with real mouse events lay open
  there, identical to `rulebook_open` but for the cursor and the button;
  pressed on its page and moved to (90, 200), it closed and went home,
  identical to `booth_normal` but for the cursor and the button;
  `paper-dragstart` and `paper-dragstop` started. Steps 1h and 1i passed
  against the new references (the rulebook now at its dock in them).
- A look in the app's browser pane (`?page=day`): after the card fell
  the rulebook showed at its dock on the console. **The drag could not
  be tried there** (below). The tab was closed afterwards.

## 4c: Measurements

- WebAssembly 26,566,216 bytes (38,718 more than 4b); start pack
  2,168,250 bytes (65 files).

## 4c: Findings (by the code; nothing compared with the game)

- **A docked rulebook pops up when grabbed**: its dock's drag clamp
  holds a closed paper's bottom at y 178 (the clamp's bottom), above the
  home (y 174 to 208), so on the first drag frame after the press the
  rulebook jumps from y 168 (lifted 6) to y 144. Even a plain click on it
  makes it jump up and fall back into its slot with the drop sounds
  (`desk-movement.md`).
- **On day 1 the contents page shows three entries**: Basic Rules,
  Regional Map, Booth Info; Documents and Confiscation are left out by
  the page mask (no `RuleNeedIdCard`, no confiscation).
- **The `toTop` sound plays on every press** while the rulebook is the
  only paper; with the bulletin over it (4e) the first press is silent.
- **The cursor over a dragged page** is the hand only while the drag has
  moved under 4 pixels and the cursor is on a link.

## 4c: Not tested

- **By the user.** Nothing of 4c was tried by the user yet.
- Against the running game: everything is code reading, in particular
  the pop-up when grabbed, the page's look and its place.
- **Dragging by hand in the app's pane** (below); the headless check's
  real mouse events did it instead.
- Firefox; Chrome by hand; the sounds by ear.
- A pause in the middle of a drag or a throw (built by the rules, not in
  the script).
- A closed rulebook let go across the desk's edge (a fractional clip
  while it slides home): built, not in the script.

## 4c: Dead ends and failures

- **The first throw in the reference's script was too gentle to test the
  decay**: with the page thrown at 10 pixels a frame, a deliberate fault
  in the decay (0.76 for 0.75) still gave the same rounded positions and
  the test passed. The throw is now 20 pixels a frame (the page slides 58
  pixels and the fault shows).
- **The first comparison failed on `rulebook_returning`** (411 bytes):
  the port drew at whole pixels while the rulebook slid home at
  fractions of a pixel. Positions are no longer rounded for drawing, and
  clipping became a pixel limit (above) so that fractional cuts work.
- `Facts.xml` is not well-formed XML (a bare `&&`), so the reference cuts
  out its `<rulebook>` element before parsing; the port's tag reader is
  lenient anyway.
- **Browser check, run 1, failed in step 1g** (the intro, before 4c's
  step): "Theme.ogg NotSupportedError: Failed to load because no
  supported source was found", then "timed out waiting for Theme to
  start". This is the song problem under "Currently stuck" in
  `PROGRESS.md` (`milestone-2.md`, "Dead ends"); run 2 passed it.
- **The look in the app's pane could not drag**: the pane was hidden, so
  the page ran as a background page at about a frame a second; the
  pane's drag action pressed and let go between two game frames, so the
  game saw no press; mouse events made by a script in the page were not
  taken by the game either. Two attempts, then left to the headless
  check, whose real mouse events work.

## 4d: The plan (2026-12-22, written before building)

**Read first, whole functions:** `Paper.onClick`, `followLink`,
`setPage`, `playSoundTurnPage`; `DeskItem.endCustomDrag` (its last part,
the click), `react`, `setInnerImage`; `PaperNav`; `BoothEnv.getRemappedFactId`
and `getLocalizedText`; `FactSet.getValueLocalizedText`,
`WorldDef.getLocalized`; the `Day` constructor's rule table.

**What happens, by the code:**

1. **A click.** When a drag ends and the pointer is under 4 pixels from
   where it was pressed (whole pixels, the larger of across and down), the
   mark under the pointer is clicked, after the drag has ended (so after a
   `paper-dragstop`, if it moved 2 or 3 pixels). The page itself, or a mark
   without a link, does nothing.
2. **Following a link** (a link is a page id, a comma list of them, or one
   of four words):
   - `#next`, `#prev`: the nearest page after or before this one that the
     day has;
   - `#home`: the first page;
   - `#back`: the page before this one in the page stack;
   - a page id: that page; from a list, the first the day has.
   The turning sound (the sound set's `turnpage`, `paper-turnpage` here)
   plays before the page is looked up, except for a page id the day does
   not have, which is silent. The rulebook never uses `#home` or `#back`
   (its corner names the page `home`).
3. **The page stack**: page 0 empties it; a page already in it cuts it
   back to that page; any other page is added.
4. **The new page** takes the old one's place: the item's size, picture,
   drag shadow and marks change, its position does not. The rulebook keeps
   its page when it is closed and opened again.
5. **The rule texts** (`$Rule0` to `$Rule9` on "Basic Rules"): the day's
   rule table gives `Rule0` the first rule of the day's list, and so on;
   the text is that rule's fact in `Facts.xml`. Day 1 has two; the other
   eight marks have no text and are left out.
6. **The region pages**: title, seals sheet, passport cover at half size,
   the cities, the "issuing city" picture; Arstotzka has its districts
   instead of seals. The cities and districts are lists in `Facts.xml`,
   each name through its language table, one per line. A picture at a
   `scale` other than 1 is scaled without blending.
7. **The booth page** has no booth upgrades on day 1: only its picture and
   corners. The **last** page has no `next` corner.

Day 1 has 12 pages: contents, basic, map, seven regions, booth, last.

**Checks planned:** unit tests (links, the stack, the rule names, the
expanded facts, scaling); `boothscreen.py` extended with a walk through
all twelve pages by every kind of link, a click that moves 3 pixels, a
drag of 5 that must not turn the page, clicks on nothing, closing and
reopening on the same page; the page number and stack compared every
frame and each page byte for byte; a new step 1k in the browser check; a
look in the app's pane.

## 4d: How to try it

From the project folder:

```
python -I scripts/build_web.py
python -I scripts/serve.py 8080
```

Then open `http://localhost:8080/?page=day`, click "Click to start", wait
for the black card to fall (about 6 seconds) and drag the rulebook from its
slot on the console onto the desk. Then:

1. **Click "Basic Rules"**: a page-turning sound, and the page shows two
   rules on the left, "Entrant must have a passport" and "Arstotzkan
   citizens only". The other eight places are empty bars.
2. **Click the folded corner at the bottom right**: the next page, the map,
   with eight dark name buttons. The corner at the bottom left goes back a
   page.
3. **Click a country** (for example Kolechia): its page, with its name, two
   round seals, its passport cover and three issuing cities. Arstotzka
   shows its eight districts instead of seals. "United" and "Federation"
   are two buttons to the same page.
4. **Click the bookmark at the top left**: the contents page again.
5. **"Booth Info"**: a drawing of the booth and "No upgrades installed". The
   page after it is the last one ("PROPERTY OF M.O.A."), which has no
   corner at the bottom right.
6. **Drag by a corner or a button** instead of clicking (4 pixels or more):
   the book moves and the page does not turn.
7. **Close the book** (drag it over the counter, let go) **and open it
   again**: it is still on the page you left.

There are 12 pages in all: contents, basic rules, map, seven countries,
booth, last. The bulletin and the transcript are not there yet (4e).

## 4d: What was built

- `port/core/src/booth_paper.rs` (new): a paper with pages: what each link
  does, which page is shown, the page stack, the turning sound, and every
  page laid out when the paper is made.
- `port/core/src/facts.rs` (new): a paper's facts from `Facts.xml`, with the
  nations, cities and districts filled in, and the day's rule table.
- `port/core/src/paper.rs`: pictures named by a fact, a mark's `scale`.
  `picture.rs`: a picture scaled without blending.
- `port/core/src/desk.rs`: a click is reported with the mark it hit; another
  page can take the open one's place. `day.rs`: the rulebook made from these.
- The start pack: 22 more pictures (six page pictures, two corners, the
  issuing-city note, six seal sheets, seven passport covers).
- `scripts/reference/rulebook.py`: the same in Python; `boothscreen.py`: a
  walk through all twelve pages, 1,750 frames, 12 new pictures.
- The browser check: step 1k, and an optional part (`day` or `rest`), so
  that two halves can run at the same time.

## 4d: Decisions (mine, reversible)

- **All pages are laid out when the paper is made** (`DESIGN.md`, "Decided
  by me"). Papers with something random on a page must not do this.
- **The browser check can be run in two parts** with a browser each.
  Without a part it runs everything in one go, as before.

## 4d: Checks

- `cargo test -p pp_core` (with `CARGO_HOME` set to `.cargo-home`): **114
  unit tests** (6 new: the links, the page stack, a missing page, the
  expanded facts, the rule table, half-size scaling), and the earlier
  screens still identical to their references.
- `tests/day.rs` against `boothscreen.py` (`extracted/previews/m4d`):
  **1,750 frames** (new: the page number and the page stack every frame),
  **104 sound starts**, **29 pictures** byte for byte (12 new: the eleven
  pages after the contents, and the book opened again). Passed at the first
  run. Three deliberate faults, one at a time, each made it fail: the stack
  not cut (frame 1305), the click distance 6 for 4 (`page_impor`), the
  half-size covers drawn whole (`page_kolechia`).
- The Python reference and the port were written by the same reader from the
  same code, so this shows they agree, not that the reading is right.
- The browser check in headless Edge, both parts at the same time
  (`... web_offline_check.mjs 8080 day`, 2 min 44 s, and `... 8080 rest`,
  3 min 43 s): **both passed at the first run**. Step 1k, with real mouse
  events: the rulebook opened on the desk, "Basic Rules", the next corner
  (the map), "Kolechia" and the bookmark clicked, each page identical to
  the reference but for the cursor and the blinking button;
  `paper-turnpage` started four times.
- A look in the app's browser pane: the day started and the rulebook lay at
  its dock. Dragging did not work there (below).

## 4d: Measurements

- WebAssembly 26,585,988 bytes (19,772 more than 4c); start pack 2,196,461
  bytes (87 files).

## 4d: Findings (by the code; nothing compared with the game)

- **The turning sound comes before the page is looked up**: `#next` with no
  page after it would still sound. It cannot be reached in the rulebook,
  whose corners are left out where there is no page.
- **A click may move up to 3 pixels**, and at 2 or 3 the book also moves
  with the hand: the page then turns with the drag's own sounds as well.
- **The rulebook keeps its page** when closed, for the whole day.
- **No page in `Papers.xml` has a `#back` or `#home` link** (searched).
  The stack is kept all the same; whether code uses `#back` was not looked
  up.
- **No key turns a page**: `Paper.flipPageIfPossible` and
  `goPrevPageIfPossible` exist, but no direct call to them was found in the
  decompiled code (a call through a table of functions would not show).

## 4d: Not tested

- **By the user.**
- Against the running game: the pages' look, the order of the sounds.
- `#back` and `#home` on a real page (unit tests only).
- Pages of later days (documents, confiscation, booth upgrades, the tabs):
  their drawn pictures and empty pictures are not built.
- Firefox; Chrome by hand; the sounds by ear.
- Dragging and clicking by hand in the app's pane (below).

## 4d: Dead ends and failures

- **The app's pane still cannot drag**, as in 4c: even with the pane shown,
  the page ran far below full speed (the opening card was still up after
  17 seconds), and the pane's drag pressed and let go without the game
  taking it. Two attempts, then left to the headless check. The likely
  cause is that the app's window was not in view (not checked).
- The reference's script first clicked 4 pixels beside the book's true
  place after its two small drags (the slide after letting go was
  forgotten); the clicks still hit, and the place was corrected.

## 4e: The plan (2026-12-22, written before building)

**Read first, whole functions:** `BoothEnv.addBulletinForDay`,
`getTranscriptPageCount`, `getTranscriptFactPath`, `getLocalizedText`,
`getRemappedFactId`; `BoothEngine.addNewEnvPapers`;
`Booth.engine_onPapersAdded` again; `DeskItem.moveDepthToTop`,
`startCustomDrag`, `startRevealAnim`; `Ent.orderChildToEnd`,
`Trunk.treeReact`; `Settings.formatDate`; of the `Day` constructor the
bulletin; of the `Paper` constructor the first half (the reveal, the
closed picture).

**What happens, by the code:**

1. **Three papers on day 1**, made in the order of their names: Bulletin,
   Rules, Transcript. Then the rulebook and after it the bulletin are moved
   to the top, so the drawing order is transcript, rulebook, bulletin.
2. **The bulletin lies open on the desk** (`ondesk:120,2`: its page at
   (298, 2) in the booth). It has a dock too: dragged over the counter it
   closes, and let go there it goes home (42, 170).
3. **The transcript lies closed at its dock** (71, 171). Its one page has no
   text until somebody speaks (milestone 5), and no link.
4. **Which paper is on top.** Input asks the topmost paper first; the first
   one under the pointer sets the cursor and takes the press. A pressed
   paper goes to the top. The sound `paper-totop` plays only if it was on
   top already, so grabbing a paper from below is silent.
5. **The bulletin's pages on day 1**, from `Days.csv`: the notice, two
   lessons (`passporttut`, `boothtut`) and the news, numbered 1/4 to 4/4.
   - The notice's text is `BULLETIN0` inside the template
     `bulletin_default` of `Text.xml`, with the date in the long form
     (`1982.11.23`). `{SPLITHERE}` would cut it into two pages.
   - The page also has the date again, the page number, and on the last
     notice page the Ministry of Admission's seal at half strength.
   - The news page has three headlines, each named by its place in the
     day's list (`News0` to `News2`) and a divider after each.
6. **The headlines** (`news-txt-format.md`): the day's own articles
   (`FIRST_DAY`, two on day 1), sorted, then fillers drawn at random until
   there are three ids. So on day 1 the third headline is one of four
   filler words, by the seed.
7. **The seed.** The game picks a master seed at its start; a new game plays
   with the second story seed drawn from it (`run-and-seeds.md`). The port
   does the same: random at each start, or `&seed=N` in the page address
   (decided 2026-10-17). It decides only the third headline so far.

Left out on purpose: the bulletin's return to its dock when the first
traveler is called (milestone 5), criminals' photos (later days), the
transcript's lines (milestone 5).

**Checks planned:** unit tests (the table and tree readers, the sort, the
seeds, the bulletin's facts); `boothscreen.py` with all three papers and
new moves: the bulletin clicked from under the rulebook and read to its
end, its dock, the transcript opened; the drawing order and every paper's
place, page and state compared every frame; the news compared with
`news.py` for many seeds; a new step 1l in the browser check.

## 4e: How to try it

From the project folder:

```
python -I scripts/build_web.py
python -I scripts/serve.py 8080
```

Then open `http://localhost:8080/?page=day`, click "Click to start" and wait
for the black card to fall (about 6 seconds). Then:

1. **The bulletin lies open on the desk**: a white sheet, "Arstotzka,
   Ministry of Admission, Official Bulletin", dated 1982.11.23, with a red
   seal and "1/4" at the bottom.
2. **Click its folded corner at the bottom right**: page 2 is about
   passports, page 3 shows the booth, page 4 has three headlines. The
   bottom left corner goes back.
3. **Reload the page a few times and look at page 4**: the first two
   headlines stay, the third changes between The Weather, Sports, Politics
   and Entertainment. With `?page=day&seed=12345` in the address it is
   always The Weather.
4. **Drag the rulebook onto the desk**: it lies over the bulletin. Click the
   bulletin's corner that still shows below it: the bulletin comes to the
   front and turns.
5. **Drag the bulletin over the counter and let go**: it closes and goes to
   its slot, left on the console.
6. **The transcript** is the speaker grille in the middle of the console:
   drag it onto the desk and it opens as a pale blue sheet, "AUDIO
   TRANSCRIPT", empty until somebody speaks (milestone 5).

## 4e: What was built

- `port/core/src/day_papers.rs` (new): the day's three papers, their drawing
  order, who is asked about the pointer first, moving to the top.
- `port/core/src/bulletin.rs` (new): what a day's bulletin says.
  `news.rs`: the headlines, with the game's own sort. `days.rs`: the table
  `Days.csv`. `tabtree.rs`: the indented text files. `seeds.rs`: from the
  master seed to a day's generators. These read every story day; only day 1
  is shown so far.
- `booth_paper.rs`, `desk.rs`, `paper.rs`: a paper that starts open on the
  desk, the `paper-totop` sound only from the top, renamed facts, the seal,
  the transcript's page count.
- `game.rs`, `port/web`, `index.html`: the master seed, random at each start
  or `&seed=N`. The console's date and the bulletin's follow the player's
  date format (read when the day starts).
- The start pack: `Days.csv`, `News.txt`, `Emblems.xml`, two texts, 11
  pictures.
- `scripts/reference/daypapers.py` (new); `rulebook.py` made general
  (`DeskBook`); `boothscreen.py`: 2,100 frames, eight new pictures, drawn on
  several processor cores (15 s; one after another it had grown to minutes).
- `port/core/tests/bulletin.rs` (new); the browser check's step 1l.

## 4e: Decisions (mine, reversible)

- **The tables are read from the game's files now, but day 1's rules stay a
  constant** until milestone 5, which needs the carried-over rows too.
- **The seed is not shown anywhere yet.** To repeat a run, give one in the
  address.

## 4e: Checks

- `cargo test -p pp_core`: **119 unit tests** (5 new) and the earlier
  screens still identical.
- `tests/day.rs` against `boothscreen.py` (`extracted/previews/m4e`):
  **2,100 frames** (new: all three papers in drawing order, each with its
  place, placement, state, drag, shadow, page and page stack), **123 sound
  starts**, **37 pictures** byte for byte. Passed at the first run.
- `tests/bulletin.rs` against `daypapers.py`: **1,240 bulletins** (31 story
  days, 40 master seeds, the three date formats): the pages, every text and
  the headlines' names.
- Three deliberate faults, one at a time, each caught: a paper that does not
  rise, `paper-totop` on every press, an ordinary sort of the headlines
  (day 2's two would change places).
- The browser check in headless Edge, both parts at once: **both passed at
  the first run** (3 min 9 s and 2 min 49 s). Step 1l: the bulletin clicked
  from under the rulebook, read to its news page, and the rulebook brought
  back to the top, each identical to the reference but for the cursor and
  the blinking button. (After that run one line changed that only touches
  days without a notice; the build was not made again.)
- As before, the reference and the port come from the same reading of the
  code. The headline choice, the seeds and the sort had been checked in
  earlier steps; of these only the story seed was compared with the game.

## 4e: Measurements

- WebAssembly 26,618,070 bytes (32,082 more than 4d); start pack 2,239,136
  bytes (101 files).

## 4e: Findings (by the code; nothing compared with the game)

- **Dates are written in the long form unless the short one is asked for**:
  the notes had it the wrong way round (corrected the same day in its own
  commit, `fact-values.md`). Day 1's bulletin says 1982.11.23, the console
  82.11.23.
- **Grabbing a paper that lies under another is silent**; only one already
  on top makes the `paper-totop` sound.
- **A day without a notice** (day 12 is one) has a bulletin that starts at
  its news page.

## 4e: Not tested

- **By the user.** Against the running game.
- By hand in the app's pane (it does not take drags, 4c and 4d).
- The other days' bulletins on screen: only their texts were compared, and
  their pages' pictures are not in the pack.
- The bulletin with another date format on screen; Firefox; the sounds by
  ear.

## 4e: Dead ends and failures

- The new bulletin test failed twice at first, neither time because of the
  port's texts: the tests' own JSON reader did not decode `\n`, and the port
  left out a fact that the game sets on days without a notice and nothing
  shows. Both fixed.

## 4f: The plan (2026-12-22, written before building)

**Read first, whole functions:** the `StampBar` and `Stamp` constructors
(their timings from the instructions, `decompiled/stamp_run1.txt`, because
the decompiler drops them), all their other functions, `BarPiecesEnt`,
`Booth.onApplyStampInk`, `applyStampInk`, `react`, `onCallingNextTraveler`,
`app.State.apply`, `runInterpFuncs` and `app.Interp.seg`.

**Two things move to milestone 5**, because nothing can show them yet:

- **The clock.** It stands at 6:00 until the first traveler is called, and
  that call starts it (`onCallingNextTraveler`, which also sends an untouched
  bulletin home and closes the stamp bar).
- **Ink on a page.** Only papers from the traveler take ink
  (`desk-pictures.md`, "Stamp ink"). None of day 1's three papers does, so a
  stamp makes its sound and leaves nothing. The place where the ink would
  land is worked out and compared already.

**What happens, by the code:**

1. **The bar** (280 wide) shows its left 10 pixels at the desk's right edge.
   A click on it opens it: x to 290 in 0.75 s with a small bounce,
   `stampbar-open`. Another click closes it: x to 560 in 0.6 s,
   `stampbar-close`.
2. **When it takes clicks**: not while it starts to move. Opening, from a
   quarter of the way; closing, from half of it. (`booth-screen.md` said
   that the closed bar takes no input: wrong, it could never be opened.)
3. **Where it takes them**: on its top piece where the picture is not empty,
   on its middle piece, and right of its left edge even beyond the screen;
   not on its bottom piece. The tab can be hit anywhere in the desk's last 10
   pixels.
4. **The stamps**, `Denied` at 40 and `Approved` at 160 in the bar, are asked
   before the bar. A press on a stamp that is up: it goes down in 0.1 s, first
   the whole stamp by 15 pixels, then its handle by 10; `stamp-down` at a
   tenth of that time, the ink at six tenths. It stays down for 1 s and comes
   up in 0.2 s, the handle first; `stamp-up` at a fifth of that time.
5. **The order**: the bar is asked before the papers and drawn over them and
   the console. It draws its top and bottom pieces, the stamps, then its
   middle piece over the stamps' feet.
6. **Keys**: Tab and Enter open the bar only with a booth upgrade that
   nobody has on day 1.

**Checks planned:** unit tests (functions tied to a blend's progress, a curve
on part of the time, where the bar can be hit); `boothscreen.py` with the bar
opened, clicked too early, both stamps pressed, pressed again while down, and
the bar closed; the bar's place, its input switch, both stamps' places and
the ink points every frame; new pictures; a step 1m in the browser check.

## 4f: How to try it

From the project folder:

```
python -I scripts/build_web.py
python -I scripts/serve.py 8080
```

Then open `http://localhost:8080/?page=day`, click "Click to start" and wait
for the black card to fall (about 6 seconds). Then:

1. **The grey edge with an arrow** at the right of the desk is the stamp bar.
   Click it: with a scraping sound it slides out to the left, bounces a
   little and shows a red stamp, DENIED, and a green one, APPROVED.
2. **Click a stamp**: it drops, thumps, stays down for a second and comes up
   with a second sound. A click while it is down does nothing.
3. **Nothing is printed on the papers**: only papers a traveler hands over
   take ink, and there is no traveler yet (milestone 5).
4. **Click the bar itself**, for example between the two stamps: it slides
   back.
5. **The clock stays at 6:00.** It starts when the first traveler is called
   (milestone 5).

This completes the booth without travelers (milestone 4).

## 4f: What was built

- `port/core/src/stamp_bar.rs` (new): the bar, where it can be hit, its two
  stamps, their sounds, where each ink lands.
- `port/core/src/stater.rs`: a function tied to a share of a blend, and a
  curve that runs in only a part of it.
- `port/core/src/day.rs`: the bar in place of its still picture, asked before
  the papers.
- The start pack: five pictures (the stamp's handle, two feet, two inks).
- `scripts/reference/stampbar.py` and `stater.py` (new; the second moved out
  of `boothscreen.py`); `boothscreen.py`: 2,450 frames, six new pictures.
- The browser check's step 1m.

## 4f: Decisions (mine, reversible)

- **The clock and the ink on a page moved to milestone 5** (`DESIGN.md`,
  "Decided by me"): nothing on day 1's empty booth can show them.

## 4f: Checks

- `cargo test -p pp_core`: **120 unit tests** (1 new) and the earlier
  screens still identical.
- `tests/day.rs` against `boothscreen.py` (`extracted/previews/m4f`):
  **2,450 frames** (new every frame: the bar's state, place and whether it
  takes input, both stamps' states and places, the inks so far), **130 sound
  starts**, **43 pictures** byte for byte. Passed at the first run that
  compiled.
- Three deliberate faults, one at a time, each caught: the closing bar taking
  input later (0.6 for 0.5), the ink landing later (0.7 for 0.6), the bar's
  middle piece not drawn.
- The browser check in headless Edge, both parts at once: **both passed at
  the first run** (3 min 51 s and 3 min 5 s). Step 1m: the bar opened from
  its edge and closed again, each identical to the reference but for the
  cursor and the blinking button; a stamp pressed; all four sounds started.
- As before, the reference and the port come from the same reading.

## 4f: Measurements

- WebAssembly 26,630,269 bytes (12,199 more than 4e); start pack 2,244,165
  bytes (106 files).

## 4f: Findings (by the code; nothing compared with the game)

- **A stamp stays down for a full second**, so stamping twice with the same
  stamp takes about 1.3 seconds.
- **The ink lands early in the press** (at 0.06 s), before the handle is
  down.
- **The bar's bottom piece does not take clicks**: a click there reaches the
  paper under it.
- **The closed bar takes clicks after half of its way back**, the opening one
  after a quarter. `booth-screen.md` said that the closed bar takes none;
  corrected.

## 4f: Not tested

- **By the user.** Against the running game.
- The stamp pressed down in the browser build: the headless page draws about
  once a second, too seldom to catch it. Its sounds were seen to start; its
  pictures were compared in `tests/day.rs`.
- Firefox; Chrome by hand; the sounds by ear.

## 4f: Dead ends and failures

- The decompiler drops the timings of both constructors (the numbers passed
  on in registers), so they were read from the instructions.
- The reference's first script clicked a stamp where it meant to click the
  bar beside it, so the bar never closed; the click was moved.

## Next: milestone 5

Travelers. Before it is built it needs a plan of its own in
`docs/milestone-5.md`: it was split into 5a and 5b on 2026-11-04
(`PROGRESS.md`, step 16). Left over from this milestone: the clock and what
calling the first traveler does (`Booth.onCallingNextTraveler`), ink on a
page (`desk-pictures.md`, "Stamp ink"; the inks' date, `Stamp`'s
constructor), and the tilt draw of the `Paper` constructor (`DESIGN.md`).
