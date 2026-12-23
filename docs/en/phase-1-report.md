# Phase 1 report

Status: implementation in progress. CI execution is being triggered and checked; this report will be updated with actual platform evidence before the phase is declared ready for audit.

## Scope
Only the instance template, Rust format/instance core, approved commands, tests, documentation and Linux/macOS/Windows CI.

## Acceptance checklist
- [ ] Complete instance template and eight type templates.
- [ ] Frontmatter parser and schema validation against Phase 0 schemas.
- [ ] Atomic file writes.
- [ ] Stable kebab-case names.
- [ ] Relative link resolution confined to instance root.
- [ ] init, capture, project new, decision new, validate, doctor.
- [ ] instance register/list/use/current.
- [ ] Unit, golden, valid/invalid fixture and temporary-directory CLI integration tests.
- [ ] English and Portuguese command documentation.
- [ ] Linux, macOS and Windows CI green.

## Known risks to verify
- Cross-platform atomic replacement behavior, especially Windows.
- Frontmatter YAML parser behavior for timestamps, Unicode and malformed input.
- Link parsing intentionally covers ordinary Markdown inline links, not every extension or reference-link syntax.
- Capture reads stdin when piped; no interactive editor integration is included in this phase.
