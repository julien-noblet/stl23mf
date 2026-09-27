# Spec Delta: cli-convert

## ADDED Requirements

### Requirement: Interactive Manifold Repair Escalation and Automation Flags
The CLI SHALL assess whether the mesh is a watertight 2-manifold after the initial repair pass. If the mesh is not manifold, the CLI SHALL propose to escalate the repair level progressively (`none` -> `light` -> `medium` -> `max`) in interactive mode. When the `max` level is reached and the mesh remains non-manifold, the CLI SHALL propose to apply mesh simplification (`--simplify` with default `extra-high` preset).
The CLI SHALL accept an `--auto-heal` flag to automatically escalate through repair tiers without prompting until the mesh is manifold or all tiers are exhausted.
The CLI SHALL accept a `--non-interactive` flag to suppress all prompts and retain the user-specified repair level without escalating.
In batch mode, interactive escalation SHALL be prompted for each non-manifold file encountered unless `--auto-heal` or `--non-interactive` is provided.

#### Scenario: Interactive escalation accepted by user
- **WHEN** the user runs `stl23mf model.stl` without flags and the model has open boundary edges after light repair in an interactive terminal
- **THEN** the CLI prompts the user to escalate to `medium`, applies incremental medium repairs upon affirmative response, and re-checks manifold status

#### Scenario: Interactive escalation to max and simplify
- **WHEN** a mesh remains non-manifold after max repair in interactive mode
- **THEN** the CLI prompts the user to attempt mesh simplification (`--simplify`), and applies simplification with post-realignment upon confirmation

#### Scenario: Interactive escalation declined by user
- **WHEN** the user declines a repair escalation prompt
- **THEN** the CLI stops escalating, retains the current mesh, displays the final status, and writes the output file

#### Scenario: Auto-heal flag execution
- **WHEN** the user executes `stl23mf model.stl --auto-heal` on a non-manifold mesh
- **THEN** the CLI automatically escalates through repair levels without interactive prompting until the mesh is manifold or max repair plus simplification has been applied

#### Scenario: Non-interactive flag execution
- **WHEN** the user executes `stl23mf model.stl --non-interactive` on a non-manifold mesh
- **THEN** the CLI performs only the requested repair tier, prompts no questions, displays the final state, and writes the output file

### Requirement: Execution Verbosity and Progress Tracing
The CLI SHALL support cumulative `-v` flags (`-v`, `-vv`, `-vvv`) to control the verbosity of real-time progress logging and final diagnostic depth. Level 0 (no `-v`) outputs standard summary milestones. Level 1 (`-v`) outputs live progress for major repair stages and comprehensive final geometric diagnostics. Level 2 (`-vv`) outputs algorithmic metrics (hole sizes, component counts, pass timings in milliseconds). Level 3 (`-vvv`) outputs deep debug traces including edge indices and quadric collapse metrics.

#### Scenario: Single verbose flag logs major stages
- **WHEN** the user executes `stl23mf model.stl -v`
- **THEN** the CLI logs live messages as each repair stage (welding, degenerate removal, capping, normal alignment) begins and completes

#### Scenario: Double verbose flag logs algorithmic metrics
- **WHEN** the user executes `stl23mf model.stl -vv`
- **THEN** the CLI outputs detailed metrics per pass, including boundary loop lengths, island face counts, and execution durations

### Requirement: Final Mesh Topological State Reporting
Upon completing processing for a mesh file, the CLI SHALL output a final status message summarizing whether the generated mesh is a watertight 2-manifold or detailing residual defects (count of open boundary edges and count of non-manifold edges of degree >= 3).

#### Scenario: Watertight manifold status report
- **WHEN** the final mesh has no boundary or non-manifold edges
- **THEN** the CLI prints a status confirmation indicating that the mesh is a watertight 2-manifold

#### Scenario: Non-manifold defect status report
- **WHEN** the final mesh contains residual defects after all applied repair passes
- **THEN** the CLI prints a status warning detailing the exact number of open boundary edges and non-manifold edges
