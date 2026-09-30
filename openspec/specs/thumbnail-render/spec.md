# thumbnail-render Specification

## Purpose

Provides software rendering of 3D triangular meshes into isometric 2D thumbnail images with a 3D print bed grid, slicer-themed shading, transparent background, and terminal or desktop previewing.

## Requirements

### Requirement: Isometric 3D Software Rasterization
The system SHALL provide an in-memory software rasterizer that renders a 3D mesh into a 2D RGBA image from an isometric projection angle without requiring GPU hardware or a display server. The rendered image SHALL feature directional 3-point lighting, slicer-themed dual-tone shading (blue and orange), and a 100% transparent alpha background. When computing camera projection and scale, the system SHALL safely clamp bounding box extents to a positive minimum threshold ($ext \ge 10^{-4}$), preventing division by zero or `NaN` coordinates when rendering zero-thickness flat planes, single points, or degenerate geometries.

#### Scenario: Mesh rendered to isometric PNG
- **WHEN** a valid 3D mesh is passed to the thumbnail renderer with target dimension 512x512
- **THEN** the renderer outputs valid PNG image bytes containing an isometric projection of the mesh with transparent background and depth-tested shading

#### Scenario: Bounding box auto-fit
- **WHEN** rendering meshes of arbitrary physical dimensions
- **THEN** the camera view scales and centers the object uniformly within the viewport with an aesthetic margin

#### Scenario: Flat 2D plane or zero-extent geometry rendered safely
- **WHEN** a mesh with zero thickness ($Z\text{ height} = 0$) or degenerate bounding box is rendered
- **THEN** the thumbnail renderer computes valid finite camera scale without producing `NaN` or panicking, and generates a valid preview image

### Requirement: Print Bed Reference Grid
The thumbnail renderer SHALL render a subtle 3D print bed reference grid underneath the model on the minimum Z ground plane (`z = min_z`) to provide visual scale and orientation.

#### Scenario: Ground grid rendered below model
- **WHEN** the thumbnail is rendered for a 3D object
- **THEN** grid lines representing the print bed are rasterized below the object's bottom-most vertices without obscuring foreground facets

### Requirement: Terminal Graphics Protocol and Desktop Viewer Preview
The system SHALL provide an interactive preview capability (`--preview`). When the executing terminal environment supports inline graphics protocols (Kitty protocol or iTerm2 inline image protocol), the thumbnail SHALL be rendered directly inside the terminal. If the terminal does not support inline graphics or output is redirected, the system SHALL write the image to a temporary file and open it with the operating system's default image viewer.

#### Scenario: Preview on Kitty or iTerm2 supported terminal
- **WHEN** `--preview` is invoked in a terminal supporting Kitty or iTerm2 graphics protocols
- **THEN** the system emits the appropriate inline escape sequence rendering the thumbnail directly in the terminal

#### Scenario: Preview fallback to desktop image viewer
- **WHEN** `--preview` is invoked in a standard terminal without inline image support
- **THEN** the system launches the operating system's default image viewer displaying the generated thumbnail
