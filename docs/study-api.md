# Study API v1

Planned contract. The live 0.1 health route is documented in the README. The later health contract adds vault write readiness while retaining the current liveness meaning.

## Shared contract

All API paths start with /v1 and echo X-Api-Version: v1. Use camelCase JSON keys and snake_case enum values. Support additive optional fields within v1 and use a new path version for incompatible changes. Generate MCP schemas from the same Rust DTOs as REST, with explicitly allowed tool names and capability-scoped sessions. Keep MCP local. REST has exclusive trusted authoring operations described in [Roadmap authoring](roadmap-authoring.md).

Use vault-relative paths encoded as one URI segment for path-derived resource IDs. Use the configured folder slug for the roadmap ID. Published roadmaps also record stable server-generated roadmap and lesson IDs. Reject absolute paths, traversal and resolved paths outside the configured root. Resolve dates as YYYY-MM-DD in a configured IANA timezone, default America/Sao_Paulo, with request override where shown. Echo the zone used in date-sensitive responses. Compute a note revision from the first 12 hexadecimal characters of its content SHA-256.

Every mutating POST accepts a UUID idempotencyKey. Scope keys to authorized actor and operation, bind to request content, replay the previous result for identical requests, and reject a key reused with different content. Persist receipts where a restart can otherwise double-apply a write. Use expectedRevision for existing notes and return 409 on mismatch. Validation or conflict that precedes a write leaves no domain mutation. For note writes, serialize into a temporary file beside the target, sync the file, commit atomically and sync the containing directory. Use no-clobber creation for new notes and check revisions again under the write guard. Keep Markdown authoritative. API indexes can rebuild.

Errors have code, message, details, retryable and requestId. Each detail can carry line, path and reason. Return 400 bad_request, 403 tool_denied or forbidden, 404 not_found, 409 revision_conflict or idempotency_conflict, 422 source_malformed, 502 provider_unavailable, 504 timeout or 500 internal. Authoring can also return 410 preview_expired.

## Roadmaps and practice

- GET /v1/roadmaps lists each roadmap's id, title, rootPath, order and answered and total counts. GET /v1/roadmaps/{roadmapId} returns units, topics and exercises. GET /v1/roadmaps/{roadmapId}/progress returns deterministic totals and exercise statuses.
- Read the existing numbered Markdown/YAML layout in place. Sort units, topics and exercises by numeric folder or file prefix. A question file such as `English 02.03.01 Slow down (Q).md` has the expected answer `English 02.03.01 Slow down.md`. Count the question as answered when the matching answer link resolves to that file. Expose question and answer paths and optional skill in exercise entries. No progress marker is written by the import operation.
- POST /v1/roadmaps/{roadmapId}/practice accepts exerciseId, answerMarkdown, createAnswerNote, requestFeedback, expectedRevision, timezone and idempotencyKey. With creation enabled, create from the configured answer template and require expectedRevision to change an existing answer. With creation disabled, leave the vault unchanged. Return exerciseId, answered, writtenPath, revision, feedback and feedbackStatus (ok, unavailable or skipped). Commit basic practice before optional feedback and replay a committed answer after a provider timeout without another write. Include the question as context only when feedback was explicitly requested.

## Flashcards

Identify historical cards by the english/card tag and the ↩ topic wikilink. Preserve the card body, plan-at, unknown YAML keys and all bytes outside the edited review fields. The service is the single writer of flashcard-level and flashcard-date after cutover. Other clients use the service for changes.

- GET /v1/flashcards/queue returns today, timezone, new, due and counts. A blank flashcard-date means unseen. An unseen card can enter only the new queue. New cards sort by plan-at ascending, missing plan-at last, and vault-relative file path as a tie-breaker. The new queue is capped at 10 even when requested otherwise.
- A card with a date is due when lastReview plus its level interval is on or before today and it is below level 6. The interval table for levels ≤0, 1, 2, 3, 4 and ≥5 is 0, 1, 3, 7, 14 and 30 days, respectively. Levels ≥6 are mastered. Accept out-of-range legacy values on read using these same boundaries. Read the existing Flashcards.base interval formula when it differs from the default table. Leave that file untouched.
- POST /v1/flashcards/{cardId}/introduce sets flashcard-date and preserves the level. POST /v1/flashcards/{cardId}/review accepts grade, onDate, expectedRevision and idempotencyKey. Recognized advances one level up to 6 and forgot resets to 0. Update flashcard-date and return the card plus its revision. Test transitions with fixed dates.
- POST /v1/flashcards/generate accepts topicId, sourceText, limit (default 10), provider and idempotencyKey. Return previewId, expiresAt (30 minutes), and exact drafts with draft IDs, target paths, front, backPt, respelling, exampleEn, examplePt and optional tip. Validate safe names and case-insensitive vault-wide collisions. Generation performs no vault writes.
- POST /v1/flashcards/create accepts previewId, selected draftIds and idempotencyKey. Recheck paths and publish only the accepted subset with safe create-only semantics. Expired or unknown preview returns 409 preview_expired. A newly occupied path returns 409 revision_conflict. New notes get IA and english/card tags, level 0, blank flashcard-date and the ↩ topic link.

## Migration, clients and operations

GET /v1/migration/preview and MCP migration_preview return per-file diffs. Cutover uses the existing field names. Inspect a copy and compare progress and due lists before enabling writes. Stop the older writer before enabling MALT. Before rolling back, stop MALT, back up changed files and re-enable the original writer only after verifying the same fields on disk.

The terminal client uses the configured loopback REST service. A stopped server produces a clear connection error. Import and study use the directory directly so an Obsidian process is optional. Log request IDs and applicable idempotency keys without logging learner contents.

Stage 2 places loopback MALT behind authenticated HTTPS in private staging first, then an authenticated remote gateway. Strip external identity assertions and pass only identity verified by the trusted gateway. Enforce owner and scope at MALT and configure explicit timeouts at both edges. Mobile uses stable v1 study endpoints. Basic local study does not need ingress.
