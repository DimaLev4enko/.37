# .37

[Українською](README.uk.md)

A media format for video, photos and sound in which **the only numbers allowed are 37 and 73**.

A `.37` file is one big formula. Every constant in it is an expression built from 37 and 73:
2 is `(37 + 37)/37`, 440 is `73·√(73 - 37) + (37 + 37)/37`, and π is exactly `arccos(-37/37)`.
Underneath, a compressor packs that formula tightly; unpack it and there is nothing but 37 and 73.
It started as a joke. It also works.

![ff37 window](docs/window.png)

> **AI slop notice.** All of the code here was written by an AI (Claude). The idea, the direction and the taste are
> human. It has tests, but nobody has audited it. Read before you trust.

## What works

| | How it is stored |
|---|---|
| **Photo** | cosine waves across the whole picture, no 8×8 blocks |
| **Sound** | short overlapping cosine blocks, one codec for music and one for speech (or sines plus noise); any number of named tracks, mono to 7.1 |
| **Video** | patches that move from a past and a future frame, plus cosine waves where something changed |
| **Formula** | `y(t)`, typed by hand and compiled by `37c` |

Programs:

- `ff37`: player and converter, as a window, a terminal UI and a command. It converts only *to* `.37`, because
  the format is perfect and there is no reason to go back.
- `37c`: the compiler. Any number other than 37 and 73 is a great sin, and it will tell you so.
- `37enc`, `37dec`, `37show`, `37spec`, `37poster`: encode, decode, print the formula, draw a spectrogram, typeset
  the whole formula as a zoomable map.

```console
$ 37c sinful.txt
✝ ЦЕЙ ФАЙЛ МАЄ В СОБІ ВЕЛИКИЙ ГРІХ ✝          (this file contains a great sin)

ЄРЕСЬ: число 2 - не 37 і не 73                  (heresy: 2 is neither 37 nor 73)
 --> sinful.txt:2:5
2 | sin(2·π·440·t) · 0.5
  |     ^
  = спокута: 2 = (37 + 37)/37                   (penance)
```

`--покаяння` ("repentance") rewrites every sin for you. Program messages are in Ukrainian.

## Install

Linux, Rust with edition 2024 support, ALSA headers, `ffmpeg` in `PATH`.

```sh
git clone https://github.com/DimaLev4enko/.37 format37
cd format37
ff37/install.sh        # programs, menu entry and the .37 file type
# or, on NixOS:
nix profile install github:DimaLev4enko/.37
```

The build targets `x86-64-v3` (AVX2). For an older CPU, remove `rustflags` from `.cargo/config.toml`.

## Try it

```sh
ff37 examples/swirl.37                           # 640×400 picture in 580 bytes
37c examples/righteous.txt siren.37 && ff37 siren.37
ff37 -i clip.mp4 -q 50 clip.37
ff37 -i podcast.mp3 --sound holos podcast.37     # speech, about 12 kbit/s
37show clip.37                                   # look at the formula
```

## Three modes

| `--rezhym` | What you get |
|---|---|
| `bez-vtrat` | lossless: every pixel and sample back bit for bit, with transparency, up to 16 bits per channel, 32-bit sound |
| `zvychaino` | the default, described below |
| `shvydko` | written 2.5 to 4 times faster, somewhat larger at equal quality |

Lossless, on files never used for tuning: pictures are 33-67% smaller than the PNGs they came from and beat JPEG XL (`-e 7`) on 7 of 10;
video is 18-38% smaller than FFV1 (3 clips); sound is 1.5-13% smaller than `flac -8` (6 clips), and slower to read than FLAC.
1080p lossless video plays at 20-23 frames per second on a Ryzen 5 2600X, which is not quite enough.

Fast video, 1080p: 18-20 frames per second against 5-8 for the default. At equal VMAF it is 25% larger than our default and
41% smaller than x264 `veryfast`, which is still about three times faster.

## Archives

`ff37 arkhiv FOLDER` puts any files into one `.37`, byte for byte; `ff37 rozpakuvaty FOLDER.37` takes them out. The compressor is our own.
On source code, programs and documentation it came out 20-29% smaller than `tar.xz -9e`, but it is slow both ways: 1-2 MB/s on all cores of a
Ryzen 5 2600X, 0.4 MB/s on a small folder. `--rezhym shvydko` is 14-61 times faster and 31-54% bigger.

JPEG, PNG, ZIP, docx, gz and PDF files are opened, their contents are compressed our way, and the same bytes come back: 79 MB of such files
became 56 MB. This is slow (87 s to write, 57 s to read) and takes up to 1.2 GB of memory; `--rezhym shvydko` skips it.

The fast mode has its own compressor too: 4-11% smaller than zstd level 9 on code and programs in the same time, but only 1% on files that are
already compressed.

Old archives always open. Archives written by the version of 26 December 2026 and later need that version; older ones say so.

## 3D models

STL, OBJ with MTL and textures, PLY, glTF and GLB open in the window and convert to `.37`. The mesh codec is our own:
Lossless mode keeps every coordinate bit and the order of triangles. Not kept, and the program says so: animation and
skeletons (the model stands in its rest pose), normal and gloss maps, names of parts.

## Vector drawings and animated stickers

SVG, SVGZ, Lottie JSON and TGS (Telegram stickers) become curves inside `.37`: a Bezier curve already is a formula of t, and motion is one more
curve. They stay sharp at any zoom. The normal mode moves points by at most 0.05 pixel on a 512×512 screen; `--rezhym bez-vtrat` keeps the numbers.
On files that the compressor was not tuned on, SVG took 27-46% of its SVGZ size, TGS stickers 29%.
What is not supported (SVG filters, embedded pictures and SVG animation; Lottie text, merge paths, 3D and expressions) is named after conversion.

## The graphics card helps

Playback uses Vulkan, or OpenGL 3.3 on older cards, or just the processor. On an RTX 5070 with a Ryzen 5 2600X, Vulkan halves the
processor time per 1080p frame on typical clips and saves only 14% on a very noisy one, because unpacking cannot move to the card.
Tested on that one card only. Encoding and lossless video still run on the processor. Force a choice with `--vidiakha vulkan|opengl|ni`.

## How good is it, honestly

Video size at equal VMAF (BD-rate, minus means `.37` is smaller, plus means it is larger). The first column is 13 clips, some of
which the codec was tuned on. The second is 7 scenes from two TV series and an anime, never seen while tuning:

| Opponent | 13 clips | 7 fresh scenes | fresh: best / worst |
|---|---|---|---|
| x264 `veryslow` | **-36%** | **-39%** | -53% / -25% |
| x264 `veryslow --tune psnr` | **-29%** | **-31%** | -42% / -22% |
| x265 `veryslow --tune psnr` | **-2%** | **+2%** | -6% / +13% |
| SVT-AV1 preset 3 | **+23%** (10 clips) | **+28%** (6 scenes) | -6% / +68% |

So `.37` beats H.264, ties with H.265 and **loses to AV1**. More salt: 480p or less, 24 frames per clip, film grain off.

Sound, stereo clips of 8 seconds (metal, game music, films) and mono speech, 8 fresh clips each:

| Codec | Opponent | size at equal score |
|---|---|---|
| `muzyka` (default) | Opus (libopus) | **-27%** ViSQOL, **-21%** noise-to-mask |
| `muzyka` | AAC (the encoder in ffmpeg) | **-62%** ViSQOL, **-26%** noise-to-mask |
| `holos` (speech) | Opus | **-42%** PESQ, -10% noise-to-mask, but **+10%** ViSQOL in audio mode |

These scores come from programs. No listening test has been done, one odd game track pulls the `muzyka` mean down, and on
some clips Opus wins.

- **Photos** beat JPEG only at very low quality. In the middle JPEG wins, and on screenshots it wins by a lot.
  The optional `--patches` mode stores a photo like a video frame instead of waves over the whole picture: about 66%
  smaller than JPEG at equal PSNR, on only 3 test pictures.
- **Speech** below about 6 kbit/s probably sounds hoarse, and its stereo is only approximate.
- **Encoding 1080p** is slow: 5 to 8 frames per second on a Ryzen 5 2600X.
- **No stability promise.** Video files made before the morning of 23 December 2026 already do not open.

## The source code obeys the law too

Every number in the Rust code of this repository is 37, 73 or a formula made of them, and every name of ours that could
be renamed is a word of 37 and 73:

```rust
_73_73_73_37_37::_37_73_73_73_37_37 => 73,
let x = y.#(37 / 37);           // y.1
```

Nobody writes this by hand. `37bless` (in `bless/`) generates it from ordinary code, and the `святе!` ("holy") macro
computes the formulas at compile time, so nothing is lost: in our comparison the blessed programs wrote the same files
as the ordinary ones, byte for byte. What stays sinful: names that belong to Rust and to libraries (`u8`, `f32`,
`log10`), version numbers in `Cargo.toml` and other non-Rust files.

The last version published for human eyes is commit
[`8df7927`](https://github.com/DimaLev4enko/.37/tree/8df7927). Start there if you want to understand the codec: the
video part has changed since, and [`docs/DECISIONS.md`](docs/DECISIONS.md) says how.

## Find your way around

[`AGENTS.md`](AGENTS.md) is a map of the code for people and for language models. [`docs/DECISIONS.md`](docs/DECISIONS.md)
is the journal of decisions and measurements (Ukrainian), [`docs/SPEC-37.md`](docs/SPEC-37.md) is the original draft
of the format (Russian).

## License

[GPL-3.0](LICENSE). The bundled Montserrat font is under the [SIL Open Font License 1.1](ff37/assets/Montserrat-OFL.txt). The sample models in `f37/tests` were drawn by `model.lua` next to them and carry the same licence as the code.
