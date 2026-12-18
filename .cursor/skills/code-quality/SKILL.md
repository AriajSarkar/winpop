---
name: code-quality
description: Enforce code quality, modularity, and DRY principles during refactoring and feature development. Use this skill when restructuring code, eliminating duplication, consolidating utilities, splitting large files, or improving architecture. Ensures agentic coding agents maintain codebase health.
---

This skill guides AI agents through code quality improvements — refactoring, deduplication, modular extraction, and architecture enforcement — without changing external behavior.

## MOST IMPORTANT
"TypeScript, Folder and Filename" 
Used for examples, but PRINCIPLES APPLY to ANY LANGUAGE. 
Focus on maintainability, readability, and long-term health of the codebase.


## Core Principles

### 1. DRY (Don't Repeat Yourself)
- **Exact duplicates**: Extract immediately to a shared module. No exceptions.
- **Near-duplicates** (same logic, minor variations): Parameterize the shared version. Use generics, config objects, or strategy callbacks to handle differences.
- **Structural duplicates** (same pattern, different types): Use generics or factory functions.
- **Worker duplicates**: Workers can't import from the main bundle. Accept duplication of browser/worker-specific code, but extract **pure logic** (math, string formatting, constants) to shared modules that both main thread and workers can import.

### 2. Single Responsibility
- Each file should have ONE clear purpose. If you need "and" to describe it, split it.
- Target: ≤300 lines per file. Files >500 lines are split candidates.
- Components render UI. Hooks manage state/effects. Utils are pure functions. Workers do heavy computation.

### 3. Barrel Exports for Backwards Compatibility
- When splitting a file, keep the original filename as a barrel re-export:
  Example as typescript:
  ```ts
  // resizeUtils.ts (was 445 lines, now barrel)
  export { calculateOutputDimensions, applyFit } from './dimensions';
  export { resizeWithWasm, resizeWithCanvas } from './resizeImplementations';
  export { resizeImage } from './resizeImage';
  ```
- This ensures zero import breakage across the codebase.

### 4. Feature Module Pattern
- Routes are thin wrappers in `src/app/<route>/`
- Domain logic lives in `src/<feature>/` with: `components/`, `hooks/`, `lib/`, `types/`
- Shared code lives in `src/lib/`, `src/hooks/`, `src/components/`, `src/types/`
- Never put domain logic in route files

### 5. Import Hierarchy
```
src/lib/          → shared utilities (pure functions, no React)
src/hooks/        → shared React hooks
src/components/   → shared React components
src/types/        → shared TypeScript types
src/<feature>/    → feature-specific (can import from shared, never cross-feature)
src/app/          → routes (thin shells, import from features)
```
Features NEVER import from other features. Cross-feature needs go to shared.

## Refactoring Workflow

### Before Starting
1. **Read the refactoring plan** if one exists (e.g., REFACTORING_PLAN.md)
2. **Verify build works**: `bun run build` or equivalent before ANY changes
3. **Understand import graph**: Search for all usages of functions you plan to move

### During Refactoring
1. **One logical change per step** — extract, update imports, verify
2. **Never change behavior** — pure move/rename/re-import operations only
3. **Update ALL import sites** — grep for every usage of moved functions
4. **Preserve public API** — barrel re-exports maintain backwards compatibility
5. **Workers are special** — they need local copies of browser-specific utilities (Canvas, Blob APIs). Only pure functions can be shared.

### After Each Step
1. **Check for TypeScript errors** — `bun run lint` or IDE error check
2. **Verify no circular imports** — watch for A→B→A chains
3. **Confirm no dead code** — removed duplicates should have zero remaining usages

## Code Quality Checks

### Function Extraction Criteria
Extract to shared when a function:
- Appears in 2+ files with identical or near-identical logic
- Has no feature-specific dependencies (pure input→output)
- Is a general utility (formatting, conversion, math)

Keep feature-local when a function:
- Uses feature-specific types or state
- Has domain-specific branching logic
- Is only used within one feature module

### File Split Criteria
Split when a file:
- Exceeds 500 lines
- Contains multiple unrelated concerns (data + rendering + logic)
- Has internal "sections" that could be independent modules
- Contains static data arrays (constants, configs) mixed with logic

### Type Organization
- **Shared types**: Used by 2+ features → `src/types/`
- **Feature types**: Used only within one feature → `src/<feature>/types/`
- **Worker types**: Duplicated in workers with `@see` comments pointing to source of truth
- **Barrel re-exports**: `src/types/index.ts` re-exports all shared types

## Anti-Patterns to Avoid

1. **God files** — single files doing everything (>500 lines)
2. **Copy-paste utilities** — same function in multiple files
3. **Cross-feature imports** — `src/compressor/` importing from `src/resizer/`
4. **Hardcoded constants in workers** — duplicate data arrays that drift out of sync
5. **Deep import paths** — prefer barrel exports over `import from './sub/deep/module'`
6. **Premature abstraction** — don't create shared utilities for single-use functions
7. **Breaking barrel exports** — always maintain backwards-compatible re-exports when splitting

## Worker-Specific Guidelines

Web Workers operate in isolated contexts and cannot import from the main bundle:

### Can be shared (pure functions):
- Math calculations, dimension logic
- String formatting, ID generation
- Constants, configuration arrays
- CRC32, hashing algorithms

### Must stay in worker (browser/worker-specific):
- Canvas operations (OffscreenCanvas in workers)
- Blob construction and manipulation
- DataURL conversion using FileReader
- WASM initialization and bindings

### Bridge Pattern
Use message-ID correlation for concurrent worker communication:
```ts
interface WorkerMessage {
  id: number;        // Unique per request
  type: string;      // Operation type
  payload: unknown;  // Request data
}
```

## Agentic Coding Notes

When operating as an AI coding agent:
- **Track progress** with todo lists for multi-step refactoring
- **Verify after each phase** — don't batch all changes without checking
- **Read before writing** — always understand the full file before editing
- **Search for all usages** — grep/search before removing or renaming anything
- **Preserve git history** — prefer move+edit over delete+create when possible
- **Update documentation** — AGENTS.md, CLAUDE.md, GEMINI.md after structural changes
