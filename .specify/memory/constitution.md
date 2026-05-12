<!--
Sync Impact Report
- Version change: none -> 1.0.0
- List of modified principles:
    - [PRINCIPLE_1_NAME] -> I. Library-First Development
    - [PRINCIPLE_2_NAME] -> II. CLI-First Interface
    - [PRINCIPLE_3_NAME] -> III. Specification-Driven Development (NON-NEGOTIABLE)
    - [PRINCIPLE_4_NAME] -> IV. Contract-Based Integration
    - [PRINCIPLE_5_NAME] -> V. Absolute Simplicity & YAGNI
- Added sections: Additional Constraints, Development Workflow
- Removed sections: none
- Templates requiring updates (✅ updated / ⚠ pending):
    - .specify/templates/plan-template.md ✅
    - .specify/templates/spec-template.md ✅
    - .specify/templates/tasks-template.md ✅
- Follow-up TODOs: none
-->

# Spec Kit Constitution

## Core Principles

### I. Library-First Development
Every feature MUST start as a standalone, modular library. Libraries must be self-contained, independently testable, and documented. No organizational-only libraries are permitted; each must have a clear, functional purpose.

### II. CLI-First Interface
Every library MUST expose its primary functionality via a Command Line Interface (CLI). Use a standard text I/O protocol (stdin/args for input, stdout for successful output, and stderr for errors). Support both JSON for automation and human-readable formats for debugging.

### III. Specification-Driven Development (NON-NEGOTIABLE)
TDD is mandatory: Tests MUST be written and approved before implementation starts. Implementation only begins when tests fail in the expected way. The Red-Green-Refactor cycle MUST be strictly followed and documented.

### IV. Contract-Based Integration
Focus integration testing on library contracts. Any change to a contract requires updated tests. Inter-service communication and shared schemas MUST be validated through automated contract tests.

### V. Absolute Simplicity & YAGNI
Prioritize simplicity in design. Do not implement features until they are explicitly required (You Ain't Gonna Need It). Text-based I/O ensures debuggability and composability. Structured logging is required for all CLI operations.

## Additional Constraints
- Technology Stack: Bash, PowerShell, and Markdown-based templates.
- Compliance: All scripts must pass internal linting and security checks.
- Deployment: Deployment is automated via CI/CD pipelines triggered by feature branch merges.

## Development Workflow
1. **Specify**: Define requirements in a new spec file.
2. **Plan**: Draft an implementation plan.
3. **Tasks**: Break down the plan into actionable tasks.
4. **Implement**: Code the solution following the Test-First principle.
5. **Validate**: Verify the implementation against the spec and plan.

## Governance
The Constitution supersedes all other project practices. Amendments require a formal proposal, review by the core team, and a migration plan if necessary. All Pull Requests must be verified against these principles. Use the `GEMINI.md` file for project-wide guidance and `.specify/memory/constitution.md` for governance.

**Version**: 1.0.0 | **Ratified**: 2026-05-12 | **Last Amended**: 2026-05-12
