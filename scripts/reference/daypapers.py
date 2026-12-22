"""The papers on the booth's desk at the start of a story day, milestone 4e
(docs/milestone-4.md, "4e"): the bulletin, the rulebook and the transcript,
and which of them lies on top. Used by boothscreen.py; each paper is a
rulebook.DeskBook.

- what the bulletin says (BoothEnv.addBulletinForDay, the bulletin part of
  the Day constructor): the notice pages from Days.csv in the template of
  Text.xml, the extra pages, the news (news.py), the page numbers, the seal,
  the page mask;
- the group (Booth.papersRootEnt): the drawing order, the order the papers
  are asked about the pointer (last first), moveDepthToTop.

Left out: the transcript's lines (nobody has spoken yet), the criminals'
photos (not on day 1).

    python -I scripts/reference/daypapers.py <assets dir> [master seed] [day]

prints the day's bulletin facts for a new game with that master seed.

    python -I scripts/reference/daypapers.py <assets dir> --all <out.json>

writes every story day's bulletin for 40 master seeds and the three date
formats, for port/core/tests/bulletin.rs.
"""

import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import deskmove  # noqa: E402
import gdate  # noqa: E402
import layout as LAYOUT  # noqa: E402
import news as newsmod  # noqa: E402
import pages  # noqa: E402
import rulebook as rulebookmod  # noqa: E402
import titlescreen  # noqa: E402
from rand import Rand  # noqa: E402
from seeds import Launch, day_seeds  # noqa: E402

LONG_DATES = ("%Y.%m.%d", "%d.%m.%Y", "%m.%d.%Y")
DAY1 = 2445296.5
SPLIT = "{SPLITHERE}"


def new_game_seeds(master, day):
    """The day's generator seeds in a new game: starting one draws the
    second story seed (docs/run-and-seeds.md)."""
    launch = Launch(master)
    launch.load_save()
    return day_seeds(day, launch.story_seed)


def pronoun_case(text):
    """StringUtil.toPronounCase: the first letter, and each after a space,
    in upper case."""
    out, up = "", True
    for ch in text:
        out += ch.upper() if up else ch
        up = ch == " "
    return out


_data = {}


def _load(assets):
    if assets not in _data:
        _data[assets] = newsmod.load(os.path.join(assets, "data")) + (titlescreen.text_items(assets),)
    return _data[assets]


def bulletin(assets, day, master, date_format=0):
    """(facts, fact renames, page mask) of the day's bulletin."""
    lib, table, strings = _load(assets)
    now = gdate.format_date(DAY1 + day - 1, LONG_DATES[date_format])
    text = table.cell(day, "BULLETIN0")
    second = table.cell(day, "BULLETIN1")
    if second:
        text += SPLIT + second
    notices = []
    if text:
        template = "bulletin_default"
        if text.startswith("[NOTICE]"):
            template, text = "bulletin_notice", text[len("[NOTICE]"):]
        notices = strings[template].replace("$content", text).replace("$date", now).split(SPLIT)
    facts = {"NowDate": now}
    for i, notice in enumerate(notices):
        if "[PAGESNOTE]" in notice:
            notice = notice.replace("[PAGESNOTE]", "")
            facts["PagesNote"] = "BulletinPagesNote.png"
        facts["Notice%d" % i] = notice
    facts["Emblem%d" % (len(notices) - 1)] = "BulletinEmblem"
    ids = ["notice%d" % i for i in range(len(notices))]
    extra = table.cell(day, "BPAGES")
    ids += extra.split(" ") if extra else []
    day_news = newsmod.DayNews(lib, table, Rand(new_game_seeds(master, day)["news"]), {}, day)
    if day_news.articles:
        ids.append("news")
        for article in day_news.articles:
            if article.text_for_bulletin is not None:
                facts[article.fact_id] = article.text_for_bulletin
    for i, page in enumerate(ids):
        facts["PageNumber" + pronoun_case(page)] = "%d/%d" % (i + 1, len(ids))
    return facts, day_news.fact_id_remap, "-".join(ids)


class Papers:
    """The day's papers in drawing order (the last is on top)."""

    def __init__(self, assets, lib, pictures, rules, dt, sounds, master, day=1):
        defs = {p.id: p for p in pages.load(assets)}
        self.by_id = {}
        # BoothEngine.addNewEnvPapers: in the order of their names.
        facts, remap, mask = bulletin(assets, day, master)
        self.bulletin_facts = facts
        dock = LAYOUT.DESKTOP["dockPoints"]
        self.by_id["Bulletin"] = rulebookmod.DeskBook(
            assets, lib, pictures, defs["Bulletin"], mask, dt, sounds, dock["bulletin"], ("ONDESK", 120, 2),
            lambda f: facts.get(remap.get(f, f), ""), pages.picture_source(assets, "Bulletin", facts))
        self.by_id["Rules"] = rulebookmod.rulebook(assets, lib, pictures, defs["Rules"], rules, dt, sounds)
        self.by_id["Transcript"] = rulebookmod.DeskBook(
            assets, lib, pictures, defs["Transcript"], "", dt, sounds, dock["transcript"], ("DOCKED",),
            lambda f: "", lambda mark: None if mark.image.startswith("$") else pages.picture_source(
                assets, "Transcript")(mark), transcript_pages=1)
        self.order = [self.by_id[i] for i in ("Bulletin", "Rules", "Transcript")]
        # Booth.engine_onPapersAdded: the rulebook, then the bulletin on top.
        self.to_top(self.by_id["Rules"])
        self.to_top(self.by_id["Bulletin"])

    def to_top(self, paper):
        """DeskItem.moveDepthToTop (no paper is being printed here)."""
        self.order = [p for p in self.order if p is not paper] + [paper]

    def set_frame(self, frame):
        for paper in self.order:
            paper.frame = frame

    def update(self, dt, tick):
        for paper in list(self.order):
            paper.update(dt, tick)

    def react(self, inp):
        """Trunk.treeReact: the children from last to first."""
        for paper in reversed(list(self.order)):
            if paper.react(inp, paper, paper is self.order[-1]):
                self.to_top(paper)

    def draw(self, page):
        for paper in self.order:
            paper.draw(page)

    def state(self):
        out = []
        for paper in self.order:
            s = paper.state()
            out.append([paper.paper.id, s["x"], s["y"], s["placement"], s["state"], s["dragging"], s["shadow"],
                        s["page"], s["stack"]])
        return out


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 1
    if len(argv) == 4 and argv[2] == "--all":
        rows = []
        for n in range(40):
            for day in range(1, 32):
                master, date_format = n * 418_937, n % 3
                facts, remap, mask = bulletin(argv[1], day, master, date_format)
                rows.append({"master": master, "day": day, "format": date_format, "mask": mask,
                             "facts": [[k, v] for k, v in sorted(facts.items())],
                             "renames": [[k, v] for k, v in sorted(remap.items())]})
        with open(argv[3], "w", encoding="utf-8") as f:
            json.dump(rows, f)
        print("%d bulletins -> %s" % (len(rows), argv[3]))
        return 0
    master = int(argv[2]) if len(argv) > 2 else 0
    day = int(argv[3]) if len(argv) > 3 else 1
    facts, remap, mask = bulletin(argv[1], day, master)
    print("pages:", mask)
    for key in facts:
        print("  %-22s %r" % (key, facts[key]))
    print("renames:", remap)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
