# Optional language-support adapter v1

This is a planned protocol. Configure a server-owned base URL and request timeout. The default has no provider configured. Basic import, progress, practice completion, queues and review work independently of this adapter. Configuration may select a provider profile by name. Request input cannot supply a backend URL or executable. Under an explicitly configured private deployment, keep the adapter on the private network.

Use application/json requests and responses, camelCase keys and X-Api-Version: v1 responses. Each request carries idempotencyKey (UUID). The reusable provenance record has providerId, backend, model, toolsUsed, startedAt (RFC 3339) and durationMs. Requests may carry an optional provider profile name.

| API | Request | Success |
|---|---|---|
| POST /v1/translate | content, format (text or markdown), sourceLang (IETF language tag or auto), targetLang, optional glossary, includeExplanation | translated, optional explanation, segments, provenance |
| POST /v1/feedback | kind (language or answer), learnerText, level, nativeLang, optional context (question for answer feedback) | corrections (excerpt, suggestion, why), summary, optional modelAnswer, provenance |

Translation segments contain kind, action, line and excerpt. Markdown translation retains YAML and code, links and embeds, URL and heading anchors and callout types. Translate text and display aliases and check the structural skeleton before use. Feedback is opt-in and its failure is reported separately from practice completion. A standalone feedback action can retry without writing the answer again.

For cards, MALT uses an internal language-support use case returning structured candidates. Define and freeze the card generator wire contract during implementation. Until a dedicated route exists, use a named profile of POST /v1/feedback with kind language and a task context. For that profile, require modelAnswer to be a JSON array of objects with front, backPt, respelling, exampleEn, examplePt and optional tip. MALT validates count, fields and collisions and generates the target paths. No usable preview is returned on invalid output. The provider receives no vault path.

Error responses use code, message, details, retryable and requestId. Map an unreachable, disabled or malformed provider to provider_unavailable, with a user-readable reason, and a configured timeout to timeout. Do not silently switch providers. Test success, disabled state, invalid JSON, provider errors and deterministic timeout through a loopback HTTP fake. The fake responds from fixed fixtures, checks the request path and body, and uses fixed clock values. The offline suite needs no live provider.
