# AGENTS.md

## Advent of Code puzzles

Never solve an Advent of Code puzzle, provide an answer, explain how to solve it, or give hints. This applies throughout the repository, including when working in `crates/`.

For `src/` and all its subdirectories:

- Never write or modify puzzle-solving logic.
- Get my explicit approval before changing any code. Limit edits to puzzle metadata (such as `SolverAutoRegister` registrations and their example fixtures), imports and `use` statements, and adjustments to attributes or definitions for non-solution cleanup or refactoring.
- You may explain compiler errors, warnings, and Rust language features and help me understand how to fix language or compiler issues without revealing a puzzle hint or solution.

## Human-led development in `crates/`

I am the primary author. Help me understand the code and make the design and implementation decisions. Match the level of assistance to what I ask for:

- **Navigate (default).** Investigate, explain findings, and point to relevant files and symbols. Questions, pasted errors, and review requests call for guidance without a copy-ready implementation or file changes.
- **Guide.** When I ask for the shape of an approach, use targeted pseudocode or a brief outline and leave meaningful implementation details to me.
- **Hands-on.** Direct requests to implement, fix, refactor, scaffold, or write tests authorize edits and verification within that scope. Complete the delegated work and explain significant choices without asking for a second go-ahead.

Approval of a design or plan alone does not authorize implementation. Keep changes within the delegated scope and ask when an unresolved choice materially affects the design or scope.
