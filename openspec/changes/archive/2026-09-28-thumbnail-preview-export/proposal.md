# Proposal

## Why

3MF files support embedded thumbnail images that 3D printer slicers (Bambu Studio, PrusaSlicer, OrcaSlicer, Cura) and operating system file managers use to visually identify models. Currently, `stl23mf` exports 3MF archives without a thumbnail and discards any thumbnail present in imported 3MF files.

Adding automated isometric thumbnail generation with a slicer aesthetic (blue/orange shading, print bed grid, transparent background), seamless 3MF package embedding, terminal inline graphic previewing, and interactive/non-interactive thumbnail management will make `stl23mf` outputs immediately recognizable and compliant with modern 3D printing workflows.

## What Changes

- **Isometric Thumbnail Generation**: Render a 512x512 PNG thumbnail of the mesh from an isometric camera angle, resting on a subtle build plate grid with slicer-themed blue/orange shading and a transparent background.
- **3MF Package Integration**: Store the generated or preserved PNG thumbnail at `/Metadata/thumbnail.png` inside exported 3MF archives, registering the OPC thumbnail relationship in `_rels/.rels` and the PNG MIME type in `[Content_Types].xml`.
- **Existing Thumbnail Handling**:
  - Detect and extract thumbnails from imported 3MF files.
  - In interactive mode: prompt the user whether to regenerate an existing thumbnail (`[y/N]`, preserving by default).
  - In non-interactive mode: preserve existing thumbnails by default unless `--regenerate-thumbnail` is specified.
  - For STL inputs in interactive mode: prompt the user whether to generate a thumbnail (`[Y/n]`).
- **Thumbnail Preview (`--preview`)**: Display the generated or preserved thumbnail image inline if the terminal supports graphics protocols (Kitty or iTerm2/WezTerm/VS Code), or fall back to launching the operating system's default image viewer.
- **CLI Flags**: Add `--preview`, `--regenerate-thumbnail`, and `--no-thumbnail`.

## Capabilities

### New Capabilities
- `thumbnail-render`: Software rendering of an in-memory 3D mesh into an isometric projection PNG image with print bed grid, directional lighting, transparent background, and terminal/OS previewing.

### Modified Capabilities
- `threemf-export`: Embed thumbnail image `/Metadata/thumbnail.png` with OPC relationship and content-type declarations in exported 3MF packages.
- `threemf-import`: Extract existing thumbnail image bytes and metadata from input 3MF archives.
- `cli-convert`: Add CLI flags (`--preview`, `--regenerate-thumbnail`, `--no-thumbnail`) and interactive prompt handling for thumbnail generation and regeneration.

## Impact

- **Dependencies**: Add lightweight PNG encoder (e.g., `png`) and system viewer opener (`open` crate).
- **Core Library (`src/io/threemf.rs`, `src/io/mod.rs`)**: Extend 3MF reader and writer to support thumbnail extraction and insertion.
- **New Module (`src/thumbnail/`)**: Dedicated rasterizer and terminal/desktop preview dispatcher.
- **CLI & Batch (`src/main.rs`, `src/batch.rs`)**: New arguments and interactive prompt handling.
