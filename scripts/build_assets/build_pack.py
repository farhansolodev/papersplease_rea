"""Builds the start pack: one file holding the game files the browser build
loads at the start (docs/DESIGN.md, "Loading and caching"; milestone 1a).

    python -I scripts/build_assets/build_pack.py [out file]

The default output is build/assets/start.pack (gitignored: it holds game
assets, CLAUDE.md rule 1). scripts/build_web.py calls build() and gives the
pack a fingerprinted name.

Pack format (all numbers little-endian), read by port/core/src/pack.rs:

    "PPK1"                      4 bytes
    count                       u32
    count x entry:  name length u16, name (UTF-8), offset u32, size u32
    the files' bytes, one after another; an offset counts from the start of
    this data area

Milestone 1a puts in: the twelve font files and their sheets (PNG kept as
PNG; the core decodes them), data/Fonts.xml, and strings.json with the one
text the font code needs, wrap_hyphen. Milestone 1b adds the title screen's
pictures as pictures/<file name> (PICTURES) and its three texts to
strings.json (STRINGS). Milestone 3a adds the two cursor pictures and
data/Sounds.xml (DATA), which the game's speaker reads (Sounds.xml is not
changed by the English pack). Milestone 3b adds the settings screen's
header and button icons and its texts. Milestone 3c adds data/Intro.xml, the
five pictures it names as pictures/intro/<file name>, and the NEXT text. The
English pack can replace Intro.xml's captions, but none of its 23 changes is
in that file (checked 2026-11-04 with scripts/reference/locpack.py), so the
file goes in as it is. Milestone 4a adds the day screen's pictures (the
booth's and the border scene's background and booth button) and the texts
of the desk hint and the long date (`date_verbose`, `month_1` to 12,
`day_1` to 31; none is changed by the English pack, docs/language-pack.md).
Milestone 4b adds the pause screen's red button and confirm box pictures and
its four texts (PAUSED, RESUME, MAIN MENU, CANCEL).
Milestone 4c adds data/Papers.xml and data/Facts.xml (the rulebook's
definition and its page mask; the English pack changes no text of the
rulebook's contents page, and none of Facts.xml's <rulebook>) and the
rulebook's closed picture, contents page, dot and two corner pictures as
pictures/papers/<file name>.
Milestone 4d adds the pictures of the rulebook's other pages of day 1: the
page pictures, the home and previous corners, the seal sheets, the passport
covers and the issuing-city note (the English pack changes none of the
texts on them: its two changes in Facts.xml are the words for Gender and
district).
Milestone 4e adds the bulletin's and the transcript's pictures of day 1, the
Ministry of Admission's seals with data/Emblems.xml, data/Days.csv and
data/News.txt, and the two bulletin templates (the English pack changes
none of these: checked against its 23 changes, docs/language-pack.md).
Milestone 4f adds the stamps' and their inks' pictures.
Milestone 5a1 adds what travelers are made from: data/Travelers.txt,
Errors.txt, UpperCase.txt, NamesM.txt, NamesF.txt, Faces.xml and Bodies.xml,
the face sheets with their keys and the face palette, and four texts.
Some of the English pack's changes are in Travelers.txt and Facts.xml
(docs/language-pack.md). They are NOT applied yet; docs/milestone-5.md, "Next".
The English language pack is NOT
applied here: of the 23 texts it changes none is in Text.xml, so Text.xml
strings are the same with or without it (docs/milestone-1.md). Files it does
change (Travelers.txt, Facts.xml, Endlesses.xml) need it applied
(scripts/reference/locpack.py) when they go into a pack.
"""

import json
import os
import re
import struct
import sys
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ASSETS = os.path.join(ROOT, "extracted", "art", "assets")
DEFAULT_OUT = os.path.join(ROOT, "build", "assets", "start.pack")
NATIONS = ["Obristan", "Antegria", "Republia", "UnitedFed", "Impor", "Kolechia", "Arstotzka"]
PICTURES = ["Title.png", "PushButton.png", "SettingsButton.png", "CursorArrow.png", "CursorHand.png",
            "ScreenHeader.png", "SettingButtonOn.png", "SettingButtonOff.png", "SettingButtonPlus.png",
            "SettingButtonMinus.png",
            "intro/Intro0.png", "intro/Intro1.png", "intro/Intro2.png", "intro/Intro3.png", "intro/Arstotzka.png",
            "Shutter.png", "Counter.png", "ConsoleUnder.png", "Console.png", "ClockPin.png",
            "ShutterSwitchDown.png", "ShutterSwitchUp.png", "Desk.png", "StampBarTop.png", "StampBarMid.png",
            "StampBarBot.png", "CheckpointBack.png", "OuterBooth.png",
            "PushButtonRed.png", "ConfirmBox.png",
            "papers/RulesOuter.png", "papers/RulesInnerHome.png", "papers/RulesTocDot.png",
            "papers/RulesGoHomeBase.png", "papers/RulesGoNext.png",
            "papers/RulesGoHome.png", "papers/RulesGoPrev.png",
            "papers/RulesInnerBasic.png", "papers/RulesInnerMap.png", "papers/RulesInnerRegion.png",
            "papers/RulesInnerRegionArstotzka.png", "papers/RulesInnerBooth.png", "papers/RulesInnerLast.png",
            "papers/RuleIssuingCity.png"] + \
           ["papers/DiploSeals%s.png" % n for n in NATIONS if n != "Arstotzka"] + \
           ["papers/PassportOuter%s.png" % n for n in NATIONS] + \
           ["papers/%s.png" % n for n in (
               "BulletinOuter", "BulletinInner", "BulletinInnerPassportTut", "BulletinInnerBoothTut",
               "BulletinInnerNews", "BulletinGoNext", "BulletinGoPrev", "NewsDivider",
               "TranscriptOuter", "TranscriptInner")] + ["EmblemsMOA.png"] + \
           ["StampTop.png", "StampBotApproved.png", "StampBotDenied.png", "InkApproved.png", "InkDenied.png"] + \
           ["faces/Sheet%s%s.png" % (s, k) for s in ["M%d" % n for n in range(7)] + ["F%d" % n for n in range(5)]
            for k in ("", "p")] + ["FacePalette.png"]
STRINGS = ["wrap_hyphen", "menu_story", "menu_endless", "created_by",
           "menu_settings", "menu_done", "menu_fullscreen", "menu_nudity", "menu_easy", "menu_easytip",
           "menu_dateformat", "menu_music", "menu_sound", "menu_next",
           "booth_dragdocs", "date_verbose",
           "menu_paused", "menu_resume", "menu_mainmenu", "confirm_cancel",
           "bulletin_default", "bulletin_notice",
           "env_typochars", "env_lettermale", "env_letterfemale", "env_noalias"] + ["month_%d" % n for n in range(1, 13)] + ["day_%d" % n for n in range(1, 32)]
DATA = ["Sounds.xml", "Intro.xml", "Papers.xml", "Facts.xml", "Emblems.xml", "Days.csv", "News.txt",
        "Travelers.txt", "Errors.txt", "UpperCase.txt", "NamesM.txt", "NamesF.txt", "Faces.xml", "Bodies.xml"]


def text_item(text_xml, item_id):
    """The text of one <item id="..."><t>...</t></item> in Text.xml."""
    root = ET.fromstring(text_xml)
    for item in root.iter("item"):
        if item.get("id") == item_id:
            return item.find("t").text or ""
    raise KeyError(item_id)


def files():
    """(name in the pack, bytes) in a fixed order."""
    out = []
    fonts_xml = open(os.path.join(ASSETS, "data", "Fonts.xml"), "rb").read()
    out.append(("data/Fonts.xml", fonts_xml))
    names = sorted(set(ET.fromstring(fonts_xml.decode("utf-8")).iter("font")), key=lambda n: n.get("file"))
    for node in names:
        base = node.get("file")
        fnt = open(os.path.join(ASSETS, "fonts", base + ".fnt"), "rb").read()
        out.append(("fonts/" + base + ".fnt", fnt))
        for page in re.findall(rb'<page [^>]*file="([^"]+)"', fnt):
            out.append(("fonts/" + page.decode(), open(os.path.join(ASSETS, "fonts", page.decode()), "rb").read()))
    seen, unique = set(), []
    for name, data in out:                      # a file shared by two ids is stored once
        if name not in seen:
            seen.add(name)
            unique.append((name, data))
    for name in PICTURES:
        unique.append(("pictures/" + name, open(os.path.join(ASSETS, name), "rb").read()))
    for name in DATA:
        unique.append(("data/" + name, open(os.path.join(ASSETS, "data", name), "rb").read()))
    text_xml = open(os.path.join(ASSETS, "data", "Text.xml"), encoding="utf-8").read()
    strings = {key: text_item(text_xml, key) for key in STRINGS}
    unique.append(("strings.json", json.dumps(strings, ensure_ascii=False).encode("utf-8")))
    return unique


def build():
    entries = files()
    head = b"PPK1" + struct.pack("<I", len(entries))
    table, data, offset = b"", b"", 0
    for name, blob in entries:
        raw = name.encode("utf-8")
        table += struct.pack("<H", len(raw)) + raw + struct.pack("<II", offset, len(blob))
        data += blob
        offset += len(blob)
    return head + table + data


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_OUT
    os.makedirs(os.path.dirname(out), exist_ok=True)
    blob = build()
    with open(out, "wb") as f:
        f.write(blob)
    print(f"{len(files())} files, {len(blob):,} bytes -> {out}")


if __name__ == "__main__":
    main()
