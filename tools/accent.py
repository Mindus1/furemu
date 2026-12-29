#!/usr/bin/env python3
"""Turns the one color of an app's icon into the accent colors of its theme, readable in light and dark.

    python tools/accent.py '#17876A'                      shows them
    python tools/accent.py '#17876A' path/to/theme.json   writes them into a theme, which keeps its neutral colors
    python tools/accent.py '#17876A' --css                the whole theme as CSS custom properties, for a web app
    python tools/accent.py --check                        tries every hue and says where a text can't be read

docs/design/color.md says what each color is for.
"""
import json
import math
import re
import sys
from pathlib import Path

THEME = Path(__file__).parent.parent / "starter/themes/hinagata.json"
WHITE = "#FFFFFF"
TEXT, SHAPE = 4.5, 3.0  # WCAG 2.1 AA


def channels(color):
    return [int(color[at : at + 2], 16) / 255 for at in (1, 3, 5)]


def to_hex(rgb):
    return "#" + "".join(f"{round(min(1, max(0, c)) * 255):02X}" for c in rgb)


def linear(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def gamma(c):
    return 12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055


def contrast(one, other):
    def light(color):
        r, g, b = map(linear, channels(color))
        return 0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05

    low, high = sorted((light(one), light(other)))
    return high / low


def mix(one, other, part):
    return to_hex([a + (b - a) * part for a, b in zip(channels(one), channels(other))])


def to_lch(color):
    """Björn Ottosson's OKLab as lightness, chroma and hue."""
    r, g, b = map(linear, channels(color))
    l = math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
    m = math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
    s = math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
    x = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s
    y = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s
    return 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, math.hypot(x, y), math.atan2(y, x)


def from_lch(lightness, chroma, hue):
    """With as much of the chroma as a screen can show."""

    def rgb(chroma):
        x, y = chroma * math.cos(hue), chroma * math.sin(hue)
        l = (lightness + 0.3963377774 * x + 0.2158037573 * y) ** 3
        m = (lightness - 0.1055613458 * x - 0.0638541728 * y) ** 3
        s = (lightness - 0.0894841775 * x - 1.291485548 * y) ** 3
        return (
            4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
            -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
            -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
        )

    while chroma > 0 and not all(-1e-4 <= c <= 1 + 1e-4 for c in rgb(chroma)):
        chroma -= 0.002
    return to_hex(gamma(max(0, c)) for c in rgb(max(0, chroma)))


def reach(lch, step, grounds, least):
    """The first color, lighter or darker by a step at a time, that stands out from every ground."""
    lightness, chroma, hue = lch
    while not all(contrast(from_lch(lightness, chroma, hue), ground) >= least for ground in grounds):
        lightness += step
        if not 0 < lightness < 1:
            raise SystemExit("No lightness of this color can be read.")
    return from_lch(lightness, chroma, hue)


def accents(icon, neutral, is_dark):
    """The colors of a theme that come from the icon. `neutral` are all the others."""
    lightness, chroma, hue = to_lch(icon)
    text, quiet = neutral["foreground"], neutral["muted.foreground"]
    grounds = [neutral[key] for key in ("background", "sidebar.background", "group_box.background", "popover.background")]
    ink = from_lch(0.22, min(chroma, 0.06), hue)
    if is_dark:
        selected = from_lch(0.31, min(chroma, 0.05), hue)
        # As it is, if it is light enough to glow a little.
        lively = (lightness, chroma, hue) if lightness >= 0.7 else (0.77, min(chroma, 0.12), hue)
        fill = reach(lively, 0.005, [ink, *grounds, selected], TEXT)
        line, on_fill = fill, ink
    else:
        selected = from_lch(0.945, min(chroma, 0.02), hue)
        line = reach((lightness, chroma, hue), -0.005, [WHITE, *grounds, selected], TEXT)
        # A pale color like orange would turn brown, so it stays and gets dark words. Its lines are darker all the same.
        is_pale = contrast(icon, WHITE) < SHAPE
        fill, on_fill = (icon, ink) if is_pale else (line, WHITE)
    assert contrast(text, selected) >= TEXT and contrast(quiet, selected) >= TEXT, "the tint behind what is chosen"
    # Away from the words on it, or they could be read worse the moment somebody points at them.
    away = WHITE if on_fill == ink else "#000000"
    return {
        "ring": line,
        "link": line,
        "link.hover": line,
        "link.active": line,
        "drag.border": line,
        "drop_target.background": f"{line}0F",
        "selection.background": f"{line}4D",
        "primary.background": fill,
        "primary.hover.background": mix(fill, away, 0.12),
        "primary.active.background": mix(fill, away, 0.22),
        "primary.foreground": on_fill,
        "progress.bar.background": fill,
        "slider.background": fill,
        "accent.background": selected,
        "sidebar.accent.background": selected,
        "list.active.background": selected,
        "list.active.border": line,
    }


def with_accent(icon, theme):
    """The theme with the accents of this icon."""
    for one in theme["themes"]:
        one["colors"].update(accents(icon, one["colors"], one["mode"] == "dark"))
    return theme


def unreadable(theme):
    """What can't be read or seen, as sentences."""
    for one in theme["themes"]:
        colors = one["colors"]
        pages = ["background", "sidebar.background", "group_box.background", "popover.background", "muted.background"]
        chosen = ["accent.background", "sidebar.accent.background"]
        pairs = [(words, ground, TEXT) for words in ("foreground", "muted.foreground") for ground in pages + chosen]
        pairs += [(f"{tone}.background", ground, TEXT) for tone in ("success", "warning", "danger") for ground in pages]
        pairs += [("link", ground, TEXT) for ground in pages[:4]]
        pairs += [("ring", ground, SHAPE) for ground in pages + chosen]
        states = ("background", "hover.background", "active.background")
        for kind in ("primary", "secondary", "button.danger"):
            pairs += [(f"{kind}.foreground", f"{kind}.{state}", TEXT) for state in states]
        for front, ground, least in pairs:
            if (ratio := contrast(colors[front], colors[ground])) < least:
                yield f"{one['mode']}: {front} on {ground} has {ratio:.2f}, not {least}"


def css(theme):
    names = {"background": "bg", "foreground": "fg"}
    light, dark = (one["colors"] for one in theme["themes"])
    lines = (f"  --{names.get(key, key.replace('.', '-').replace('_', '-'))}: light-dark({light[key]}, {dark[key]});" for key in light)
    return ":root {\n  color-scheme: light dark;\n" + "\n".join(lines) + "\n}"


def check():
    theme = json.loads(THEME.read_text("utf-8"))
    tried = 0
    for lightness in (0.45, 0.6, 0.75, 0.85):
        for degree in range(0, 360, 5):
            icon = from_lch(lightness, 0.15, math.radians(degree))
            troubles = list(unreadable(with_accent(icon, theme)))
            assert not troubles, f"{icon}: {troubles}"
            tried += 1
    print(f"{tried} colors make a readable theme.")


def main():
    if sys.argv[1:] == ["--check"]:
        return check()
    if len(sys.argv) < 2 or not re.fullmatch("#[0-9A-Fa-f]{6}", sys.argv[1]):
        raise SystemExit(__doc__)
    icon, rest = sys.argv[1].upper(), sys.argv[2:]
    path = Path(rest[0]) if rest and rest[0] != "--css" else None
    theme = with_accent(icon, json.loads((path or THEME).read_text("utf-8")))
    troubles = list(unreadable(theme))
    if troubles:
        raise SystemExit("\n".join(troubles))
    if path:
        path.write_text(json.dumps(theme, indent=2, ensure_ascii=False) + "\n", "utf-8", newline="\n")
    elif rest:
        print(css(theme))
    else:
        for one in theme["themes"]:
            print(one["mode"])
            for key in accents(icon, one["colors"], one["mode"] == "dark"):
                print(f"  {key:28} {one['colors'][key]}")


if __name__ == "__main__":
    main()
