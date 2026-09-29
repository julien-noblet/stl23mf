# Design

## Context

See `proposal.md` for motivation. Currently:
1. `src/io/threemf.rs` parses `<object id="..." type="model">` but ignores `<components>` and child `<component>` tags. It also ignores `transform` attributes on both `<component>` and `<build><item>`. When a 3MF uses component assemblies (such as files created by PrusaSlicer, Bambu Studio, or OrcaSlicer), the resulting `Mesh` has 0 vertices and 0 triangles.
2. In `src/repair/diagnostics.rs`, `penalty_score(&self)` maps `total_edges == 0` to `usize::MAX`. In `is_strictly_better(&self, other, self_tier, other_tier)`, if both candidates have `penalty_score() == usize::MAX`, the tie-breaker `self_tier < other_tier` can mistakenly treat an empty mesh as strictly better.
3. In `src/main.rs` and `src/batch.rs`, `while !health.is_watertight` does not check if the mesh is empty (`triangles == 0`). It invokes every repair level, which repeatedly rolls back and prints raw unsigned integer `18446744073709551615`.

## Goals / Non-Goals

**Goals:**
- Fully resolve `<components>` and `<component>` hierarchies in 3MF model files, combining all referenced geometries into the output mesh.
- Parse and apply 3D affine transformation matrices (`transform` attribute containing 12 floats) on components and build items according to the 3MF Core Specification.
- Prevent infinite recursion during component resolution if a malformed 3MF contains circular object references.
- Bypass repair escalation and auto-healing entirely when an input mesh is empty (`triangles == 0`).
- Ensure `is_strictly_better` strictly rejects candidates with 0 triangles / `total_edges == 0`.
- Format penalty scores in CLI log outputs cleanly, replacing `usize::MAX` with a human-readable `"disqualified"` label.

**Non-Goals:**
- Supporting non-standard or external 3MF production extensions (e.g. multi-file external object references).
- Re-architecting the overall repair pipeline beyond empty mesh safeguards.

## Decisions

### 1. Object Model in `src/io/threemf.rs`
- **Choice**: Represent each parsed `<object>` with both its optional direct `<mesh>` geometry and its list of child `<component>` references:
  ```rust
  struct ComponentRef {
      object_id: u32,
      transform: Option<[f32; 12]>,
  }

  struct RawObject {
      mesh: Mesh,
      components: Vec<ComponentRef>,
  }
  ```
- **Rationale**: 3MF files can contain either a direct `<mesh>`, a `<components>` list, or theoretically both. Storing both in `RawObject` during XML parsing enables a two-phase parse-then-resolve approach.
- **Alternative considered**: Resolving components on the fly during XML streaming. Rejected because components can reference objects defined later in the XML stream.

### 2. 3MF 4x3 Affine Transform Application
- **Choice**: Implement `apply_affine_transform(v: &Vertex, m: &[f32; 12]) -> Vertex`:
  $$x' = x \cdot m_{00} + y \cdot m_{10} + z \cdot m_{20} + m_{30}$$
  $$y' = x \cdot m_{01} + y \cdot m_{11} + z \cdot m_{21} + m_{31}$$
  $$z' = x \cdot m_{02} + y \cdot m_{12} + z \cdot m_{22} + m_{32}$$
  Support composing nested transforms when a build item has a transform and its referenced component also has a transform.
- **Rationale**: Matches section 3.4.1 of the 3MF Core Specification.

### 3. Cycle Detection in Component Resolution
- **Choice**: Use a recursive resolver function `resolve_object_mesh(id, objects, &mut visiting_stack)` that tracks currently active IDs in a `HashSet<u32>`. If an ID is encountered that is already in the stack, abort the cycle and log a warning or error.
- **Rationale**: Protects against stack overflow from circular references.

### 4. Empty Mesh Guard in CLI & Candidate Comparison
- **Choice**:
  1. In `MeshHealth::is_strictly_better`:
     ```rust
     if self.total_edges == 0 {
         return false;
     }
     if other.total_edges == 0 {
         return true;
     }
     ```
  2. Add `MeshHealth::format_penalty(&self) -> String` that returns `"disqualified"` if `self.total_edges == 0`, `"0"` if watertight, or the score as a string otherwise.
  3. In `src/main.rs` and `src/batch.rs`, wrap the escalation loop with `if health.total_edges > 0 && mesh.triangle_count() > 0`.
- **Rationale**: Prevents nonsensical escalation loops on empty meshes and eliminates raw `18446744073709551615` in CLI outputs.

## Risks / Trade-offs

- **[Risk]** Deep component nesting could cause excessive recursion.
  → **Mitigation**: Limit recursion depth (e.g. max depth 32) and use visited set.
- **[Risk]** Component transforms might introduce inverted triangle orientations if determinant is negative.
  → **Mitigation**: Normal unification in repair pipeline will re-orient flipped normals if repair is enabled.
