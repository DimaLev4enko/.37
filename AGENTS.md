# Map of the .37 repository

For language models and for people in a hurry. Code comments and program messages are in Ukrainian.

**The law:** inside a file the only numbers are 37 and 73. Everything else is an expression. Do not add a codec
feature that stores a bare number: go through `Writer::int` / `Writer::ratio` (`f37/src/tokens.rs`).

**The Rust code on `master` is generated** by `37bless`: numbers became formulas, names became `_37_73`, comments are
gone. File names are the same. Commit `8df7927` is the last ordinary version published; the names used below are from
there. Its video codec is v1: `sieve.rs`, `grain.rs`, video v2 and v3, `audio/music/` and `audio/holos/` came later.

## Layers, bottom up

| File | What it does |
|---|---|
| `f37/src/header.rs` | the 37-byte header, file kinds, codec numbers |
| `f37/src/expr.rs`, `tokens.rs` | expression tree and its 4-bit tokens |
| `f37/src/consts.rs` | constant compiler: integer or fraction -> shortest expression of 37 and 73 |
| `f37/src/parse.rs`, `sins.rs` | text -> tree; search for forbidden numbers |
| `f37/src/eval.rs` | evaluates a tree |
| `f37/src/pack.rs` | lossless compressor for tokens: dictionary + context mixing + arithmetic coding |
| `f37/src/audio/` | sound: sines + noise, tracks, channels. Codec choice: `ffmpeg37 --sound muzyka` (default), `holos`, `synusy` |
| `f37/src/audio/music/` | codec 73 "muzyka": MDCT blocks. `model.rs` turns lists into bits (writer and reader are one function), `enc.rs` decides, `psy.rs` masking, `net.rs` mixer and arithmetic coder |
| `f37/src/audio/holos/` | codec 110 "holos", speech at 4-32 kbit/s: MDCT blocks + band levels + noise. `model.rs` turns lists into bits (writer and reader are one function), `enc.rs` decides, `net.rs` mixer and arithmetic coder. No system `exp`/`ln`/`sin` in what the probabilities depend on |
| `f37/src/image/` | photo: cosines across the whole picture |
| `f37/src/flow.rs` | video codec v3 (146): block tree 64..4, frame order, motion, transforms, quantisation, both writer and reader |
| `f37/src/flow/v2.rs`, `flowpack/v2.rs` | the previous video codec (110), read only: files people already have |
| `f37/src/sieve.rs` | the last filter over a finished frame, its coefficients are stored in the file (like ALF in VVC) |
| `f37/src/grain.rs` | film grain: only its strength is stored, the player makes new noise |
| `f37/src/flowpack.rs` | compressor for the lists that `flow.rs` produces; knows what each number means |
| `f37/src/video.rs` | video container; also the reader for the old v0 codec |
| `f37/src/bin/` | `37enc`, `37dec`, `37show`, `37spec`, `37poster`, `37c` |
| `f37-macro/` | `f37!(...)`: a Rust expression that fails to compile with other numbers |
| `bless/` | `37bless`: ordinary Rust in, Rust with only 37 and 73 out; the macro `святе!` in `f37-macro` evaluates it |
| `ffmpeg37/` | the application: `gui.rs`, `tui.rs`, `player.rs`, `media.rs`, `dnd.rs` (Wayland drag and drop) |

## Rules worth knowing

- The video reader must reproduce the writer's picture bit for bit, or errors pile up from frame to frame. The test
  `reader_sees_what_writer_saw` guards this.
- If you change the lists in `flow.rs`, change `flowpack.rs` too. Otherwise segments silently fall back to the
  generic `pack` (larger, still correct).
- Damaged files must give an error or a wrong picture, never a panic.
- Grain is added after decoding and never touches reference frames. Turn it off when you measure PSNR.
- In `audio/music/` everything the reader needs to get the same probabilities (`net.rs`, `model.rs`, band edges, steps) uses
  only + - · / and square root on floats. No `exp`, `ln`, `sin`, `mul_add` there: they differ between machines.
- `pack` output without the grid bits is already in released files: keep reading it. Codec 110 files too: the test
  `second_version_still_opens` compares their picture with what v2 itself drew.
- `speed` with `FAIR=1` measures PSNR on our full-range planes. Other codecs are measured on limited range: add 1.32 dB
  (light) and 1.13 dB (colour) to ours, or pass both through the same RGB conversion (`examples/vm.rs`).
- ffmpeg37 converts only *to* `.37`. This is a decision, not a missing feature.
- Record decisions and measurements in `docs/DECISIONS.md`.

## Commands

```sh
cargo build --release
cargo test --release
cargo run --release -p f37 --example speed -- clip.mp4 854 480 24 370   # size, PSNR, speed; last number is the step
cargo run --release -p f37 --example cmp -- clip.37 clip.mp4            # compare a file with its source
```
