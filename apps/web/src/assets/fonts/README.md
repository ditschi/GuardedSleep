# Bundled fonts: Bricolage Grotesque and Atkinson Hyperlegible Next

Both clients use two typefaces (`redesign-horizon-ui` design D2): Bricolage Grotesque for headlines
and counters, Atkinson Hyperlegible Next for running text. Both are licensed under the SIL Open Font
License 1.1 (`LICENSES/OFL-1.1.txt`; the upstream `OFL.txt` files below are the same text with the
copyright line and are not copied here). Neither upstream file declares a Reserved Font Name. The
shipped files are subsets and instances of the upstream files, never sold on their own.

- Bricolage Grotesque: Copyright 2022 The Bricolage Grotesque Project Authors
  (https://github.com/ateliertriay/bricolage).
- Atkinson Hyperlegible Next: Copyright 2020-2024 The Atkinson Hyperlegible Next Project Authors
  (https://github.com/googlefonts/atkinson-hyperlegible-next).

**Numerals:** both families offer tabular numerals (the `tnum` feature, kept in the subsets), so
counters and times set in Bricolage Grotesque do not jump.

Fonts are served from the app's own origin (web) or bundled in the APK (Android). Nothing is loaded
from Google at runtime.

## Upstream (pinned)

Official source: the Google Fonts repository, `ofl/bricolagegrotesque/` and
`ofl/atkinsonhyperlegiblenext/`, at commit `d50d12f162efc7bde4ce60f64b03949c56c9f317`. All URLs
start with
`https://raw.githubusercontent.com/google/fonts/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/`.

| Upstream file (path after that prefix)                              | sha256                                                             |
| ------------------------------------------------------------------- | ------------------------------------------------------------------ |
| `bricolagegrotesque/BricolageGrotesque%5Bopsz%2Cwdth%2Cwght%5D.ttf` | `413e7357809ddd12fd80a96a8a396de0e401638d4acd3cb3e37532f0472ac682` |
| `bricolagegrotesque/OFL.txt`                                        | `4b5a7d8f37f5602621c8a8d7358a6a2e71317e6c231c661e15aef0275d3e07ba` |
| `atkinsonhyperlegiblenext/AtkinsonHyperlegibleNext%5Bwght%5D.ttf`   | `5a455d1cfa099b601ab70751bb9673e8fe1854dc4500c80e1a220d0d75e31745` |
| `atkinsonhyperlegiblenext/OFL.txt`                                  | `aca6a428580965d2297d1b718042dd427c2a9443ece3b0d02d758e161e0c4030` |

## Shipped files (derived)

| File                                                                         | sha256                                                             |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| `apps/web/src/assets/fonts/atkinson-hyperlegible-next-latin.woff2`           | `8ed9e375943b431cf454de43720e1a850e3efc38eabc655334d4112f23799d8d` |
| `apps/web/src/assets/fonts/bricolage-grotesque-latin.woff2`                  | `d2c148a2eed86014b67c812094e80e768463ada00d67fead1ba0cb5478d07939` |
| `apps/android/app/src/main/res/font/atkinson_hyperlegible_next_bold.ttf`     | `ee131a3436180aab3ccceb44c5cd73a14f77bd5019b2c76110bc14c5acdbfa1d` |
| `apps/android/app/src/main/res/font/atkinson_hyperlegible_next_medium.ttf`   | `fa2fc89ba687163418b910e2028c5e47b5e986c58f4d61473b99c79972a09132` |
| `apps/android/app/src/main/res/font/atkinson_hyperlegible_next_regular.ttf`  | `8882c144ab76ab68533150fe287a9f125465fa07818dfc35aebe445df5ddef60` |
| `apps/android/app/src/main/res/font/atkinson_hyperlegible_next_semibold.ttf` | `f64e12b516cbae263df7ceff3c293906aa481e88a5f680ed4e9c38ab178c6827` |
| `apps/android/app/src/main/res/font/bricolage_grotesque_bold.ttf`            | `7a674f8a5b6ce12e7cbd087c61ef46774be926c4124d2ea9ff8e7fbbd853606a` |
| `apps/android/app/src/main/res/font/bricolage_grotesque_extrabold.ttf`       | `eac8f557a0b075ce2a0bc44e025bc4ecd16ab86b3a0224276f35c34950516e99` |

Android uses static instances: Atkinson Hyperlegible Next 400, 500, 600 and 700, Bricolage Grotesque
700 and 800. The web uses one variable font per family, limited to 400 to 700 and 700 to 800.
Bricolage Grotesque has two more axes; they are pinned to optical size 28 (between the headline and
counter sizes) and width 100.

## How they were made

fonttools via `uvx` (https://fonttools.readthedocs.io/). `BG` and `AH` are the two upstream `.ttf`
files.

```sh
U="U+0020-007E,U+00A0-024F,U+1E00-1EFF,U+2000-206F,U+20AC,U+2122,U+2190-2193,U+2212,U+2215,U+FEFF"
F="kern,liga,ccmp,locl,mark,mkmk,calt,case,tnum,pnum"
ft() { uvx --with brotli --from fonttools fonttools "$@"; }
sub() { uvx --with brotli --from fonttools pyftsubset "$@" --unicodes="$U" --layout-features="$F"; }
# web: weight range, subset, woff2
ft varLib.instancer "$AH" wght=400:700 -o ah.ttf
sub ah.ttf --flavor=woff2 --output-file=atkinson-hyperlegible-next-latin.woff2
ft varLib.instancer "$BG" opsz=28 wdth=100 wght=700:800 -o bg.ttf
sub bg.ttf --flavor=woff2 --output-file=bricolage-grotesque-latin.woff2
# android: one static instance per weight, subset
for p in 400:regular 500:medium 600:semibold 700:bold; do
  ft varLib.instancer "$AH" wght=${p%:*} --update-name-table -o i.ttf
  sub i.ttf --output-file=atkinson_hyperlegible_next_${p#*:}.ttf
done
for p in 700:bold 800:extrabold; do
  ft varLib.instancer "$BG" opsz=28 wdth=100 wght=${p%:*} -o i.ttf
  sub i.ttf --output-file=bricolage_grotesque_${p#*:}.ttf
done
```

## Coverage

The subset keeps Basic Latin, Latin-1, Latin Extended-A/B, Latin Extended Additional (Vietnamese),
general punctuation, the euro sign, the trade mark sign, arrows and the minus sign. That covers
every Latin-script locale of `locales/`.

**Not covered by the typefaces** (checked against the upstream cmaps: no Cyrillic, Arabic,
Devanagari, CJK or Hangul): `uk` (Cyrillic), `ar`, `hi`, `ja`, `ko`, `zh-Hans`. These locales, and
the endonym list of the language picker, fall back to the system font through the `font-family`
stack (web) and the platform fallback (Android). Their digits still use the bundled font where it
has them.
