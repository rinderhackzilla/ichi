"""S4 spike: (re)generates the anonymized Steam fixtures under ./fixtures.

Format and field names follow the real files inspected read-only on the dev machine (2026-12-08),
but every value is synthetic: appids 1001..1099 (except the public tool appid 228980), invented
titles, no SteamIDs, no user paths, no buildids/depots. Only minimum fields (ADR-0006/0013).
Paths inside VDFs use the token {{FIXTURE_ROOT}}; tests replace it with the absolute, VDF-escaped
directory of the materialized case (see check_fixtures.py).
Usage: python -I make_fixtures.py
"""
import os, shutil

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "fixtures")
ROOT = "{{FIXTURE_ROOT}}"


def esc(p):  # VDF strings escape backslashes
    return p.replace("\\", "\\\\")


def write(rel, text, *, bom=False, crlf=False):
    path = os.path.join(OUT, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if crlf:
        text = text.replace("\n", "\r\n")
    with open(path, "wb") as f:
        f.write((b"\xef\xbb\xbf" if bom else b"") + text.encode("utf-8"))


def touch(rel):
    write(rel, "")


def libraryfolders(paths):
    body = "".join(f'\t"{i}"\n\t{{\n\t\t"path"\t\t"{esc(p)}"\n\t}}\n' for i, p in enumerate(paths))
    return f'"libraryfolders"\n{{\n{body}}}\n'


def acf(appid, name, installdir, state="4", last_played="0", extra=""):
    lp = "" if last_played is None else f'\t"LastPlayed"\t\t"{last_played}"\n'
    return (f'"AppState"\n{{\n\t"appid"\t\t"{appid}"\n\t"name"\t\t"{name}"\n\t"StateFlags"\t\t"{state}"\n'
            f'\t"installdir"\t\t"{installdir}"\n{lp}{extra}}}\n')


def game(case, lib_rel, appid, name, installdir, **kw):
    write(f"{case}/{lib_rel}/steamapps/appmanifest_{appid}.acf", acf(appid, name, installdir, **kw))
    touch(f"{case}/{lib_rel}/steamapps/common/{installdir}/.keep")


STEAM = "Program Files (x86)/Steam"  # real default layout: spaces and parentheses
W_STEAM = "Program Files (x86)\\Steam"


def main():
    shutil.rmtree(OUT, ignore_errors=True)

    # 1 normal: one library (= Steam root), two games, one played, one never played
    c = "normal"
    write(f"{c}/{STEAM}/steamapps/libraryfolders.vdf", libraryfolders([f"{ROOT}\\{W_STEAM}"]))
    game(c, STEAM, 1001, "Example Game One", "Example Game One", last_played="1764000000")
    game(c, STEAM, 1002, "Example Game Two", "ExampleGameTwo", last_played="0")
    # librarycache placeholders (0-byte files; structure only, no images)
    lc = f"{c}/{STEAM}/appcache/librarycache"
    h1, h2 = "0" * 39 + "1", "0" * 39 + "2"
    for f in ["header.jpg", "library_600x900.jpg", "library_hero.jpg", "library_hero_blur.jpg", "logo.png", f"{h1}.jpg"]:
        touch(f"{lc}/1001/{f}")  # flat layout
    for f in ["library_capsule.jpg", "library_header.jpg", "library_hero.jpg", "library_hero_blur.jpg", "logo.png"]:
        touch(f"{lc}/1002/{h2}/{f}")  # hash-subdir layout
    touch(f"{lc}/1002/{h1}.jpg")
    touch(f"{lc}/1002/header_german.jpg")  # language variant next to the hash dir

    # 2 two libraries, second one on "another drive" (dir with spaces); real: C: + F:
    c = "two_libraries"
    write(f"{c}/{STEAM}/steamapps/libraryfolders.vdf",
          libraryfolders([f"{ROOT}\\{W_STEAM}", f"{ROOT}\\Other Drive\\SteamLibrary"]))
    game(c, STEAM, 1001, "Example Game One", "Example Game One", last_played="1764000000")
    game(c, "Other Drive/SteamLibrary", 1003, "Example Game Three", "Example Game Three", last_played="1760000000")
    game(c, "Other Drive/SteamLibrary", 1004, "Example Game Four", "EGFour", state="6", last_played="1750000000")

    # 3 broken manifests: truncated, empty, missing installdir, non-numeric appid; one valid
    c = "broken_acf"
    write(f"{c}/{STEAM}/steamapps/libraryfolders.vdf", libraryfolders([f"{ROOT}\\{W_STEAM}"]))
    game(c, STEAM, 1001, "Example Game One", "Example Game One")
    write(f"{c}/{STEAM}/steamapps/appmanifest_1010.acf", '"AppState"\n{\n\t"appid"\t\t"1010"\n\t"name"\t\t"Trunc')
    write(f"{c}/{STEAM}/steamapps/appmanifest_1011.acf", "")
    write(f"{c}/{STEAM}/steamapps/appmanifest_1012.acf", '"AppState"\n{\n\t"appid"\t\t"1012"\n\t"name"\t\t"No Dir"\n\t"StateFlags"\t\t"4"\n}\n')
    write(f"{c}/{STEAM}/steamapps/appmanifest_1013.acf", acf("abc", "Bad Id", "BadId"))

    # 4 libraryfolders.vdf missing, manifests present
    c = "missing_libraryfolders"
    game(c, STEAM, 1001, "Example Game One", "Example Game One")

    # 5 Steam not installed: no registry value (tests inject SteamPath = None); empty case dir
    touch("steam_not_installed/.keep")
    # 5b registry value present but directory gone (uninstalled Steam leaves HKCU value)
    touch("steam_path_dangling/.keep")

    # 6 Unicode titles and paths + spaces; library under a Unicode directory
    c = "unicode_and_spaces"
    lib = "Spiele Ü 日本/SteamLibrary"
    write(f"{c}/{STEAM}/steamapps/libraryfolders.vdf",
          libraryfolders([f"{ROOT}\\{W_STEAM}", f"{ROOT}\\Spiele Ü 日本\\SteamLibrary"]))
    game(c, STEAM, 1020, "Example\u2122 Game: Edition\u00ae \u2014 Remastered", "Example Game Remastered")  # real: ™ ® —
    game(c, lib, 1021, "Café Déjà Vu 日本語", "Café Déjà Vu", last_played="1764100000")  # synthetic: non-ASCII installdir
    game(c, lib, 1022, 'Quote \\"Inside\\" Title', "Quote Inside")  # escaped quote in VDF string

    # 7 drive != C: and stale entry (real: D:\SteamLibrary listed, but missing on disk) - parse only
    write("non_c_drive_parse_only/libraryfolders.vdf",
          libraryfolders(["C:\\Program Files (x86)\\Steam", "F:\\SteamLibrary", "D:\\SteamLibrary"]))

    # 8 stale library: listed in libraryfolders.vdf, not on disk
    c = "stale_library"
    write(f"{c}/{STEAM}/steamapps/libraryfolders.vdf",
          libraryfolders([f"{ROOT}\\{W_STEAM}", f"{ROOT}\\Unplugged Drive\\SteamLibrary"]))
    game(c, STEAM, 1001, "Example Game One", "Example Game One")

    # 9 legacy libraryfolders.vdf (pre-2021 public format: "LibraryFolders", values are plain paths) [A]
    c = "legacy_libraryfolders"
    write(f"{c}/{STEAM}/steamapps/libraryfolders.vdf",
          '"LibraryFolders"\n{\n\t"TimeNextStatsReport"\t\t"0"\n\t"ContentStatsID"\t\t"0"\n'
          f'\t"1"\t\t"{esc(ROOT)}\\\\Old Library"\n}}\n')
    game(c, STEAM, 1001, "Example Game One", "Example Game One")
    game(c, "Old Library", 1005, "Example Game Five", "Example Game Five")

    # 10 field variants: tool entry (real public appid), StateFlags not fully installed,
    #    LastPlayed missing, unknown nested blocks with neutral values, CRLF + BOM
    c = "field_variants"
    write(f"{c}/{STEAM}/steamapps/libraryfolders.vdf", libraryfolders([f"{ROOT}\\{W_STEAM}"]))
    game(c, STEAM, 228980, "Steamworks Common Redistributables", "Steamworks Shared")  # tool, not a game
    game(c, STEAM, 1030, "Updating Game", "Updating Game", state="1026")  # [A] update running
    game(c, STEAM, 1031, "Uninstalled Game", "Uninstalled Game", state="2")  # [A] not installed
    game(c, STEAM, 1032, "No LastPlayed", "No LastPlayed", last_played=None)
    neutral = ('\t"universe"\t\t"1"\n\t"SizeOnDisk"\t\t"0"\n\t"InstalledDepots"\n\t{\n\t\t"1"\n\t\t{\n'
               '\t\t\t"manifest"\t\t"0"\n\t\t\t"size"\t\t"0"\n\t\t}\n\t}\n\t"UserConfig"\n\t{\n\t}\n')
    write(f"{c}/{STEAM}/steamapps/appmanifest_1033.acf",
          acf(1033, "Extra Fields CRLF BOM", "Extra Fields", last_played="1764200000", extra=neutral), bom=True, crlf=True)
    touch(f"{c}/{STEAM}/steamapps/common/Extra Fields/.keep")
    # manifest whose install dir is missing on disk -> installation state "missing"
    write(f"{c}/{STEAM}/steamapps/appmanifest_1034.acf", acf(1034, "Dir Missing", "Dir Missing"))
    print("fixtures written to", OUT)


if __name__ == "__main__":
    main()
