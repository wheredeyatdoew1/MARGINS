# MARGINS clubs

32 clubs. `clubs.json` is the only source; everything else is drawn from it. The first eight have a drawn logo and kits of
their own. The others (`../tools/gen_clubs.py` writes them) have a name, a town, five colours and the pattern their units
wear (`livery`); a club without a `logo` gets a crest: its first two colours and its short name, big across the middle
(`../src/logos.rs`, `crest`).

- `colors`: the club's five colours. The logo's layers name them (`primary`, `secondary`, `trim`, `dark`, `light`).
- `kits.home`, `kits.away`: a colour for every item a player wears. Each kit is complete, with nothing inherited.
- `pattern`: the jersey art, as SVG paths over the body and both sleeves. x = 0 is the middle, y = 0 the collar,
  about 120 the hem and +-116 the end of a sleeve. `fill` names a kit colour; `mirror` repeats the shape on the other side.
- `logo`: SVG paths in a 200 x 200 box, drawn in order. `mirror` reflects across x = 100, `stroke` is a line width,
  `turn` is degrees. `logos/*.svg` are the same logos with their edges.
- `turf`: grass, end zone and line colours for the club's home ground.
- `test_match`: the two clubs to build first.

`draw.js` draws logos, helmets and players (browser and node). `index.html` shows all of it (needs a web server, since it
loads the JSON). `node clubs/check.js` checks that any two clubs can be told apart, also with red-green colour blindness,
and that every number can be read; `--write` stores the logos again.
