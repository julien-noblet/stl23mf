# Spec Delta

## MODIFIED Requirements

### Requirement: Interactive Manifold Repair Escalation and Automation Flags
The CLI SHALL assess whether the mesh is a watertight 2-manifold after the initial repair pass. If the mesh is not manifold, the CLI SHALL propose to escalate the repair level progressively (`none` -> `light` -> `medium` -> `max` -> `extra`) in interactive mode. When the `extra` level is reached and the mesh remains non-manifold, the CLI SHALL propose to apply mesh simplification (`--simplify` with default `extra-high` preset).
Because the `ultra` volumetric reconstruction pipeline is inherently destructive to original topology and surface facets, the CLI SHALL NEVER automatically escalate to `ultra` and SHALL NEVER propose `ultra` during interactive prompts.
The CLI SHALL accept an `--auto-heal` flag to automatically escalate through repair tiers (`light` -> `medium` -> `max` -> `extra` -> `simplify`) without prompting until the mesh is manifold or those tiers are exhausted. `--auto-heal` SHALL NOT escalate to `ultra`.
The CLI SHALL accept a `--non-interactive` flag to suppress all prompts and retain the user-specified repair level without escalating.
In batch mode, interactive escalation SHALL be prompted for each non-manifold file encountered unless `--auto-heal` or `--non-interactive` is provided.

During interactive escalation and `--auto-heal`, the CLI SHALL track the best candidate mesh across all attempted tiers according to topological health (watertight manifold prioritized, followed by lowest penalty score `(non_manifold_edges * 2) + open_edges`, with lower repair levels preferred on ties). If a subsequent repair tier produces a worse topological result than an earlier tier, the CLI SHALL rollback to the best candidate mesh and notify the user. When candidate rollback messages are logged, penalty scores for disqualified empty meshes SHALL be displayed as `disqualified` rather than raw integer values (`18446744073709551615`).
If the input mesh contains zero triangles (`triangles == 0`), the CLI SHALL bypass repair escalation and `--auto-heal` loops completely.

#### Scenario: Interactive escalation accepted by user
- **WHEN** the user runs `stl23mf model.stl` without flags and the model has open boundary edges after light repair in an interactive terminal
- **THEN** the CLI prompts the user to escalate to `medium`, applies incremental medium repairs upon affirmative response, and re-checks manifold status

#### Scenario: Interactive escalation to extra and simplify
- **WHEN** a mesh remains non-manifold after extra repair in interactive mode
- **THEN** the CLI prompts the user to attempt mesh simplification (`--simplify`), and does not prompt to escalate to `ultra`

#### Scenario: Interactive escalation declined by user
- **WHEN** the user declines a repair escalation prompt
- **THEN** the CLI stops escalating, retains the current mesh, displays the final status, and writes the output file

#### Scenario: Auto-heal flag execution without ultra escalation
- **WHEN** the user executes `stl23mf model.stl --auto-heal` on a severely broken non-manifold mesh
- **THEN** the CLI automatically escalates through repair levels (`light` -> `medium` -> `max` -> `extra` -> `simplify`) and halts when non-manifold without executing `ultra`

#### Scenario: Non-interactive flag execution
- **WHEN** the user executes `stl23mf model.stl --non-interactive` on a non-manifold mesh
- **THEN** the CLI performs only the requested repair tier, prompts no questions, displays the final state, and writes the output file

#### Scenario: Escalation rolls back when higher tier degrades mesh
- **WHEN** repair escalation proceeds to `extra` or `simplify` and produces a higher defect score than `max`
- **THEN** the CLI automatically rolls back to the `max` candidate mesh, informs the user of the rollback, and writes the `max` result

#### Scenario: Empty mesh bypasses repair escalation
- **WHEN** a mesh with 0 triangles is processed with `--auto-heal` or in interactive mode
- **THEN** the CLI skips the escalation loop and reports non-manifold status without iterating through repair levels

#### Scenario: Rollback displays clean penalty formatting
- **WHEN** a repair tier degrades a mesh or produces a disqualified state during escalation
- **THEN** the CLI formats any infinite or disqualified penalty score as `disqualified` rather than printing raw maximum unsigned integer values
