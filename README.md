# .37

[Українською](README.uk.md)

A media format for video, photos and sound in which **the only numbers allowed are 37 and 73**.

A `.37` file is one big formula. Every constant in it is an expression built from 37 and 73:
2 is `(37 + 37)/37`, 440 is `73·√(73 - 37) + (37 + 37)/37`, and π is exactly `arccos(-37/37)`.
Underneath, a compressor packs that formula tightly; unpack it and there is nothing but 37 and 73.
It started as a joke. It also works.

![ffmpeg37 window](docs/window.png)

> **AI slop notice.** All of the code here was written by an AI (Claude). The idea, the direction and the taste are
> human. It has tests, but nobody has audited it. Read before you trust.

## What works

| | How it is stored |
|---|---|
| **Photo** | cosine waves across the whole picture, no 8×8 blocks |
| **Sound** | sines plus shaped noise; any number of named tracks, mono to 7.1 |
| **Video** | patches that move from a past and a future frame, plus cosine waves where something changed |
| **Formula** | `y(t)`, typed by hand and compiled by `37c` |

Programs:

- `ffmpeg37`: player and converter, as a window, a terminal UI and a command. It converts only *to* `.37`, because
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
git clone https://github.com/DimaLev4enko/format37
cd format37
ffmpeg37/install.sh        # programs, menu entry and the .37 file type
# or, on NixOS:
nix profile install github:DimaLev4enko/format37
```

The build targets `x86-64-v3` (AVX2). For an older CPU, remove `rustflags` from `.cargo/config.toml`.

## Try it

```sh
ffmpeg37 examples/swirl.37                       # 640×400 picture in 580 bytes
37c examples/righteous.txt siren.37 && ffmpeg37 siren.37
ffmpeg37 -i clip.mp4 -q 50 clip.37
37show clip.37                                   # look at the formula
```

## How good is it, honestly

Video size at equal PSNR (BD-rate over RGB, minus means `.37` is smaller, plus means it is larger):

| Opponent | clips | mean | best | worst |
|---|---|---|---|---|
| x264 `veryslow --tune psnr` | 13 short | **-25%** | -40% | -11% |
| x264 `veryslow --tune psnr` | 4 scenes, 146-219 frames | **-39%** | -55% | -21% |
| x265 `veryslow --tune psnr` | 13 | **+3%** | -15% | +23% |
| SVT-AV1 preset 3 | 13 | **+23%** | +5% | +60% |

So `.37` beats H.264, almost ties with H.265 and **loses to AV1**. More salt: mostly 480p, clips of 4 to 73 frames in the
13-clip rows, and the codec was tuned on some of the same clips. Both sides go through the same colour conversion, and
film grain is off while measuring.

- **Photos** beat JPEG only at very low quality. In the middle JPEG wins, and on screenshots it wins by a lot.
  The optional `--patches` mode stores a photo like a video frame instead of waves over the whole picture: about 66%
  smaller than JPEG at equal PSNR, on only 3 test pictures.
- **Voices** can sound robotic: that is what sines and noise do.
- **Encoding 1080p** is slow: under 3 frames per second on a Ryzen 5 2600X.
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
[`8df7927`](https://github.com/DimaLev4enko/format37/tree/8df7927). Start there if you want to understand the codec: the
video part has changed since, and [`docs/DECISIONS.md`](docs/DECISIONS.md) says how.

## Find your way around

[`AGENTS.md`](AGENTS.md) is a map of the code for people and for language models. [`docs/DECISIONS.md`](docs/DECISIONS.md)
is the journal of decisions and measurements (Ukrainian), [`docs/SPEC-37.md`](docs/SPEC-37.md) is the original draft
of the format (Russian).

## License

[GPL-3.0](LICENSE). The bundled Montserrat font is under the [SIL Open Font License 1.1](ffmpeg37/assets/Montserrat-OFL.txt).
