# ADR 0010: Attachment types, content identification and size policy

- Status: Accepted
- Date: 2026-12-25
- Decision owner: Marcelo
- Related decision: Product decision 18, approved 2026-12-23

## Context

Engcrate stores user-owned project knowledge in Markdown and local attachments. The Phase 5 beta validates attachment paths, names and symlink boundaries, but it does not enforce a media-type allowlist, per-file size limit or aggregate-growth warning. Import and export in version 1.0 make a precise, portable policy necessary. Extensions and user-supplied MIME metadata are not reliable evidence of actual content.

## Decision

### Allowed content

The only allowed attachment formats are:

- JPEG image
- PNG image
- GIF image
- WebP image
- PDF document
- Plain text

SVG is explicitly excluded. Executable formats are excluded. No other format is implicitly allowed.

### Identify by content

1. Determine the actual format from the file bytes using format-specific content inspection/signatures. The filename extension and any user-supplied MIME type are hints only; neither may authorize an attachment.
2. A mismatch between detected content and filename extension must be reported. The importer/validator must not silently treat a disallowed payload as allowed because its extension is permitted.
3. Plain text must be valid UTF-8 text and must not contain NUL bytes. It is stored and exported as inert data.
4. Reject content that is recognized as an executable format, even if its filename has an allowed extension.
5. Engcrate never executes attachments and does not automatically render or preview them. This is not a sandbox guarantee for external applications opened by the user.

### Size limits and growth warning

1. The maximum size of one attachment is 10 MiB (10 × 1024 × 1024 bytes). An attachment larger than this limit is excluded/rejected and reported; it must not be silently truncated.
2. Calculate aggregate attachment storage from actual regular attachment files under the instance's dedicated `attachments/` tree, without following symlinks.
3. When the aggregate size exceeds 100 MiB (100 × 1024 × 1024 bytes), issue a clear warning that identifies the measured total and explains repository growth. This is a warning only: it must not block import, capture, export or other otherwise valid operations.
4. The aggregate warning is based on stored attachment bytes, not Git history or compressed repository size.

### Path and link safety

Existing instance path confinement remains mandatory. Attachment paths must remain under the active instance's `attachments/` directory; reject path traversal and symlinks that escape the instance. Relative Markdown links are canonical. Validation must identify the referring file and line when a link target is invalid or missing, where that information is available.

### Import and export behavior

- Import classifies each candidate by content, not extension.
- Allowed attachments within the per-file limit may be copied into the dedicated attachment tree.
- Disallowed, malformed, oversized or unreadable candidates are excluded and listed in the import report with a reason.
- An aggregate-size warning is included in the report when the projected or resulting total exceeds 100 MiB. It does not change the import decision.
- Export is a byte-preserving operation for every regular file already stored under `attachments/`. It does not reapply the import allowlist or the 10 MiB per-file import limit, and it does not discard unknown or legacy formats. This preserves user-owned data already present in an instance, including files created before this policy. The 100 MiB aggregate threshold remains a warning only; export reports the measured stored attachment total and never blocks solely because it exceeds that threshold.
- Export preserves portable relative links and does not modify the source instance.

## Rationale

Content-based identification prevents a renamed executable or disallowed file from passing a superficial extension check. Excluding SVG avoids accepting an active-content format when the product's attachment contract is for common raster images, PDF and inert text. A per-file cap bounds individual input size, while an aggregate warning informs the user about Git repository growth without imposing an arbitrary total-storage prohibition.

The limits use binary MiB units so behavior is exact and consistent across platforms.

## Consequences

- The allowlist and limits are stable product policy, not user-configurable defaults in version 1.0.
- The implementation must use portable Rust APIs and must not rely on Unix-only file semantics.
- The importer and validator need hostile tests for disguised formats, executable signatures, malformed text, extension/content mismatch, symlink escape, exact size boundaries and aggregate warning behavior.
- This ADR does not authorize attachment execution, preview/rendering, network access, automatic commits or pushes, or changes to the read-only MCP boundary.

## Approval

Accepted by Marcelo on 2026-12-25. Implementation is authorized only within this policy and the approved Phase 6 scope.
