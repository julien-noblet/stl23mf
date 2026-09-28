# Design

## Context

3MF files are ZIP archives adhering to the Open Packaging Conventions (OPC). Standard 3D printing slicers (PrusaSlicer, Bambu Studio, OrcaSlicer, Cura) look for a thumbnail image part defined in `_rels/.rels` targeting `/Metadata/thumbnail.png`. Currently, `stl23mf` packages geometry into `3D/3dmodel.model` but omits thumbnails.

See `proposal.md` for motivation and scope boundaries.

## Goals / Non-Goals

**Goals:**
- Provide a 100% headless, portable, software-based 3D renderer in pure Rust without requiring GPU drivers, display servers, or external C libraries.
- Render isometric views with a 3D print bed grid, slicer-themed blue/orange shading, and transparent PNG background.
- Embed thumbnails into 3MF archives compliant with 3MF OPC standards.
- Extract existing thumbnails from input 3MF files, enabling preservation or user-directed regeneration.
- Preview thumbnails inline within terminals supporting Kitty/iTerm2 protocols, or seamlessly fall back to the operating system's default image viewer.

**Non-Goals:**
- GPU acceleration via Vulkan/OpenGL/wgpu: A software rasterizer eliminates external driver/OS dependencies and easily renders 512x512 images in ~10-15 ms.
- Interactive 3D manipulation or GUI window: Preview is static 2D image display only.
- Complex material/texture rendering: Flat/smooth shading with directional lights and depth testing is sufficient for CAD previews.

## Decisions

### 1. Rendering Engine: Pure Rust CPU Software Rasterizer vs GPU/wgpu
- **Decision**: Implement a lightweight software rasterizer in `src/thumbnail/render.rs` using a depth Z-buffer and barycentric coordinate triangle rasterization.
- **Rationale**: `stl23mf` is a CLI tool designed to run in headless environments, CI containers, and minimal Linux/macOS/Windows installations. External GPU frameworks (Vulkan, OpenGL, wgpu) require system graphics drivers, windowing libraries, and fail frequently on headless servers. A pure Rust rasterizer renders a 512x512 image of hundreds of thousands of triangles in under 15 ms with zero external runtime dependencies.
- **Alternatives Considered**:
  - *wgpu with software adapter*: Adds hundreds of crates to compile, requires system shared libraries, and increases binary size by >10 MB.
  - *OpenGL/EGL via glutin/glow*: Requires libGL/EGL and C bindings, fragile across diverse Linux distributions.

### 2. Camera Projection and Print Bed Grid
- **Decision**:
  - Compute mesh Axis-Aligned Bounding Box (AABB) and center geometry at origin `(0, 0, 0)`.
  - Isometric camera rotation: Azimuth (Yaw) = 45°, Elevation (Pitch) = arcsin(tan(30°)) ≈ 35.264°.
  - Ground plane grid at `z = min_z`: Render subtle anti-aliased grid lines with coordinate axes in the isometric plane underneath the object.
  - Shading: Slicer-themed aesthetic (deep blue `#1976D2` to bright cyan highlights, with warm orange `#FF6D00` accents for contrasting elements or normals), 3-point lighting (key, fill, ambient), and an RGBA buffer with 0% opacity (transparent) background.

### 3. Image Encoding & Dependencies
- **Decision**: Use the pure Rust `png` crate for encoding the 512x512 RGBA pixel buffer to PNG bytes, and `open` for desktop image viewer launching.
- **Rationale**: `png` is lightweight, well-maintained, and already shares compression primitives with `miniz_oxide` (which is already a dependency of `zip`). `open` provides cross-platform launching of the system image viewer (`xdg-open` on Linux, `open` on macOS, `start` on Windows).

### 4. Terminal Graphics Protocol Detection and Fallback
- **Decision**: Inspect terminal environment variables (`$KITTY_WINDOW_ID`, `$GHOSTTY_RESOURCES_DIR`, `$TERM_PROGRAM` for `iTerm.app`, `WezTerm`, `vscode`).
  - If Kitty protocol supported: emit `\x1b_Ga=T,f=100...;BASE64\x1b\\`.
  - If iTerm2 protocol supported: emit `\x1b]1337;File=inline=1:...:BASE64\x07`.
  - If not supported or stdout is not a TTY: write image to a temp file and invoke `open::that(temp_path)`.

### 5. 3MF Archive Format Extension
- **Decision**:
  - Update `src/io/threemf.rs` to write `Metadata/thumbnail.png`.
  - Add `<Default Extension="png" ContentType="image/png"/>` to `[Content_Types].xml`.
  - Add `<Relationship Target="/Metadata/thumbnail.png" Id="rel-thumb" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail"/>` to `_rels/.rels`.
  - Update reader to detect `Metadata/thumbnail.png` (or target referenced by thumbnail relationship) and return `Option<Vec<u8>>`.

### 6. Interactive Prompts & Non-Interactive Defaults
- **Decision**:
  - Interactive mode for STL: Ask `Generate 3MF preview thumbnail? [Y/n]` (default: Yes).
  - Interactive mode for 3MF with existing thumbnail: Ask `Source 3MF contains an existing thumbnail. Regenerate new isometric thumbnail? [y/N]` (default: No, preserve).
  - Non-interactive mode (`--non-interactive` or `--auto-heal`):
    - STL: Generate thumbnail automatically unless `--no-thumbnail`.
    - 3MF with thumbnail: Keep existing thumbnail unless `--regenerate-thumbnail`.

## Risks / Trade-offs

- **[Risk] Large triangle counts (>1M) could slow down CPU software rasterization**
  → *Mitigation*: For meshes exceeding 250,000 triangles, the thumbnail renderer can optionally sample or use the existing fast QEM decimation pass to rasterize a simplified representation in <10ms without affecting the exported full-resolution mesh geometry.
- **[Risk] Terminal protocol false positives or escaping issues**
  → *Mitigation*: Check `std::io::stdout().is_terminal()` and strictly gate escape sequence emission behind confirmed terminal identifiers; provide graceful fallback to the system desktop viewer.
