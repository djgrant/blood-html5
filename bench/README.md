# Speed next to html5ever

Each program parses every file it is given 201 times, and prints the median time to make the tree and free it. Run them
in turn, more than once, on a machine that isn't busy.

```sh
(cd html5ever && cargo build --release)
(cd blood && blood build bench.main -o ../blood-html5)
html5ever/target/release/bench page.html
./blood-html5 page.html
```

html5ever leaves the kind of tree to its user. The one here is a flat list like that of blood-html5, and keeps html5ever's
own strings, which share text instead of copying it.

The pages in the main README were fetched on 24 December 2026. The text is html5ever's `data/bench/lipsum.html`, 80
times.
