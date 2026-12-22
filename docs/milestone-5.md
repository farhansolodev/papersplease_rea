# Milestone 5: the first travelers

Milestone 5 (`DESIGN.md`, "Milestones") is day 1 played with the booth's
rules: travelers come in, speak and hand over papers; they are stamped and
given back; mistakes bring a citation; the day ends by the clock. On
2026-11-04 the user chose to plan milestones 4 and 5 at once and gave the
go-ahead for the parts 5a (travelers arrive) and 5b (judging day 1)
(`PROGRESS.md`, step 16). Each is several builds, split on 2026-12-22 so that
every build can be tested fully:

| Part | What it gives | State |
|---|---|---|
| **5a1** | Who comes: every traveler of every story day worked out in Rust, with their papers' facts and errors. Nothing new on the screen | **Built 2026-12-22** (below) |
| 5a2 | Calling the first traveler: the border's booth button, the clock, the bulletin going home, the booth's states up to somebody standing at the window | Not started |
| 5a3 | The person in the window and what they say, the transcript | Not started |
| 5a4 | Papers from the slot onto the counter, read on the desk, given back | Not started |
| 5b1 | Ink on a passport; approve or deny; the traveler leaves | Not started |
| 5b2 | Citations, the console's count, the day's end | Not started |

The state of 5a2 and later is a suggestion of mine; their readings may move
things between them.

## 5a1: The plan (2026-12-22, written before building)

The Python reference for this has been compared with the running game: the
44 travelers of its two test runs (days 1 to 4 and day 20, master seed 12345)
agree in entry, nationality, purpose, papers and errors
(`comparing-with-the-game.md`). So this build has a firmer base than the
screens: the port is written from the docs and checked against that
reference.

**What is built**, one Rust module for each layer:

| Module | What | Doc |
|---|---|---|
| `haxemap.rs` | The game's hash tables, whose walking order decides some draws | `haxe-maps.md` |
| `rand.rs` | The shuffled orders that shuffle again on each round | `traveler-build.md` |
| `cyclers.rs` | Which face and which name come next | `traveler-build.md` |
| `facts.rs` | The whole of `Facts.xml`: documents, facts, links between them, nations, purposes | `facts-xml-format.md` |
| `script.rs` | Conditions, and the entries of `Travelers.txt` turned into a specification; the day's list | `travelers-txt-format.md`, `days-csv-format.md` |
| `errors.rs` | `Errors.txt`, which error a traveler gets | `errors-txt-format.md` |
| `values.rs` | Wrong names, letters, numbers, prints | `value-helpers.md` |
| `faces.rs` | The face picture (its height gives the person's height) | `faces.md` |
| `person.rs` | The person | `traveler-build.md` |
| `booth_env.rs` | The booth's papers and facts, and the making of a traveler | `traveler-creation.md`, `papers-on-desk.md`, `fact-values.md` |

**Not in this build:** what is said (`speech.md`), the operations of a
traveler's answers, saved story facts from earlier days (none on day 1).

**Checks planned:** unit tests for each layer's own rules; the reference
writes the first travelers of all 31 story days for several master seeds,
and `tests/travelers.rs` compares everything about each one: entry,
variables, papers, face, name, numbers, errors, wrong facts, every fact of
every paper, and the generator's next number (which shows that exactly as
many draws were made); face pictures pixel by pixel; deliberate faults.

## 5a1: How to try it

There is nothing new to see in the browser. The comparison can be run from
the project folder in PowerShell (the first two commands make its data,
about a minute and a half; the third says "1550 travelers of 155 days as in
the reference"):

```powershell
python -I scripts/build_assets/build_pack.py
```

```powershell
python -I scripts/reference/travelerdump.py extracted/art/assets extracted/previews/m5a/travelers.json 5 10
```

```powershell
$env:CARGO_HOME = "$PWD\.cargo-home"; cargo test --manifest-path port/Cargo.toml -p pp_core --test travelers -- --nocapture
```

## 5a1: What was built

The modules of the plan, `port/core/tests/travelers.rs`, the reference's
`travelerdump.py`, and in the start pack seven data files, 24 face sheets
and keys, the face palette and four texts. The screen does not use any of it
yet.

## 5a1: Checks

- `cargo test -p pp_core`: **136 unit tests** (16 new); the earlier screens
  and the bulletins still identical.
- `tests/travelers.rs`: **1,550 travelers** (five master seeds, 31 days, ten
  a day) equal in everything the plan lists. A smaller run of 248 passed at
  the first try. They cover 139 entries, 97 kinds of error, 119 travelers
  with a confusing fact and 35 criminals.
- Deliberate faults, one at a time: how long errors do not repeat, the face
  colours, the order of the letters to change, the order of the letter sets:
  each caught. **One was not caught**: walking a paper's facts in the file's
  order instead of the hash order. With the game's data both orders make the
  draws in the same order, so nothing can show it.
- The browser check with the larger pack: the day page passed. The other half
  failed twice for reasons outside the build, then passed on its third run
  (below).

## 5a1: Measurements

- WebAssembly 26,640,884 bytes (10,615 more than 4f); start pack 2,474,581
  bytes (138 files).

## 5a1: Not tested

- Against the running game directly: the reference was, for 44 travelers and
  five kinds of detail (above). Faces, names, numbers and the facts' values
  are not in the game's logs.
- Dates in the long form in those facts (corrected the same day,
  `fact-values.md`): code reading only.

## 5a1: Dead ends and failures

- The browser check's second half: run 1 "page did not answer in 40 s" while
  heavy tests ran beside it (probably the cause, not shown); run 2 "fetch
  failed" because my own script stopped the server during it; run 3, alone,
  passed. Do not run the browser check beside other heavy work.

## Next: 5a2

Calling the first traveler: the border's booth button, the clock, the
bulletin going home (`Booth.onCallingNextTraveler`), the booth's states from
`entering` on (not read yet: `booth-screen.md`, "Not read yet").
Before travelers speak (5a3): apply the English pack's changes to
`Travelers.txt` and `Facts.xml` in the pack (decided 2026-10-17, `DESIGN.md`;
`scripts/reference/locpack.py`), and to the reference's data with it.
