#!/usr/bin/env python3
"""Writes entities.blood and names.blood.

Usage: curl -sO https://html.spec.whatwg.org/entities.json && tools/generate.py entities.json
"""
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Every element that the tree construction rules name.
TAGS = """a address annotation-xml applet area article aside b base basefont bgsound big blockquote body br
button caption center code col colgroup dd desc details dialog dir div dl dt em embed fieldset figcaption figure
font footer foreignobject form frame frameset h1 h2 h3 h4 h5 h6 head header hgroup hr html i iframe image img input
keygen li link listing main malignmark marquee math menu meta mglyph mi mn mo ms mtext nav nobr noembed noframes
noscript object ol optgroup option p param plaintext pre rb rp rt rtc ruby s script search section select small
source span strike strong style sub summary sup svg table tbody td template textarea tfoot th thead title tr track
tt u ul var wbr xmp""".split()

SVG_TAGS = """altGlyph altGlyphDef altGlyphItem animateColor animateMotion animateTransform clipPath feBlend
feColorMatrix feComponentTransfer feComposite feConvolveMatrix feDiffuseLighting feDisplacementMap feDistantLight
feDropShadow feFlood feFuncA feFuncB feFuncG feFuncR feGaussianBlur feImage feMerge feMergeNode feMorphology
feOffset fePointLight feSpecularLighting feSpotLight feTile feTurbulence foreignObject glyphRef linearGradient
radialGradient textPath""".split()

SVG_ATTRS = """attributeName attributeType baseFrequency baseProfile calcMode clipPathUnits diffuseConstant edgeMode
filterUnits glyphRef gradientTransform gradientUnits kernelMatrix kernelUnitLength keyPoints keySplines keyTimes
lengthAdjust limitingConeAngle markerHeight markerUnits markerWidth maskContentUnits maskUnits numOctaves pathLength
patternContentUnits patternTransform patternUnits pointsAtX pointsAtY pointsAtZ preserveAlpha preserveAspectRatio
primitiveUnits refX refY repeatCount repeatDur requiredExtensions requiredFeatures specularConstant specularExponent
spreadMethod startOffset stdDeviation stitchTiles surfaceScale systemLanguage tableValues targetX targetY textLength
viewBox viewTarget xChannelSelector yChannelSelector zoomAndPan""".split()


def variant(tag):
    return "".join(part.capitalize() for part in tag.split("-"))


def names():
    out = ["// Written by tools/generate.py.", "", "namespace html5", ""]
    out += ["/// The name of an element that the tree construction rules treat specially, or `Other`."]
    out += ["@derive(Copy, Eq, Show)", "pub enum Tag {", "    Other"]
    out += [f"    {variant(t)}" for t in TAGS]
    out += ["}", "", "/// The `Tag` of a lowercase name.", "priv fn tag_of(name: str) -> Tag {", "    match name {"]
    out += [f'        "{t}" => .{variant(t)}' for t in TAGS]
    out += ["        _ => .Other", "    }", "}", ""]
    for what, table in (("elements", SVG_TAGS), ("attributes", SVG_ATTRS)):
        fn = "svg_element" if what == "elements" else "svg_attribute"
        out += [f"/// SVG's spelling of a lowercase name, for the {what} that aren't all lowercase."]
        out += [f"priv fn {fn}(name: str) -> Option<str> {{", "    match name {"]
        out += [f'        "{t.lower()}" => .Some("{t}")' for t in table]
        out += ["        _ => .None", "    }", "}", ""]
    return "\n".join(out)


def packed(name, items):
    """A constant with all of the items, and one with the byte where each starts and the last ends."""
    escaped = "".join(
        "$$" if c == "$" else c if " " <= c <= "~" and c not in '"\\' else f"\\u{{{ord(c):x}}}"
        for c in "".join(items)
    )
    starts = [0]
    for item in items:
        starts.append(starts[-1] + len(item.encode()))
    out = [f'priv const {name}: str = "{escaped}"', "", f"priv const {name}_AT: [u16; {len(starts)}] = ["]
    out += ["    " + ", ".join(map(str, starts[i : i + 16])) + "," for i in range(0, len(starts), 16)]
    return out + ["]"]


def entities(path):
    table = json.load(open(path))
    keys = sorted(name[1:] for name in table)
    assert all(k.isascii() for k in keys)
    texts = [table["&" + k]["characters"] for k in keys]
    out = ["// Written by tools/generate.py from https://html.spec.whatwg.org/entities.json.", "", "namespace html5", ""]
    out += [f"priv const ENTITY_COUNT: u64 = {len(keys)}", ""]
    out += ["/// The named character references without their `&`, in byte order. A few may be written without `;`."]
    out += ["///", "/// They're in one text with their places next to it, as reading one item of a constant array of `str`"]
    out += ["/// copies the whole array."]
    out += packed("ENTITY_NAMES", keys)
    out += ["", "/// The text that each of `ENTITY_NAMES` stands for."]
    out += packed("ENTITY_TEXTS", texts)
    return "\n".join(out)


(ROOT / "names.blood").write_text(names())
(ROOT / "entities.blood").write_text(entities(sys.argv[1]))
