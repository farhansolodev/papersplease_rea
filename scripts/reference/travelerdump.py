"""Writes everything booth.py knows about the first travelers of every story
day, for several master seeds: the comparison data of
port/core/tests/travelers.rs (docs/milestone-5.md, "5a1").

    python -I scripts/reference/travelerdump.py <assets dir> <out.json> [master seeds] [travelers a day]

Defaults: 8 master seeds, 8 travelers a day (a day's written travelers and
some of its repeated one). Every day starts with new face and name cyclers,
an empty story and the story seed of a new game. Runs on several processor
cores.
"""

import copy
import json
import os
import sys
from concurrent.futures import ProcessPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import booth as B  # noqa: E402
import person as P  # noqa: E402
from cyclers import FaceCycler, NameCycler  # noqa: E402
from seeds import Launch  # noqa: E402

_env = None


def _start(assets):
    global _env
    _env = B.Env(assets)


def picture_sum(image):
    """FNV-1a (32 bits) over the pixels as red, green, blue, alpha."""
    h = 0x811C9DC5
    for p in image.px:
        for b in ((p >> 16) & 255, (p >> 8) & 255, p & 255, p >> 24):
            h = ((h ^ b) * 0x01000193) & 0xFFFFFFFF
    return h


def day(job):
    master, number, count = job
    launch = Launch(master)
    launch.load_save()
    booth = B.Booth(_env, number, launch.story_seed, FaceCycler(launch.face_cycler_seed),
                    NameCycler(_env.names_m, _env.names_f, launch.name_cycler_seeds[0]), date_format_index=master % 3)
    out = []
    for _ in range(count):
        p = booth.make_new_traveler()
        out.append({
            "entry": p.spec.id, "male": p.male, "name": [p.name.first, p.name.last, p.name.male],
            "face": P.spec_text(p.face_spec), "face_sum": picture_sum(p.face.image),
            "age": p.meta.age, "bmi": p.meta.bmi, "height_m": p.height_m, "height_cm": p.height_cm,
            "weight": p.weight, "id_number": p.id_number, "prints": "".join(map(str, p.fingerprints)),
            "vaccines": p.num_vaccines, "contraband": p.contraband_types,
            "criminal": -1 if p.criminal_index is None else p.criminal_index,
            "vars": sorted([k, v] for k, v in p.spec.vars.items() if v is not None),
            "papers": p.spec.initial_papers, "answers": p.spec.responses,
            "groups": [[g[0]] + g[1] for g in p.spec.custom_fact_groups],
            "errors": [e.id for e in booth.applied_errors],
            "invalid": booth.invalid_paths, "confusing": sorted(booth.confusing_paths),
            "wrong": sorted(path for path in booth.facts if booth.find_invalid_fact_path(path)),
            "desk": [[i.id_with_index, i.expiration] for i in booth.paper_infos.values()],
            "bribe": booth.bribe_money,
            "facts": sorted([path, f.text or "", f.localized or ""] for path, f in booth.facts.items()),
            "next": copy.copy(booth.rand).next_int(),
        })
    return {"master": master, "day": number, "format": master % 3, "travelers": out}


def main():
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    masters = int(sys.argv[3]) if len(sys.argv) > 3 else 8
    count = int(sys.argv[4]) if len(sys.argv) > 4 else 8
    jobs = [(12345 + 1_000_003 * n, number, count) for n in range(masters) for number in range(1, 32)]
    with ProcessPoolExecutor(max(1, (os.cpu_count() or 2) - 2), initializer=_start, initargs=(sys.argv[1],)) as pool:
        rows = list(pool.map(day, jobs, chunksize=4))
    with open(sys.argv[2], "w", encoding="utf-8") as f:
        json.dump(rows, f)
    print("%d travelers -> %s" % (sum(len(r["travelers"]) for r in rows), sys.argv[2]))


if __name__ == "__main__":
    main()
