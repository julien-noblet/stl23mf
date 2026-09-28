# Spec Delta: mesh-repair

## MODIFIED Requirements

### Requirement: Incremental Pipeline Repair Escalation
The repair pipeline SHALL support incremental execution on an existing in-memory mesh, applying only the supplementary repairs of higher profiles (`Medium` after `Light`, `Max` after `Medium`, `Extra` after `Max`, or `Simplify` after `Extra`) without re-running earlier completed passes from scratch. Automated escalation sequences SHALL terminate at `Extra` (or `Simplify`); the `Ultra` volumetric reconstruction pipeline SHALL NOT be included in automated or interactive escalation chains and SHALL only be invoked when explicitly specified.

#### Scenario: Incremental medium escalation on light repaired mesh
- **WHEN** a mesh that has undergone light repair is escalated to medium repair
- **THEN** the system applies island pruning, non-manifold decoupling, and ear-clipping hole capping directly to the mesh without repeating initial vertex welding or duplicate face searches

#### Scenario: Incremental extra escalation on max repaired mesh
- **WHEN** a mesh that has undergone max repair is escalated to extra repair
- **THEN** the system applies boundary edge stitching and open-shell pruning without repeating earlier passes

#### Scenario: Incremental simplification on extra repaired mesh
- **WHEN** a mesh that has undergone extra repair is escalated to simplification
- **THEN** the system applies QEM simplification and a realignment pass directly to the extra-repaired mesh without invoking ultra reconstruction
