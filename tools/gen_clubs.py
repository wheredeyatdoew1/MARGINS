"""Writes the clubs from the ninth on into clubs/clubs.json: python3 tools/gen_clubs.py

The first eight were made by hand in that file and stay as they are. These have no logo of their own: the game draws them a
crest from their colours and their short name (src/logos.rs).
"""
import json
from pathlib import Path

FILE = Path(__file__).resolve().parent.parent / "clubs/clubs.json"

# id, town, name, short, pattern (forge::PATTERNS), about, primary, secondary, trim, dark, light
CLUBS = [
    ("foxes", "Amberley", "Foxes", "AMB", 8, "Out at dusk, home by dawn, and somebody's lunch is gone.", "#B8432B", "#FFD6A0", "#FF9B54", "#3A1720", "#FFF6E8"),
    ("owls", "Halfmoon", "Owls", "HLF", 9, "They have watched every film twice, and they start slow on purpose.", "#3C4296", "#FFC24B", "#8C93E0", "#1B1C46", "#FFF8E4"),
    ("crabs", "Coral Bay", "Crabs", "CRL", 10, "Sideways is a direction. Ask anybody who has tried to run past them.", "#E23F47", "#FFB49A", "#FFE08A", "#571430", "#FFF4EA"),
    ("beetles", "Thistledown", "Beetles", "THS", 11, "Small club, hard shell. They push things many times their weight.", "#1E9A60", "#E35FB4", "#B7F0A0", "#0E3B35", "#F2FFE9"),
    ("whales", "Stormhaven", "Whales", "STH", 12, "Nothing moves them, and the whole harbor hears when they come up.", "#2F62A8", "#BCE8F7", "#7FC1EA", "#12284F", "#F3FBFF"),
    ("cacti", "Sunspear", "Cacti", "SUN", 13, "No water, no shade, no hurry. Touch one of them and see.", "#7DA838", "#FF77A8", "#FFD36B", "#2B3B1C", "#FCFFE8"),
    ("frogs", "Duskwater", "Frogs", "DSK", 14, "They sit still all afternoon, and then they don't.", "#A9DB3F", "#FF7B5C", "#5FAE3A", "#1F3D22", "#FBFFE2"),
    ("koi", "Gildmere", "Koi", "GLD", 15, "An old pond, an old club, and a cup that gets polished every day.", "#F0E2C8", "#EE4F2E", "#F2B33D", "#2B2338", "#FFFDF6"),
    ("boars", "Ironbark", "Boars", "IRN", 0, "Short speeches, long practices. They have never gone around anything.", "#7C2744", "#F2BFA8", "#D98A7A", "#2A0F22", "#FFF7EF"),
    ("toucans", "Palisade", "Toucans", "PAL", 1, "Loud, bright, and right more often than anybody would like.", "#3A3946", "#FFA728", "#3CC8E8", "#14131B", "#FFFDF4"),
    ("toadstools", "Hollowbrook", "Toadstools", "HOL", 2, "They came up overnight, all of them at once, right where you wanted to walk.", "#C23A7A", "#A8E6C8", "#F6C9DC", "#44163D", "#FFF7F0"),
    ("comets", "Skyreach", "Comets", "SKY", 3, "Here for a night, talked about for seventy years.", "#2C6BFF", "#FFE350", "#9CC9FF", "#0E1F5C", "#F7FAFF"),
    ("squids", "Blackwater", "Squids", "BLK", 4, "Ten arms each, and still they drop one now and then.", "#8F45D6", "#5CE3D6", "#E3B6FF", "#2C1253", "#FAF2FF"),
    ("wasps", "Goldenrod", "Wasps", "GDR", 5, "Nobody invited them, and now nobody dares to ask them to leave.", "#F3DE22", "#3B3550", "#BFEFFF", "#1D1828", "#FFFDEB"),
    ("snails", "Windmere", "Snails", "WND", 6, "They take the long way and arrive with everything they own.", "#8FDDB8", "#FF8A6B", "#FFF1C2", "#24504F", "#F6FFF6"),
    ("rhinos", "Thunder Mesa", "Rhinos", "THM", 7, "The ground says they are coming a good while before they do.", "#71859B", "#FF7F32", "#B4C6D6", "#22303F", "#F6FAFD"),
    ("stags", "Maplewick", "Stags", "MPL", 8, "Every autumn they remember what the noise was about.", "#2E7049", "#E9B84C", "#F4DFA6", "#16302A", "#FFFBEC"),
    ("anchors", "Northwick", "Anchors", "NWK", 9, "Dug in before the first ship came, and still there.", "#24386F", "#EA4B50", "#DCE9F6", "#0E1838", "#FFFFFF"),
    ("swans", "Larkspur", "Swans", "LRK", 10, "All calm on top. Don't look at what goes on underneath.", "#B9A3EC", "#FF9A5A", "#8A72CF", "#36265F", "#FFFCFF"),
    ("cobras", "Redcliff", "Cobras", "RDC", 11, "They let you come close. It is part of it.", "#D8A83A", "#1E8C7C", "#F9E7AE", "#3A1D24", "#FFFBEA"),
    ("crowns", "Kingsford", "Crowns", "KNG", 12, "They haven't won it in a while. They haven't given it back either.", "#5D2FA3", "#FFCB3D", "#FF6F8F", "#22103F", "#FFFAE8"),
    ("turtles", "Tidepool", "Turtles", "TDP", 13, "Ahead by two, four minutes left: that is where they live.", "#27B7D6", "#B9E35E", "#0F7F9E", "#123848", "#F4FFF6"),
    ("geodes", "Quartz Canyon", "Geodes", "QTZ", 14, "Plain on the outside. Somebody has to hit them first.", "#A9E4F0", "#7A55D8", "#E9D5FF", "#2C2460", "#FBFDFF"),
    ("badgers", "Stonebridge", "Badgers", "STB", 15, "Dig them out, then. Take your time.", "#555B6A", "#F2503B", "#C9CEDA", "#1E212B", "#FFFFFF"),
]


def bright(h):
    r, g, b = [int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    lin = lambda v: v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)


def contrast(a, b):
    x, y = sorted((bright(a), bright(b)))
    return (y + 0.05) / (x + 0.05)


def kit(base, second, third, dark, light, other):
    num = light if contrast(light, base) > contrast(dark, base) * 0.6 else dark
    edge = dark if num == light else light
    return dict(jersey=base, secondary=second, trim=third, number=num, number_outline=edge, helmet=base, helmet_stripe=second, facemask=other, fittings=dark, pants=other, pants_stripe=second,
                belt=dark, socks=second, sock_band=other, shoes=other, gloves=second)


def main():
    v = json.loads(FILE.read_text())
    v["clubs"] = v["clubs"][:8]
    for id, town, name, short, livery, about, P_, S_, T_, D_, L_ in CLUBS:
        away = L_ if bright(P_) < 0.72 else D_
        v["clubs"].append(dict(
            id=id, town=town, name=name, short=short, livery=livery, about=about,
            colors=dict(primary=P_, secondary=S_, trim=T_, dark=D_, light=L_),
            turf=dict(grass="#7CCB74", grass_alt="#8BD681", endzone=P_, lines="#FFFAEC"),
            kits=dict(home=kit(P_, S_, T_, D_, L_, L_), away=kit(away, P_, S_, D_, L_, P_))))
    old = FILE.read_text()
    first = '"id": "%s"' % CLUBS[0][0]
    if first in old:
        head = old[:old.index(first)].rstrip().rstrip("{").rstrip().rstrip(",")
    else:
        head = old.rstrip().rstrip("}").rstrip().rstrip("]").rstrip()
    FILE.write_text(head + ",\n" + ",\n".join("  " + json.dumps(c, separators=(", ", ": ")) for c in v["clubs"][8:]) + "\n ]\n}\n")
    json.loads(FILE.read_text())
    print(len(v["clubs"]), "clubs")


if __name__ == "__main__":
    main()
