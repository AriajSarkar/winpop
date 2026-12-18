---
name: minimal-change
description: 'Use for any task that touches code in this repository: bug fixes, features, refactors, reviews, or tests. Enforce the least-change solution, evidence before edits, production-grade correctness, appropriate DSA complexity, strict scope control, and zero redundant or AI-generated slop.'
argument-hint: 'Describe the code change, constraints, and acceptance criteria.'
---

# Minimal-Change Production Coding

## Purpose

Make the smallest correct, maintainable change that satisfies the request. Preserve existing behavior and public APIs unless the requirement explicitly changes them. Do not add code merely because it seems useful, modern, abstract, defensive, or impressive.

## Non-negotiable rules

- Read the relevant files, configuration, tests, and repository instructions before editing.
- Establish the root cause or exact requirement before proposing a fix; do not patch symptoms blindly.
- Search all usages before changing or removing a symbol, API, type, data shape, or behavior.
- Change only files and lines required by the acceptance criteria. Do not reformat unrelated code.
- Reuse existing utilities, patterns, dependencies, and abstractions when they fit. Do not create a helper, wrapper, hook, type, constant, or abstraction for a one-off use.
- Never add placeholder logic, hardcoded fallback content(until or unless explicitly need that), dead code, duplicate code, speculative features, unnecessary comments, or “future-proofing.(until or unless i explicitly state to add it)”
- Do not rewrite working code to match personal style. Preserve local naming, formatting, and architecture.
- Treat generated files, secrets, build output, and unrelated worktree changes as read-only unless explicitly required.
- Never weaken validation, authorization, type safety, error handling, tests, or security to make a change pass.

## Workflow

### 1. Establish scope

1. Restate the desired behavior and observable acceptance criteria.
2. Inspect repository instructions and relevant package/config files.
3. Inspect the complete relevant implementation and nearby tests; do not edit from a snippet alone.
4. Search call sites, imports, types, routes, schemas, and tests affected by the change.
5. Check the current worktree for unrelated modifications and avoid overwriting them.

If the requirement or expected behavior is ambiguous, ask a focused question before changing behavior. If it is clear, continue without asking for permission.

### 2. Choose the least-change design

Compare the smallest viable options and choose the one with the lowest risk and smallest diff:

- Prefer a local correction over a new abstraction.
- Prefer an existing shared utility over another implementation.
- Prefer a targeted conditional or data/index change over a broad rewrite.
- Preserve compatibility when practical; if a breaking change is required, update every usage and its tests deliberately.
- Add a test when it captures the bug or acceptance criterion and can prevent regression. Do not add repetitive tests that provide no new coverage.

Before editing, state internally (or briefly in progress notes) which files must change and why. Any file without a clear reason is out of scope.

### 3. Apply production-grade algorithms

Use the simplest algorithm that meets the actual constraints, then verify its complexity:

- State time and space complexity for non-trivial logic.
- Prefer indexed, bounded, point-look-up, streaming, or early-exit approaches where the data model and constraints support them.
- Avoid full-table scans, unbounded collection, nested work over growing inputs, repeated parsing, unnecessary allocations, and duplicate I/O.
- Choose a clearer $O(n)$ solution over a more complex “optimized” solution unless profiling or constraints justify it; choose $O(\log n)$, hashing, indexing, memoization, or a bounded batch when it materially improves the required workload.
- Account for empty inputs, malformed inputs, duplicate values, boundary indices, concurrency, retries, authorization, and failure paths relevant to the code.
- Do not optimize speculatively. Measure or cite a concrete constraint before trading readability for performance.

### 4. Implement incrementally

1. Make one logical change at a time using the repository’s editing workflow.
2. Keep the diff narrow and preserve surrounding style.
3. Re-check types, imports, return paths, and callers immediately after each logical change.
4. Remove any temporary diagnostics or scaffolding before validation.

### 5. Validate and review the diff

Run the narrowest relevant checks first, then repository-standard checks. For this repository, routine code changes require `bun run lint` and `bun run test` (plus Rust checks when touching Rust); run production builds for framework, architectural, configuration, or bundle changes.

Also verify:

- The new behavior is covered by a focused test or a clearly documented reason it cannot be tested.
- No unrelated files or formatting churn were introduced.
- No duplicate helper or dead import remains.
- No public API, authorization boundary, data invariant, or error contract changed unintentionally.
- Complexity and resource use match the stated constraints.
- Diagnostics report no new relevant errors.

If validation fails, fix the root cause with another minimal change. Do not hide failures, skip checks, or broaden scope without evidence.

## Stop conditions

Stop and ask for clarification rather than guessing when:

- Two plausible behaviors satisfy the request but have different product or compatibility consequences.
- The change requires secrets, destructive migration, production deployment, or a breaking API decision not specified by the user.
- The requested solution conflicts with repository security or data-integrity rules.

Stop editing when the acceptance criteria pass. Do not continue with opportunistic cleanup, redesign, dependency churn, or unrelated refactoring.

## Completion report

Report briefly:

- What changed and why it is the smallest sufficient fix.
- Files changed, with unrelated files explicitly excluded if useful.
- Checks run and their results.
- Any remaining uncertainty, follow-up, or user decision required.
