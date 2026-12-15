"""S4 spike: reference scan over the fixtures + anonymization check. Throwaway, not T1 code.

Implements the scan semantics RECOMMENDED in docs/spikes/S4-steam-fixtures.md and compares
the result with expected.json. Usage: python -I check_fixtures.py   (exit 0 = all pass)
"""
import json, os, re, shutil, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
TOKEN = re.compile(r'"((?:[^"\\]|\\.)*)"|([{}])')


def parse_vdf(text):
    """Minimal text-VDF parser (spike only): nested dict, last key wins."""
    stack, cur, key = [], {}, None
    for m in TOKEN.finditer(text):
        s, brace = m.group(1), m.group(2)
        if brace == "{":
            if key is None:
                raise ValueError("'{' without key")
            new = {}
            cur[key] = new
            stack.append(cur)
            cur, key = new, None
        elif brace == "}":
            if not stack:
                raise ValueError("unbalanced '}'")
            cur, key = stack.pop(), None
        else:
            s = s.replace("\\\\", "\\").replace('\\"', '"')
            if key is None:
                key = s
            else:
                cur[key], key = s, None
    if stack:
        raise ValueError("unterminated block")
    return cur



TOOL_APPIDS = {"228980"}  # Steamworks Common Redistributables; shortcut: static list, extend from S2 findings


def lower_keys(d):
    return {k.lower(): (lower_keys(v) if isinstance(v, dict) else v) for k, v in d.items()}


def read_vdf(path):
    with open(path, "rb") as f:
        raw = f.read()
    return lower_keys(parse_vdf(raw.decode("utf-8-sig")))  # tolerate BOM; keys case-insensitive


def detect(steam_path):
    if not steam_path or not os.path.isdir(steam_path):
        return "NotInstalled"
    return "Available"


def scan(steam_root):
    lf_path = os.path.join(steam_root, "steamapps", "libraryfolders.vdf")
    if not os.path.isfile(lf_path):
        return {"error": "LIBRARYFOLDERS_MISSING"}
    try:
        lf = read_vdf(lf_path)["libraryfolders"]
    except Exception:  # noqa: BLE001
        return {"error": "LIBRARYFOLDERS_INVALID"}
    entries = [v for k, v in lf.items() if k.isdigit()]  # skips legacy keys like TimeNextStatsReport
    if any(isinstance(v, str) for v in entries):
        libs = [steam_root] + [v for v in entries if isinstance(v, str)]  # legacy: root implicit, plain paths
    else:
        libs = [v.get("path") for v in entries]
    listings, skipped, unavailable = [], [], []
    for idx, lib in enumerate(libs):
        apps_dir = os.path.join(lib, "steamapps")
        if not os.path.isdir(apps_dir):
            unavailable.append(idx)
            continue
        for fn in sorted(os.listdir(apps_dir)):
            m = re.fullmatch(r"appmanifest_(\d+)\.acf", fn)
            if not m:
                continue
            try:
                st = read_vdf(os.path.join(apps_dir, fn))["appstate"]
                appid, name, idir = st["appid"], st["name"], st["installdir"]
                if appid != m.group(1):
                    raise ValueError("appid mismatch")
                flags = int(st.get("stateflags", "0"))
            except Exception as e:  # noqa: BLE001
                skipped.append({"file": fn, "reason": "invalid", "appid": m.group(1)})
                continue
            if appid in TOOL_APPIDS:
                skipped.append({"file": fn, "reason": "tool", "appid": appid})
                continue
            if not flags & 4:
                skipped.append({"file": fn, "reason": "not_fully_installed", "appid": appid})
                continue
            lp = int(st.get("lastplayed", "0") or "0")
            listings.append({
                "appid": appid, "name": name, "installdir": idir, "library": idx,
                "state": "installed" if os.path.isdir(os.path.join(apps_dir, "common", idir)) else "missing",
                "lastPlayed": lp or None,
            })
    return {"listings": listings, "skipped": skipped, "unavailableLibraries": unavailable}


def materialize(case_dir, tmp):
    dst = os.path.join(tmp, os.path.basename(case_dir))
    shutil.copytree(case_dir, dst)
    token = dst.replace("/", "\\").replace("\\", "\\\\")
    for root, _, files in os.walk(dst):
        for f in files:
            if f.endswith(".vdf"):
                p = os.path.join(root, f)
                with open(p, "rb") as fh:
                    data = fh.read()
                with open(p, "wb") as fh:
                    fh.write(data.replace(b"{{FIXTURE_ROOT}}", token.encode("utf-8")))
    return dst


FORBIDDEN = [
    (re.compile(rb"7656119\d{10}"), "SteamID64"),
    (re.compile(rb"(?i)users[\\/]+(?!<)"), "user path"),
    (re.compile(rb"(?i)\"(lastowner|contentid|buildid|targetbuildid|lastupdated)\""), "non-minimum field"),
]


def anonymization_check(root):
    problems = []
    for r, _, files in os.walk(root):
        for f in files:
            with open(os.path.join(r, f), "rb") as fh:
                data = fh.read()
            for rx, what in FORBIDDEN:
                if rx.search(data):
                    problems.append(f"{os.path.relpath(os.path.join(r, f), root)}: {what}")
            if f.endswith((".jpg", ".png")) and data:
                problems.append(f"{f}: image placeholder must be 0 bytes")
    return problems


def main():
    fixtures = os.path.join(HERE, "fixtures")
    expected = json.load(open(os.path.join(HERE, "expected.json"), encoding="utf-8"))
    fails = 0
    with tempfile.TemporaryDirectory() as tmp:
        for case, exp in expected.items():
            if case.startswith("_"):
                continue
            src = os.path.join(fixtures, case)
            if "parse" in exp:  # parse-only case
                got = [v["path"] for k, v in read_vdf(os.path.join(src, "libraryfolders.vdf"))["libraryfolders"].items()]
                ok = got == exp["parse"]
            else:
                d = materialize(src, tmp)
                steam = None if exp.get("registry") is None and "registry" in exp else os.path.join(d, exp.get("registry", "Program Files (x86)/Steam"))
                got = {"detect": detect(steam)}
                if got["detect"] == "Available":
                    got["scan"] = scan(steam)
                ok = got == exp["result"]
            fails += not ok
            print(("PASS " if ok else "FAIL ") + case + ("" if ok else "\n  got:      " + json.dumps(got, ensure_ascii=False) + "\n  expected: " + json.dumps(exp.get("result", exp.get("parse")), ensure_ascii=False)))
    problems = anonymization_check(fixtures)
    print("ANONYMIZATION " + ("PASS" if not problems else "FAIL: " + "; ".join(problems)))
    return 1 if fails or problems else 0


if __name__ == "__main__":
    sys.exit(main())
