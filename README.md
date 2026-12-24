# html5

An HTML parser for [Blood](https://github.com/anomalyco/blood). It follows the
[HTML Standard](https://html.spec.whatwg.org/multipage/parsing.html), so it makes the same tree as a browser does,
also for source with mistakes.

> This parser is based on [html5ever](https://github.com/servo/html5ever), the Rust parser of the
> [Servo](https://servo.org) project. Its design and many of its rules were the model for this one, which was written
> anew for Blood and follows the standard as it was in December 2026. Many thanks to html5ever's authors.

Blood is pre-alpha, and so is this package. It was written with Blood 0.0.19.

## Speed

The time to parse a page to a tree and free it, on an Apple M1 Pro:

| Page | Size | html5ever 0.40.1 | blood-html5 0.1.2 |
|---|---:|---:|---:|
| [HTML Standard, parsing](https://html.spec.whatwg.org/multipage/parsing.html) | 884 KB | 9.8 ms | 3.5 ms |
| [Wikipedia, HTML](https://en.wikipedia.org/wiki/HTML) | 806 KB | 8.6 ms | 2.3 ms |
| Text without markup | 1 MB | 0.12 ms | 0.13 ms |

html5ever can also read a page in parts and build any kind of tree, which this parser can't. The programs are in
[`bench/`](bench).

## Install

```sh
blood pkg add github:djgrant/blood-html5@v0.1.2
blood pkg lock
```

## Use

```blood
let d = html5.parse("<!DOCTYPE html><p class=a>Hi <b>there")
d.outer_html(d.root())
// <!DOCTYPE html><html><head></head><body><p class="a">Hi <b>there</b></p></body></html>
```

A node is a number, and the `Document` has all of the nodes. This prints the links of a page:

```blood
let next: Option<u32> = .Some(d.root())
while next is .Some(node) {
    if d.tag(node) == .A && d.attr(node, "href") is .Some(href) { std.sys.Stdio.eprintln(href) }
    next = d.following(node)
}
```

Don't go through the numbers from 0 to `d.count()` for this. They aren't in the order of the document, and include
nodes that the parser took out of the tree again.

| Function | Use |
|---|---|
| `parse(source)` | Parses a document |
| `parse_with(source, options)` | Parses a document with `Options` |
| `parse_bytes(source, options)` | Parses a document from UTF-8 bytes, without copying them to a `str` first. Fails with `std.Malformed` if they aren't UTF-8 |
| `parse_fragment(source, context, options)` | Parses the content of an element, as `innerHTML` does |
| `Document.outer_html(node)`, `Document.inner_html(node)` | Write a node, or what is in it, as HTML |

The contents of a `<template>` aren't its children, so `following` leaves them out. `Document.contents(node)` has them.

### Options

| Option | Default | Meaning |
|---|---|---|
| `scripting` | `true` | Whether scripts would run. If so, `<noscript>` contains text and not elements |
| `processing_instructions` | `true` | Whether `<?name data>` is a processing instruction. The standard made it a comment before 2026, and older browsers still do |
| `errors` | `false` | Whether to put the mistakes in the source in `Document.errors` |
| `iframe_srcdoc` | `false` | Whether the source is the `srcdoc` of an iframe, which needs no doctype |

## What it doesn't do

- It takes a `str` or UTF-8 bytes. It doesn't find out the encoding of bytes, and it doesn't read a page in parts.
- It doesn't run scripts, so `document.write` has no effect.
- It ignores the parts of the standard that need a live page: declarative shadow roots, `<template for>` and
  `<selectedcontent>`.
- It doesn't limit how deep elements can be nested, but browsers do. Some deep pages take time that grows with the square of
  their size.
- It doesn't limit how large the tree gets. In `<p><b title="...">` followed by many `<p>x`, the standard repeats the
  `<b>` in every paragraph. The copies share their attributes in a `Document`, but not in what you write from it, such as
  HTML. With many different formatting elements, the number of copies grows with the square of the page's size. So limit
  the size of pages that you don't trust.

## Tests

`blood test` runs the parser on:

- the tokenizer tests of [html5lib-tests](https://github.com/html5lib/html5lib-tests), including the errors and their
  positions. `xmlViolation.test` is left out, as it's for a different kind of output, and so are 4 tests with half of a
  surrogate pair, which a `str` can't contain. 16 tests such as `<?a a` have the wrong column for the end of the source,
  and are compared with the right one.
- the tree construction tests of [web-platform-tests](https://github.com/web-platform-tests/wpt), without those that
  need scripts or `<selectedcontent>`. Errors aren't compared there, so the errors of this stage only have a few tests.
- random pages, to see that the tree is always sound.
- long and deep pages, to see that they don't take long.

`tools/generate.py` writes `names.blood` and `entities.blood`.

## Licence

MIT. See [THIRD_PARTY.md](THIRD_PARTY.md) for the work of others.
