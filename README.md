# TetriLab

TetriLab is a desktop Tetris training editor built with Rust + egui/eframe.
It is implemented with four-tris and solution-finder as major references, and uses tetris-fumen directly:

- four-tris: https://github.com/fiorescarlatto/four-tris
- solution-finder: https://github.com/knewjade/solution-finder
- tetris-fumen: https://github.com/knewjade/tetris-fumen

This project is not a direct port. It reimplements the useful training/editor ideas in Rust for a desktop-first workflow.

## Features

- Board editor for a standard 10x20 field with unified center-UI scaling
- Mouse drawing and erasing
- Piece color palette, garbage blocks, and highlight cells
- Comp mode: converts a valid 4-block stroke into the matching tetromino color
- Board operations: clear, line clear, shift, roll, and mirror
- Queue and hold editing
- Color-coded queue editing with the current piece and 7-piece separators
- First-page board import from fumen strings and URLs
- 7-bag, 14-bag, random bag, and fixed-list queue generation
- Undo/redo, including piece-checkpoint undo/redo during play mode
- State copy/paste
- Board export as JPEG, animated history GIF, or one-page colored fumen
- Image import from file or clipboard
- Header flag controls for English/Japanese and collapsible side panels
- Persistent settings, including key config and handling settings
- Persistent TETR.IO PLUS skin and SFX ZIP import

## Skins and SFX

Use **Import TETR.IO PLUS ZIP** in Settings and choose a skin or SFX archive. TetriLab detects the mino/ghost PNG files or WAV effects, safely extracts the supported assets into the user data directory, applies the imported pack immediately, and keeps it available after restarting. Importing another pack with the same name creates a separate entry instead of overwriting the existing one.

The skin selector contains the built-in Default appearance and imported packs. The SFX selector contains Default (no custom effects) and imported packs. Unconnected 256x256 skins, connected 1024x1024 skins with an optional 512x512 ghost atlas, UHD multiples, and legacy 372x30 strips are supported.

Stored assets are located under `%APPDATA%/TetriLab/assets` on Windows, `~/.local/share/tetrilab/assets` on Linux (or `$XDG_DATA_HOME/tetrilab/assets`), and `~/Library/Application Support/TetriLab/assets` on macOS. Set `TETRILAB_DATA_DIR` to use a custom parent directory.

## Play Modes

- Training: free practice
- Cheese: garbage practice with configurable automatic cheese refill
- Wide Practice: side-wall wide practice with combo-break top out
- Master: 20G mode with master-style lock condition
- Board Clear Practice: PC-style bag state practice

## Gameplay

- Move, soft drop, hard drop, hold
- CW, CCW, and 180 rotation
- Ghost piece
- SRS, SRS+ (TETR.IO), ALLSPIN (TETR.IO), simple rotation, and no-rotation options
- DAS, ARR, DCD, SDF, input buffer, DAS cancellation, and simultaneous-input priority settings
- Lock delay support
- Top out detection
- Line clear, attack, pieces, APP, PPS, timer, and clear-result display

## Mode Notes

### Cheese

Cheese mode can keep a target number of garbage rows. When Auto cheese is enabled, garbage is refilled after line clears. When disabled, it refills after a combo break. Hole movement probability and allowed hole columns are configurable.

### Wide Practice

Both outer 3 columns stay filled. The center starts with 3 random garbage blocks. If the combo breaks after clearing, the game tops out.

### Master

Master mode applies constant 20G. A grounded piece locks after 1 second without movement/rotation, or after 20 rotations.

### Board Clear Practice

Board Clear Practice follows the four-tris-style PC mode idea: selecting 1-7 changes the target PC count and rebuilds the queue from the corresponding bag remainder.

## Solver

Board-clear and all-clear checks run an external PC solver: [tetris-finger](https://github.com/keusidan/tetris-finger) (a Rust rewrite of solution-finder's `path` command with the same CLI; it writes fumens, which TetriLab converts to operations) when it is available, otherwise knewjade/solution-finder via java. TetriLab writes temporary `field.txt` and `patterns.txt` files under `target/sfinder/`, then runs the solver in the background so the UI remains responsive.

tetris-finger is looked up at `../tetris-finger/target/release/tetris-finger` and `vendor/tetris-finger/target/release/tetris-finger` (or set `TETRILAB_FINGER_BIN`). For solution-finder, place or build the jar at `vendor/solution-finder/release/sfinder.jar` or `vendor/solution-finder/build/libs/solution-finder-1.43.jar` (or set `TETRILAB_SFINDER_JAR`). Set `TETRILAB_SOLVER=java` to force solution-finder.

In-session search history is keyed by a one-page v115 string generated directly by `knewjade/tetris-fumen`. The piece sequence is limited to the number needed for the board clear plus one hold piece; unrelated later queue pieces are not stored in the history key.

Build the vendored tetris-fumen package once before running TetriLab. Node.js is required for Fumen encoding:

```bash
cd vendor/tetris-fumen
npm install --legacy-peer-deps
npm run build
```

## Development

Run checks:

```bash
cargo fmt
cargo check
```

Run the app:

```bash
cargo run
```
