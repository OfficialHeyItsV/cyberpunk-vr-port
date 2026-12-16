"""Original beverage print artwork. Vector paths and type, without texture inputs."""

from pathlib import Path
import math, random, sys
from functools import lru_cache
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from resvg_py import svg_to_bytes
from html import escape

out = Path(sys.argv[1])
fonts = Path(sys.argv[2]) if len(sys.argv) > 2 else Path("C:/Windows/Fonts")
white = "fffdf5"
ink = "131126"
gold = "f6be54"


def style(f, s, w):
    col = lambda x: x if x == "none" or x.startswith("url(") else "#" + x
    return f'fill="{col(f)}" stroke="{col(s)}" stroke-width="{w}" stroke-linejoin="round" stroke-linecap="round"'


def path(d, f, s="none", w=0):
    return f'<path d="{d}" {style(f, s, w)}/>'


def box(x, y, a, b, c, r=0, s="none", w=0):
    return f'<rect x="{x}" y="{y}" width="{a}" height="{b}" rx="{r}" {style(c, s, w)}/>'


def dot(x, y, r, c, s="none", w=0):
    return f'<circle cx="{x}" cy="{y}" r="{r}" {style(c, s, w)}/>'


def group(t, q):
    return f'<g transform="{t}">{q}</g>'


def turn(a, z, x=1024, y=640):
    return group(f"rotate({a} {x} {y})", z)


def grad(name, colors, vertical=True):
    return (
        f'<defs><linearGradient id="{name}" x2="{0 if vertical else 1}" y2="{1 if vertical else 0}">'
        + "".join(f'<stop offset="{v}%" stop-color="#{c}"/>' for v, c in colors)
        + "</linearGradient></defs>"
    )


@lru_cache(None)
def font(n):
    f = TTFont(fonts / (n + ".ttf"))
    return f.getGlyphSet(), f.getBestCmap(), f["OS/2"].sCapHeight or 1460


def text(t, x, y, a, b, c, n="impact", stroke="none", w=0, skew=0, spacing=0):
    f, m, k = font(n)
    q = ""
    z = 0
    for ch in t:
        g = f[m[ord(ch)]]
        pen = SVGPathPen(f)
        g.draw(pen)
        if pen.getCommands():
            q += group(f"translate({z} 0)", path(pen.getCommands(), c, stroke, w))
        z += g.width + spacing
    return group(f"translate({x - a / 2} {y + b}) skewX({skew}) scale({a / (z - spacing)} {-b / k})", q)


def line(t, x, y, a, b, c):
    return text(t, x, y, a, b, c, "arialbd", spacing=100)


def star(x, y, n, r, ir, c):
    pts = [
        (x + math.sin(j * math.pi / n) * [r, ir][j % 2], y - math.cos(j * math.pi / n) * [r, ir][j % 2])
        for j in range(2 * n)
    ]
    return path("M" + " ".join(f"{x:.1f},{y:.1f}" for x, y in pts) + "Z", c)


def finish(i, q, aspect=1280):
    xml = f'<svg xmlns="http://www.w3.org/2000/svg" width="2048" height="2048" viewBox="0 0 2048 {aspect}" preserveAspectRatio="none">{q}</svg>'
    (out / f"brew_{i:03}_d.png").write_bytes(svg_to_bytes(svg_string=xml))


def rear(i, name, tone, ink1):
    x = 1797
    q = box(x - 173, 365, 346, 522, tone, 20, ink1, 4)
    q += text(name, x, 402, 286, 58, ink1) + line("NIGHT CITY", x, 496, 222, 28, ink1)
    q += box(x - 140, 549, 280, 3, ink1)
    for j, t in enumerate(["SERVE CHILLED", "RECYCLE THE CAN", "NC  /  SERIES  " + str(i)]):
        q += line(t, x, 584 + j * 40, 246, 21, ink1)
    rng = random.Random(i)
    u = x - 130
    while u < x + 126:
        w = rng.choice([2, 2, 3, 5, 7])
        q += box(u, 718, w, 93, ink1)
        u += w + rng.choice([2, 4, 6])
    return q + line("0 777 " + str(i).zfill(3) + " 2077", x, 825, 219, 19, ink1)


def can(i):
    R = random.Random(i)
    if i in (72, 74, 169):
        a, b, c, title = {
            72: ("005342", "009568", "d6f44d", "LIME"),
            74: ("a30b63", "ff1864", "37f1e0", "CARNIVAL"),
            169: ("290c45", "741497", "ffc9ed", "ORIGINAL"),
        }[i]
        q = grad("base", [(0, a), (46, b), (100, a)], False) + box(0, 0, 2048, 1280, "url(#base)")
        for x in [205, 1024]:
            m = ""
            for j in range(27):
                m += path(f"M{x - 430 + j * 30} 1280 l-150 -258 326 -512 48 -510", "none", a, 3)
            m += path(
                f"M{x - 184} 260L{x + 65} 4L{x + 114} 230L{x + 200} 182L{x + 122} 862L{x - 64} 1274L{x - 100} 1051L{x - 194} 1106Z",
                "192534",
                c,
                9,
            )
            m += path(
                f"M{x} 0l-231 372 168 -84 -78 705 99 -69 -41 349 312 -443 -169 71 91 -702 -115 54Z",
                "172a32",
                a,
                14,
            )
            m += turn(
                -90,
                text("CHROMANTICORE", x, 544, 1064, 142, c, "impact", "131727", 34, -9)
                + line(title, x, 723, 382, 48, white),
                x,
            )
            q += m
        q += rear(i, title, a, c)
    elif i in (113, 124, 158, 164):
        bg, mark, sub = {
            113: ("f9f9f5", "161521", "TASTE THE LOVE"),
            124: ("f1f8ff", "184295", "BLUE"),
            158: ("ffcd17", "e22717", "FIRE"),
            164: ("ed164b", "ffd139", "SAKURA"),
        }[i]
        q = box(0, 0, 2048, 1280, bg)
        for x in [276, 1024]:
            q += group(
                f"translate({x - 1024} 0)",
                dot(1024, 505, 241, "none", mark, 29)
                + path(
                    "M825 402Q895 265 1035 357C986 253 1056 188 1110 122L1098 271Q1205 232 1226 351L1143 402Q1208 538 1070 629L1049 760Q916 700 972 565C1031 448 959 342 913 433Z",
                    ink,
                )
                + path("M922 315Q1082 399 1072 539L1031 508Q1055 431 922 315", mark)
                + dot(1136, 322, 11, white)
                + path("M909 218Q965 189 976 299L992 167Q1021 223 979 339Z", "ed2841")
                + text("NiCOLA", 1024, 810, 493, 140, ink, "arialbd", skew=-8)
                + line(sub, 1024, 1003, 415, 43, mark)
                + box(803, 976, 442, 9, "ed2743"),
            )
        if i == 158:
            for x in [112, 153, 231, 300, 735, 1320, 1420, 1530]:
                q += path(f"M{x} 1280q-123 -170 -28 -444q-10 205 69 168q44 -86 28 -235q103 357 34 511Z", "ee4310")
        if i == 164:
            for _ in range(38):
                x = R.randrange(2048)
                y = R.choice([R.randrange(167), R.randrange(1110, 1280)])
                q += star(x, y, 5, R.randrange(10, 36), 11, "ffafc0")
        q += rear(i, sub, bg, ink)
    elif i in (119, 120):
        a, b, c, fl = {
            119: ("d2ef34", "91c014", "394214", "ORIGINAL"),
            120: ("42ffed", "00bec2", "181834", "MINT"),
        }[i]
        q = grad("monkey", [(0, b), (38, a), (91, b), (100, c)]) + box(0, 0, 2048, 1280, "url(#monkey)")
        for x in range(0, 2050, 57):
            y = R.randrange(834, 1195)
            q += path(f"M{x - 44} 1280L{x} {y}l12 208 41 -267 16 505Z", c)
        for x in (349, 1024):
            q += (
                text("SPUNKY", x, 82, 503, 134, c, "impact", white, 21)
                + text("MONKEY", x, 231, 519, 126, c, "impact", white, 21)
                + line(fl, x, 398, 308, 48, c)
            )
            q += dot(x, 771, 245, c) + dot(x, 771, 222, a)
            for dx in [-129, 129]:
                q += dot(x + dx, 741, 72, c) + dot(x + dx, 741, 46, a)
            q += dot(x, 729, 161, c) + dot(x, 853, 121, c) + dot(x, 837, 89, a)
            for dx in [-63, 63]:
                q += dot(x + dx, 734, 54, a) + dot(x + dx, 736, 34, c)
            q += (
                box(x - 102, 693, 204, 23, a)
                + path(f"M{x - 71} 839q71 43 142 0q-72 127 -142 0Z", c)
                + box(x - 69, 847, 138, 11, white)
            )
        q += rear(i, "SPUNKY", a, c)
    elif i in (121, 122, 123):
        a, b, title = {
            121: ("263895", "db2143", "CLASSIC"),
            122: ("ffb811", "f3e631", "CORN + LEMON"),
            123: ("00b5da", "c82731", "BLOOD BREEZE"),
        }[i]
        q = box(0, 0, 2048, 1280, a)
        for x in range(3, 2048, 31):
            for y in range(6, 1280, 36):
                q += dot(x, y, R.randint(2, 8), "172839")
        for x in [185, 1024]:
            q += turn(
                -46,
                box(x - 536, 475, 1072, 330, ink, 4, white, 13)
                + box(x - 530, 499, 1060, 286, b, 0, ink, 8)
                + text("CIRRUS", x, 531, 878, 215, white, "impact", ink, 42, -7)
                + line(title, x, 854, 434, 51, ink),
                x,
            )
            q += (
                star(x - 119, 257, 9, 180, 95, ink)
                + star(x - 119, 257, 9, 157, 85, b)
                + text("15", x - 116, 208, 112, 85, white, "impact", ink, 33)
            )
        q += rear(i, title, b, ink)
    elif i in (161, 162, 170, 171):
        a, b, c, fl = {
            161: ("ac1621", "d8e323", "982328", "POMEGRANATE"),
            162: ("029c62", "064951", "c4ee42", "BERRY"),
            170: ("f59115", "ffbc19", "76a732", "KUMQUAT"),
            171: ("d86014", "ffbf43", "cf5330", "POMELO"),
        }[i]
        q = grad("tea", [(0, b), (45, a), (100, a)]) + box(0, 0, 2048, 1280, "url(#tea)")
        for j in range(65):
            x = R.randrange(2048)
            y = R.randrange(1280)
            q += dot(x, y, R.randint(2, 8), white)
        for x in (336, 1024):
            q += path(f"M{x - 307} 410Q{x + 26} 210 {x + 307} 390L{x + 269} 947Q{x} 1306 {x - 297} 984Z", c)
            q += box(x - 267, 335, 534, 362, ink, 172, white, 12) + line("TEA", x, 396, 190, 39, white)
            q += text("Tiancha", x, 469, 459, 100, white, "arialbi", skew=-11)
            q += (
                path(f"M{x - 214} 563q220 55 436 -34q-213 129 -436 34", white)
                + line(fl + " FLAVOUR", x, 797, 427, 39, white)
                + line("SPARKLING TEA", x, 886, 325, 23, white)
            )
        q += rear(i, fl, ink, white)
    elif i in (165, 166):
        c = "6c94bc" if i == 165 else "42a7ac"
        title = "PURIFIED STILL WATER" if i == 165 else "SPARKLING WATER"
        q = grad("ice", [(0, "12223f"), (33, c), (71, "edfcff"), (100, "c4dae4")]) + box(
            0, 0, 2048, 1280, "url(#ice)"
        )
        for y in range(580, 956, 66):
            q += path(f"M0 {y}" + ("l64 -29 64 29" * 16), "none", "e8ffff", 12)
        for x in [341, 1024]:
            q += (
                text("REAL", x, 104, 525, 136, white, "arialbd", ink, 25)
                + text("WATER", x, 281, 552, 129, white, "arialbd", ink, 27)
                + line("DRINKING WATER", x, 472, 384, 35, white)
                + line(title, x, 1084, 475, 45, ink)
                + line("NIGHT CITY", x, 1173, 320, 22, ink)
            )
        if i == 166:
            for j in range(42):
                q += dot(R.randint(0, 2048), R.randint(533, 1016), R.randint(8, 35), "none", c, 3)
        q += rear(i, "REAL WATER", "e2f1f5", ink)
    elif i in (167, 168):
        a, b = ("7134d3", "ff11dd") if i == 167 else ("121436", "2a72ec")
        q = grad("sky", [(0, "422886"), (55, b), (100, a)]) + box(0, 0, 2048, 1280, "url(#sky)")
        for x in range(0, 2049, 128):
            q += path(f"M{x} 16l-277 301 263 436 -231 521", "none", a, 22)
        for x in (450, 1024):
            q += turn(
                -90,
                box(x - 595, 442, 1190, 396, "180f4c", 14)
                + text("Naranjita", x, 482, 1127, 203, white, "impact", skew=-6)
                + line("ZERO" if i == 168 else "CLASSIC", x, 761, 402, 39, b),
                x,
            )
        q += rear(i, "NARANJITA", a, white)
    elif i == 73:
        q = grad("vita", [(0, "ffbf00"), (58, "fffde4"), (100, "ffda32")]) + box(0, 0, 2048, 1280, "url(#vita)")
        for x in [235, 1024]:
            q += turn(
                -23,
                text("Vita", x, 200, 520, 229, "d20a56", "arialbi", white, 20, -10)
                + text("MINE", x, 500, 518, 145, "007040", "impact", white, 26),
                x,
            )
            q += path(f"M{x - 31} 1228V947h-97v-51h257v51h-97v281Z", "d60062") + star(x, 1032, 5, 87, 45, "ffe113")
        q += rear(i, "VITA-MINE", white, "09502a")
    else:
        navy = "172444"
        c, logo = {112: ("cbfb00", "bean"), 114: ("ff141b", "horse"), 117: ("ffdf00", "baby")}[i]
        q = box(0, 0, 2048, 1280, navy) + box(0, 231, 2048, 797, c)
        for x in [354, 1024, 1694]:
            q += dot(x, 624, 249, navy)
            if logo == "bean":
                q += box(x - 127, 670, 255, 124, c, 25) + box(x - 109, 692, 219, 117, navy, 16)
                for j in [-68, 9, 86]:
                    q += path(f"M{x + j} 622q-71 -51 -2 -114q41 -41 8 -74", "none", c, 25)
            elif logo == "horse":
                q += group(
                    f"translate({x - 1024} 0)",
                    path(
                        "M857 693L952 525L928 476L992 507L1014 436L1043 498L1105 468L1080 512Q1177 564 1188 771L1125 710L1103 788L1034 721L1064 643L997 580L958 681L918 723Z",
                        c,
                    )
                    + dot(977, 559, 11, navy),
                )
            else:
                q += (
                    dot(x, 646, 154, c)
                    + path(f"M{x - 16} 514q98 -99 119 -4q-44 -53 -62 38Z", navy)
                    + dot(x - 73, 636, 14, navy)
                    + dot(x + 73, 636, 14, navy)
                    + path(f"M{x - 76} 684q67 87 143 0q-84 28 -143 0", navy)
                )
            q += line("DECAF" if i == 117 else "MATAPANG", x, 928, 298, 35, navy)
    finish(i, q)


def bottle(i):
    # The wrap is cylindrical, with the front centred at x=1024.
    if i in (103, 104):
        navy = "09287a"
        q = box(0, 0, 2048, 1280, navy)
        for j in range(64):
            x = j * 32
            q += path(f"M{x} 200l16 60 16 -60", "none", "124391", 4)
        q += dot(1024, 509, 256, ink, gold, 14) + dot(1024, 509, 234, "062b66", gold, 4)
        for j in range(15):
            q += turn(j * 10 - 70, path("M1015 283h18l-7 180Z", "33bacb"), 1024, 509)
        q += path(
            "M830 696L889 464Q893 323 1024 330Q1165 338 1165 489L1212 683L1130 650L1090 509L966 508L941 648Z",
            ink,
            gold,
            8,
        )
        q += path(
            "M924 443Q1019 480 1126 443L1113 542L1063 590L1066 629L1156 658L1024 730L887 658L978 628L980 589L937 544Z",
            "f2ae68",
            ink,
            6,
        )
        for flip in (1, -1):
            q += group(
                f"translate(1024 0) scale({flip} 1)",
                path("M12 485L112 465L78 498L44 501Z", ink)
                + dot(55, 488, 10, "00becc")
                + path("M52 601L96 625L133 652L55 693L0 703Z", "25b9ba", gold, 7),
            )
        q += (
            path("M990 550L1024 545L1058 550L1027 566Z", "af1934")
            + box(890, 397, 268, 31, gold, 8)
            + dot(1024, 415, 33, "31c9cf", gold, 9)
        )
        q += text("ABYDOS", 1024, 749, 604, 137, gold, "impact", ink, 29) + line(
            "KING SIZE" if i == 104 else "CLASSIC", 1024, 939, 369, 50, white
        )
        q += rear(i, "ABYDOS", navy, gold)
    elif i == 107:
        q = box(0, 0, 2048, 1280, "3e1e12")
        for j in range(15):
            q += turn(-60 + 8 * j, path("M1014 145H1034L1024 669Z", "9c5917"))
        q += path("M714 385L1024 99L1334 385L1292 931L1024 1155L757 931Z", "201919", gold, 16)
        for f in [1, -1]:
            q += group(
                f"translate(1024 0) scale({f} 1)",
                path(
                    "M0 572L317 345L271 455L302 445L251 527L269 529L163 641L292 753L141 717L74 852Z",
                    "1682b3",
                    gold,
                    12,
                )
                + path("M85 495L254 396L148 528L215 495L115 605Z", white),
            )
        q += (
            path(
                "M896 651L929 538L897 562L945 415L923 437Q991 268 1121 385L1178 429L1099 429L1110 500L1162 596L1048 579L1019 729L975 599Z",
                white,
                "161725",
                11,
            )
            + path("M1000 404L1111 441L1049 464Z", ink)
            + path("M1060 459Q1208 408 1171 524L1132 485L1075 514Z", gold, ink, 5)
            + dot(1050, 436, 9, "ef4e12")
        )
        q += text("21ST", 1024, 763, 505, 220, "ff772d", "arialbd", ink, 34) + line(
            "BREWING CO.", 1024, 1013, 259, 30, white
        )
    elif i == 207:
        q = box(0, 0, 2048, 1280, "40144f") + box(0, 20, 2048, 17, gold) + box(0, 1241, 2048, 16, gold)
        for j in range(14):
            q += turn(j * 25.714, star(1024, 333, 5, 65, 36, "ff3187"), 1024, 644)
        q += dot(1024, 610, 238, "51dbd4", gold, 10) + box(898, 667, 252, 216, "51dbd4", 44, gold, 8)
        for dx in (-96, 96):
            q += (
                star(1024 + dx, 580, 9, 92, 73, "c51c62")
                + dot(1024 + dx, 580, 54, ink)
                + dot(1024 + dx, 580, 22, gold)
            )
        q += (
            path("M1024 630l-37 80 37 -13 37 13Z", ink)
            + box(932, 752, 185, 83, white, 33, ink, 6)
            + line("CALAVERA", 1024, 95, 550, 111, gold)
        )
        for j in range(5):
            q += box(967 + 29 * j, 752, 6, 82, ink)
        q += text("FELIZ", 1024, 954, 482, 170, gold, "impact", "df145a", 16, skew=-10) + rear(
            i, "FELIZ", "40144f", gold
        )
    elif i == 69:
        q = grad("river", [(0, "145b88"), (50, "082d4d"), (100, "123652")]) + box(0, 0, 2048, 1280, "url(#river)")
        q += line("SAIN", 1024, 89, 322, 69, "9deaff") + line("RUISSEAU", 1024, 187, 520, 73, white)
        for f, c in [(1, "06b0e4"), (-1, "e33b96")]:
            q += group(
                f"translate(1024 0) scale({f} 1)",
                path(
                    "M0 552Q83 258 206 495Q251 568 125 569L91 538Q123 711 47 780Q143 919 166 1041Q-49 1142 -55 921L-159 1055L-139 913Q-211 794 -107 705Z",
                    c,
                    ink,
                    12,
                )
                + dot(150, 481, 15, white),
            )
        q += line("EAU MINERALE", 1024, 1183, 368, 29, white)
    elif i == 68:
        q = grad("summit", [(0, "141332"), (34, "44379e"), (74, "18b3d7"), (100, "080e20")]) + box(
            0, 0, 2048, 1280, "url(#summit)"
        )
        for j in range(125):
            x = (j * 157) % 2048
            q += dot(x, (j * 89) % 554, 3 + j % 4, white)
        q += dot(1108, 395, 136, "f681ae") + path(
            "M0 907L530 696L809 835L1004 319L1105 590L1180 532L1428 818L2048 866V1280H0Z", "172447"
        )
        q += path("M800 849L1004 319L974 617L1064 755L949 649L907 768L922 582Z", "96eeff") + path(
            "M1032 691L1180 532L1107 738L1182 680L1082 857Z", "5ebcd9"
        )
        q += (
            line("LA PERLE", 1024, 894, 527, 100, white)
            + line("DES ALPES", 1024, 1030, 410, 57, "98e2ef")
            + line("CUVEE NOCTURNE", 1024, 1152, 365, 23, white)
        )
    elif i == 67:
        q = box(0, 0, 2048, 1280, "725018")
        for n in range(15):
            q += turn(n * 24, path("M1016 54H1032L1050 434H998Z", "966b23"))
        for f in [1, -1]:
            q += group(
                f"translate(1024 0) scale({f} 1)",
                path(
                    "M0 603Q-100 366 -310 343L-244 417L-282 400Q-252 499 -148 530L-211 538Q-90 639 0 603Z",
                    "f6e484",
                    gold,
                    8,
                )
                + path("M0 733Q-55 614 -239 591Q-179 712 0 733Z", "a0c357"),
            )
        q += (
            dot(1024, 552, 68, "c52862", gold, 13)
            + box(0, 843, 2048, 261, "f1e6c8")
            + turn(-6, text("CHAMPARADISE", 1024, 928, 613, 77, "653815", "arialbi"), 1024, 954)
            + line("EXTRA BRUT", 1024, 1166, 314, 35, gold)
        )
    else:
        q = box(0, 0, 2048, 1280, "082415")
        q += path(
            "M937 779C1422 558 788 487 916 246Q975 129 1180 222L1240 301L1124 357L1164 268C882 263 1250 521 1127 686Q1077 778 937 779Z",
            "55bc44",
            "c7e56c",
            10,
        )
        q += path("M928 773Q1017 668 934 538Q1165 625 928 773Z", "279fca") + dot(1170, 254, 11, ink)
        q += text("DONAGHY'S", 1024, 901, 534, 86, "95dc69", "arialbd") + line(
            "RESERVE", 1024, 1054, 283, 31, "79b865"
        )
    finish(i, q)


if __name__ == "__main__":
    out.mkdir(exist_ok=True, parents=True)
    for i in (
        72,
        73,
        74,
        112,
        113,
        114,
        117,
        119,
        120,
        121,
        122,
        123,
        124,
        158,
        161,
        162,
        164,
        165,
        166,
        167,
        168,
        169,
        170,
        171,
    ):
        can(i)
    for i in (63, 67, 68, 69, 103, 104, 107, 207):
        bottle(i)
