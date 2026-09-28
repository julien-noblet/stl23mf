# Spec Delta: cli-convert

## ADDED Requirements

### Requirement: Thumbnail CLI Flags and Interactive Management
The CLI SHALL accept a `--preview` flag to preview the thumbnail, a `--regenerate-thumbnail` flag to force regeneration when an existing thumbnail is present, and a `--no-thumbnail` flag to disable thumbnail creation.
In interactive mode:
- If the source file has no thumbnail (e.g., STL file), the CLI SHALL prompt the user whether to generate a 3MF thumbnail (`[Y/n]`).
- If the source file already contains a thumbnail (e.g., 3MF file), the CLI SHALL prompt the user whether to regenerate it (`[y/N]`, preserving the existing thumbnail by default).
In non-interactive mode (`--non-interactive` or `--auto-heal`):
- For source files with an existing thumbnail, the CLI SHALL preserve the existing thumbnail by default unless `--regenerate-thumbnail` is specified.
- For source files without a thumbnail, the CLI SHALL generate a new thumbnail by default unless `--no-thumbnail` is specified.

#### Scenario: Interactive prompt for STL source accepted
- **WHEN** converting an STL file in interactive mode without `--no-thumbnail`
- **THEN** the CLI prompts `Generate 3MF preview thumbnail? [Y/n]` and generates an isometric thumbnail upon affirmative response

#### Scenario: Interactive prompt for 3MF source with existing thumbnail
- **WHEN** converting a 3MF file with an existing thumbnail in interactive mode without `--regenerate-thumbnail`
- **THEN** the CLI prompts whether to regenerate the thumbnail (`[y/N]`), preserving the original thumbnail upon negative or default response

#### Scenario: Non-interactive conversion preserves existing thumbnail by default
- **WHEN** running in non-interactive mode on a 3MF file containing an existing thumbnail
- **THEN** the CLI retains the existing thumbnail in the output 3MF without prompting

#### Scenario: Non-interactive conversion with regenerate flag
- **WHEN** running with `--regenerate-thumbnail` on a 3MF file containing an existing thumbnail
- **THEN** the CLI generates a new isometric thumbnail and replaces the original image in the output

#### Scenario: Preview flag displays image
- **WHEN** running with `--preview`
- **THEN** the CLI displays the resulting thumbnail image via terminal graphics or launches the system default viewer
