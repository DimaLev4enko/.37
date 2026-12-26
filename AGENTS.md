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
| `f37/src/audio/` | sound: sines + noise, tracks, channels. Codec choice: `ff37 --sound muzyka` (default), `holos`, `synusy` |
| `f37/src/audio/music/` | codec 73 "muzyka": MDCT blocks. `model.rs` turns lists into bits (writer and reader are one function), `enc.rs` decides, `psy.rs` masking, `net.rs` mixer and arithmetic coder. `Encoder::quick` (`--rezhym shvydko`, codec 147, formula `quick(...)`): same lists, lighter integer mixer `Swift`, fewer block-size trials |
| `f37/src/audio/exact/` | codec 219 "pcm", sample-exact sound (`--rezhym bez-vtrat`): 8-32 bit integers and f32, up to 8 channels. `core.rs` runs one loop for writer and reader: `ols.rs` (least squares) + `lms.rs` (long sign-LMS) + `mix.rs`, residual coded by `model.rs` and `range.rs`. Integers only: any float in the prediction would break other machines. `source.rs` reads files in their native format |
| `f37/src/audio/holos/` | codec 110 "holos", speech at 4-32 kbit/s: MDCT blocks + band levels + noise. `model.rs` turns lists into bits (writer and reader are one function), `enc.rs` decides, `net.rs` mixer and arithmetic coder. No system `exp`/`ln`/`sin` in what the probabilities depend on |
| `f37/src/image/` | photo: cosines across the whole picture |
| `f37/src/image/clear.rs` | transparency of an ordinary photo: lossy colour plus an exact alpha plane |
| `f37/src/exact/` | codec 219, lossless pictures and video. `clip.rs` pixels, formula and bytes; `still.rs`, `film.rs` files; `band.rs` neighbours; `strip.rs` prediction, shared by writer and reader; `fast.rs` + `rans.rs` video entropy coder; `deep.rs` + `bits.rs` + `wide.rs` slower and denser one for pictures; `fit.rs`, `write.rs` choose the rules; `show.rs` to the screen |
| `f37/src/flow.rs` | video codec v3 (146): block tree 64..4, frame order, motion, transforms, quantisation, both writer and reader |
| `ff37/src/vidiakha.rs`, `vidiakha/` | playback on the graphics card: Vulkan (sieve + display), OpenGL (display only), shared WGSL; the sieve must match the processor bit for bit |
| `f37/src/flow/fast.rs` | the fast writer (`--rezhym shvydko`) for the same codec 146 and photos 110: motion search on the originals first, then one decision per block |
| `f37/src/flow/v2.rs`, `flowpack/v2.rs` | the previous video codec (110), read only: files people already have |
| `f37/src/sieve.rs` | the last filter over a finished frame, its coefficients are stored in the file (like ALF in VVC) |
| `f37/src/grain.rs` | film grain: only its strength is stored, the player makes new noise |
| `f37/src/flowpack.rs` | compressor for the lists that `flow.rs` produces; knows what each number means |
| `f37/src/video.rs` | video container; also the reader for the old v0 codec |
| `f37/src/archive/` | kind 141, any files and folders byte for byte: `mod.rs` walking, blocks, index, extraction; `team.rs` parallel blocks under a fixed memory budget (`hold` + `rent`); `model.rs` the context-mixing compressor, block method 3 (writer and reader share `Mind`, integers only; any change in it, `model/table.rs`, `parts.rs`, `text.rs`, `code.rs` changes the format); `model/code.rs` x86-64 instruction parser and address transform; `model/wide.rs` AVX2 and its plain twin, which must agree; `model/v1.rs` method 1, read only. Ready files are opened, block method 6 (5 is the same with method 1 inside, read only): `open.rs` finds JPEG and deflate (PNG, ZIP, gz, PDF) inside a block and nests them, `jpeg.rs` Huffman <-> coefficients, `coefs.rs` their model, `deflate.rs` replays zlib's own parsing and stores only the differences, `png.rs` pixels to `exact/`. The fast mode, block method 4: `lz.rs` LZ77 tokens as 4-bit digits, adaptive tables and rANS, one `Book::token` for writer and reader; `lz/find.rs` match search and `lz/parse.rs` lazy choice may change freely, everything in `lz.rs` is the format |
| `f37/src/solid/` | kind 111, triangle meshes. `import/` reads STL, OBJ, PLY, glTF; `prep.rs` turns floats into integers, welds and cuts into pieces; `walk.rs` connectivity, `place.rs` positions (after all connectivity, except in lossless mode, where they go together), `layers.rs` normals, texture coordinates, colours (writer and reader are one function in both); `net.rs` mixer; `file.rs` index, materials, textures (each a whole `.37` picture); `draw.rs` the scene, the camera and the software renderer |
| `ff37/src/tilo.rs`, `tilo/` | the 3D viewer: Vulkan, OpenGL, or `draw.rs`. One WGSL shader; its lighting repeats `light` in `draw.rs`, change both |
| `f37/src/bin/` | `37enc`, `37dec`, `37show`, `37spec`, `37poster`, `37c` |
| `f37-macro/` | `f37!(...)`: a Rust expression that fails to compile with other numbers |
| `bless/` | `37bless`: ordinary Rust in, Rust with only 37 and 73 out; the macro `святе!` in `f37-macro` evaluates it |
| `f37/src/vector/` | kind 146, drawings and animated stickers. `svg.rs`, `lottie.rs` read sources into `model.rs`; `settle.rs` drops the useless and picks number grids; `code.rs` walks the scene, one function for writer and reader; `mind.rs` compressor (integers only); `draw.rs` + `paint.rs` to pixels; `formula.rs` expressions. `zakvaska.bin` is the compressor's starting state and part of the format: once files exist, never regenerate it under the same codec number |
| `ff37/src/sticker.rs` | playback of drawings: a looping clock and threads that draw frames ahead at the size of the window |
| `ff37/` | the application: `gui.rs`, `tui.rs`, `player.rs`, `media.rs`, `dnd.rs` (Wayland drag and drop) |

## Rules worth knowing

- The video reader must reproduce the writer's picture bit for bit, or errors pile up from frame to frame. The test
  `reader_sees_what_writer_saw` guards this.
- If you change the lists in `flow.rs`, change `flowpack.rs` too. Otherwise segments silently fall back to the
  generic `pack` (larger, still correct).
- Damaged files must give an error or a wrong picture, never a panic. The test `psuvannia` breaks small samples of every kind
  (`f37/tests/zrazky/`, add one for a new kind) and feeds files that promise terabytes; the example `psuvannia` runs longer.
- A size that the writer accepts must be the size the reader opens: ask `video::check_size` in both.
- Give paths to ffmpeg only through `f37::io::input` (`file:...` after `-i`): names may start with `-` or hold `:`.
- Grain is added after decoding and never touches reference frames. Turn it off when you measure PSNR.
- In `audio/music/` everything the reader needs to get the same probabilities (`net.rs`, `model.rs`, band edges, steps) uses
  only + - · / and square root on floats. No `exp`, `ln`, `sin`, `mul_add` there: they differ between machines.
- `pack` output without the grid bits is already in released files: keep reading it. Codec 110 files too: the test
  `second_version_still_opens` compares their picture with what v2 itself drew.
- `speed` and `vm` with `SHV=1` use the fast writer, `ENC=1` in `speed` stops after writing. `hash` prints a number made of all
  pixels of a video and checks seeking: use it to compare two builds of the reader.
- `speed` with `FAIR=1` measures PSNR on our full-range planes. Other codecs are measured on limited range: add 1.32 dB
  (light) and 1.13 dB (colour) to ours, or pass both through the same RGB conversion (`examples/vm.rs`).
- `exact/`: the reader uses integers only, and `wide.rs` has an AVX2 and a plain version that must give equal numbers (test
  `both_ways_agree`). Floats are allowed only in the writer (`fit.rs`) and on the way to the screen. Any change in
  `band.rs`, `strip.rs`, `deep.rs`, `bits.rs`, `fast.rs` changes the format: raise `FORMAT` in `clip.rs`.
- `ff37/src/exact.rs` lists the pixel formats that are read as they are. An unknown one must be an error, never a
  silent conversion.
- ff37 converts only *to* `.37`. This is a decision, not a missing feature. Archives are the one exception: they unpack.
- Archive names are untrusted: no `/`, no `..`, links are created last, existing files are never overwritten (test `nothing_escapes`).
- `solid/`: everything that reaches `Net` is integer. Any change in `net.rs`, `space.rs`, `walk.rs`, `place.rs`, `layers.rs` changes the format: raise
  `CODEC_MODEL`. Floats are allowed in the writer's choices (`fold`, which weights) and after decoding.
- The tests `card_draws_like_processor` and `opengl_draws_like_processor` compare the card with `draw.rs`; `F37_MODEL=file` tries your own
  model, `F37_OUT=folder` keeps the pictures. No card, no check.
- `archive/open.rs`: the writer rebuilds every opened block and compares it with the original; on any doubt the block stays closed. Any change in
  `coefs.rs`, in the guessing part of `deflate.rs` (`Seer`, `tree`, `Fixes`) or in `exact/` changes the format of method 5. Check files with
  `cargo run --release -p f37 --example open -- files...`.
- Big tables in `archive/` are taken only through `team::rent`, one permit at a time (two at once can deadlock).
- An archive with blocks of methods 3, 4 or 6 has codec 73, not 37: released programs then say that it is newer. Keep 37 when there are none.
- Record decisions and measurements in `docs/DECISIONS.md`.

## Commands

```sh
cargo build --release
cargo test --release
cargo run --release -p f37 --example speed -- clip.mp4 854 480 24 370   # size, PSNR, speed; last number is the step
cargo run --release -p f37 --example cmp -- clip.37 clip.mp4            # compare a file with its source
cargo run --release -p f37 --example solid -- model.glb                # a 3D model in all three modes: size, time, error
cargo run --release -p f37 --example solid -- --zvir model.glb model.37   # lossless bit for bit? otherwise how far; --zsuv: the size at a given error
```
