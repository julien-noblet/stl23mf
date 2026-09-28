# Spec Delta: cli-convert

## MODIFIED Requirements

### Requirement: Command-line file conversion
The CLI tool SHALL accept an input file argument and an output file argument (or deduce the output name by replacing extension with `.3mf`), convert the model, and write the 3MF archive. By default, the CLI SHALL apply light mesh repair unless `--repair` is explicitly specified. The `--repair` argument SHALL accept `none`, `light`, `medium`, `max`, `extra`, or `ultra`.

#### Scenario: Basic conversion invocation
- **WHEN** the user executes `stl23mf input.stl -o output.3mf` without specifying `--repair`
- **THEN** the application reads `input.stl`, applies light mesh repair by default, logs the repair report, and writes `output.3mf` with exit code 0

#### Scenario: Disabling repair
- **WHEN** the user executes `stl23mf input.stl -o output.3mf --repair none`
- **THEN** the application converts the model without modifying vertices or faces

#### Scenario: 3MF input conversion invocation
- **WHEN** the user executes `stl23mf model.3mf -o repaired.3mf`
- **THEN** the application reads `model.3mf`, loads the mesh geometry, and writes `repaired.3mf` with exit code 0

#### Scenario: Conversion with repair flags
- **WHEN** the user runs `stl23mf model.stl -o repaired.3mf --repair light`
- **THEN** the application runs the specified repair pipeline, logs the repair metrics, and outputs the repaired 3MF model

#### Scenario: Conversion with repair medium flag
- **WHEN** the user runs `stl23mf model.stl -o repaired.3mf --repair medium`
- **THEN** the application executes the medium repair pipeline (including orphan pruning and seam splitting) and writes the repaired model without decimation

#### Scenario: Conversion with repair max flag
- **WHEN** the user runs `stl23mf model.stl -o repaired.3mf --repair max`
- **THEN** the application executes the max repair pipeline and writes the repaired model

#### Scenario: Conversion with repair extra flag
- **WHEN** the user runs `stl23mf model.stl -o repaired.3mf --repair extra`
- **THEN** the application executes the extra repair pipeline (including boundary edge stitching and open-shell pruning) and writes the repaired model

#### Scenario: Conversion with repair ultra flag
- **WHEN** the user runs `stl23mf model.stl -o repaired.3mf --repair ultra`
- **THEN** the application executes the ultra volumetric repair pipeline (pre-simplification, SDF voxelization, and dual contouring) and outputs a watertight manifold model

#### Scenario: Input file not found
- **WHEN** the user specifies a non-existent input file path
- **THEN** the CLI outputs a descriptive error message to stderr and terminates with a non-zero exit code

### Requirement: Interactive Manifold Repair Escalation and Automation Flags
The CLI SHALL assess whether the mesh is a watertight 2-manifold after the initial repair pass. If the mesh is not manifold, the CLI SHALL propose to escalate the repair level progressively (`none` -> `light` -> `medium` -> `max` -> `extra` -> `ultra`) in interactive mode. When the `ultra` level is reached or declined, the CLI SHALL propose to apply mesh simplification (`--simplify` with default `extra-high` preset) if simplification was not already performed.
The CLI SHALL accept an `--auto-heal` flag to automatically escalate through repair tiers without prompting until the mesh is manifold or all tiers are exhausted.
The CLI SHALL accept a `--non-interactive` flag to suppress all prompts and retain the user-specified repair level without escalating.
In batch mode, interactive escalation SHALL be prompted for each non-manifold file encountered unless `--auto-heal` or `--non-interactive` is provided.

#### Scenario: Interactive escalation accepted by user
- **WHEN** the user runs `stl23mf model.stl` without flags and the model has open boundary edges after light repair in an interactive terminal
- **THEN** the CLI prompts the user to escalate to `medium`, applies incremental medium repairs upon affirmative response, and re-checks manifold status

#### Scenario: Interactive escalation to max and simplify
- **WHEN** a mesh remains non-manifold after max repair in interactive mode
- **THEN** the CLI prompts the user to attempt mesh simplification (`--simplify`), and applies simplification with post-realignment upon confirmation

#### Scenario: Interactive escalation through extra and ultra tiers
- **WHEN** a mesh remains non-manifold after max repair in interactive mode
- **THEN** the CLI prompts to escalate to `extra` and subsequently to `ultra` upon confirmation

#### Scenario: Interactive escalation declined by user
- **WHEN** the user declines a repair escalation prompt
- **THEN** the CLI stops escalating, retains the current mesh, displays the final status, and writes the output file

#### Scenario: Auto-heal flag execution
- **WHEN** the user executes `stl23mf model.stl --auto-heal` on a non-manifold mesh
- **THEN** the CLI automatically escalates through repair levels without interactive prompting until the mesh is manifold or max repair plus simplification has been applied

#### Scenario: Auto-heal flag execution through all tiers
- **WHEN** the user executes `stl23mf model.stl --auto-heal` on a non-manifold mesh requiring higher tier escalation
- **THEN** the CLI automatically escalates through repair levels (`light` -> `medium` -> `max` -> `extra` -> `ultra`) without interactive prompting until the mesh is manifold or all tiers are exhausted

#### Scenario: Non-interactive flag execution
- **WHEN** the user executes `stl23mf model.stl --non-interactive` on a non-manifold mesh
- **THEN** the CLI performs only the requested repair tier, prompts no questions, displays the final state, and writes the output file
