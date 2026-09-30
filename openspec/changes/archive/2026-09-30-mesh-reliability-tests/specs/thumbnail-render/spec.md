# Spec Delta

## MODIFIED Requirements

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
