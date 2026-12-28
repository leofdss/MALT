# Roadmap authoring v1

Planned local authoring contract for the MALT service. The [study API](study-api.md) defines ordinary study routes.

## Flow

1. An agent interviews the learner: target language, support language, current level, goals,
   minutes per week, days per week, preferred practice types. It asks for missing fields and
   discloses every assumption in the draft.
2. The agent reads existing roadmap guidance through MALT read tools, then submits a structured
   draft to MALT.
3. MALT validates deterministically and returns an exact, immutable preview. Learning outcomes
   and pacing must reflect the learner's own choices.
4. A trusted human TUI reviews the preview by ID and publishes it. The agent never approves.

## Types

`DraftRequest` fields (JSON, camelCase):

| Field | Type | Limits / default |
|---|---|---|
| `learner.targetLanguage` | string | required, IETF tag |
| `learner.supportLanguage` | string | required, IETF tag |
| `learner.currentLevel` | enum | A0, A1, A2, B1, B2, C1, C2 |
| `learner.goals` | string[] | required, 1–10, ≤200 chars each |
| `learner.minutesPerWeek` | int | required, 15–600 |
| `learner.daysPerWeek` | int | required, 1–7 |
| `learner.preferredPractice` | enum[] | reading, writing, listening, speaking, flashcards; default `[]` |
| `title` | string | required, 1–80 chars |
| `assumptions` | string[] | default `[]`; every interview guess goes here |
| `units` | Unit[] | 1–12 |

`Unit` has a unique `id`, `title`, `week` (integer ≥1), and `lessons` (1–20). Unit array order is the display order and weeks are nondecreasing. A `Lesson` has a draft-wide unique `id`, `order` (integer ≥1, unique per unit), `title`, `objective` (observable outcome), `practice` (one or more preferred-practice enum values), `estMinutes` (5–120) and `prerequisites` (lesson IDs). Validate references and reject cycles and prerequisites scheduled after a dependent lesson. Sum all lesson estimates in each week and reject a total above `minutesPerWeek`. Keep `daysPerWeek` visible in the plan.

### Sample A1 learner draft

```json
{
  "learner": {
    "targetLanguage": "en",
    "supportLanguage": "pt-BR",
    "currentLevel": "A1",
    "goals": [
      "Hold a 5-minute self-introduction"
    ],
    "minutesPerWeek": 90,
    "daysPerWeek": 3,
    "preferredPractice": [
      "speaking",
      "flashcards"
    ]
  },
  "assumptions": [
    "Evening study sessions"
  ],
  "units": [
    {
      "id": "u1",
      "title": "First contact",
      "lessons": [
        {
          "id": "l1",
          "order": 1,
          "title": "Greetings and names",
          "estMinutes": 25,
          "prerequisites": [],
          "objective": "Greet someone and say your name.",
          "practice": [
            "speaking"
          ]
        },
        {
          "id": "l2",
          "order": 2,
          "title": "Talking about your day",
          "estMinutes": 30,
          "prerequisites": [
            "l1"
          ],
          "objective": "Describe two daily activities in a short introduction.",
          "practice": [
            "speaking",
            "flashcards"
          ]
        }
      ],
      "week": 1
    }
  ],
  "title": "English for introductions"
}
```

Every preview request also includes a UUIDv4 `idempotencyKey`. An optional
`supersedesPreviewId` identifies the current preview being edited. An authorized
edit creates a new ID and revision, marks the previous preview stale and retains
its bytes for audit until expiry. A repeated request with the same actor, vault,
operation, key and payload returns the original result, including its preview ID.
A reused key with a different payload returns 409. Never extend the original
expiry on replay. A rejected draft does not supersede a valid preview.

The agent asks for missing answers, adapts the order and minutes to available
study days, incorporates preferred practice, and states assumptions in the draft.
Practice can use any allowed enum value. An agent explains any departure from
the learner's stated preferences in the assumptions. Validate the graph using
unit week and display order, then lesson order, to establish precedence.

## DraftPreview

A successful `DraftPreview` contains `previewId` (opaque), `expiresAt` (ISO 8601, proposed TTL of 24 hours), `draftRevision`, and `files` (objects with `relativePath` for display and exact `markdown`). The immutable preview is scoped to the learner and configured vault. Rejected drafts return field-level diagnostics in the API error envelope. Preview state and idempotency records live outside the study vault. The server computes a digest of canonical request fields and the complete rendered file set. Store the digest with the preview identity and verify it before publishing.

The A1 example totals 55 of 90 minutes in week 1. The trusted TUI sees the same preview ID and file set:

```text
<managed-root>/english-for-introductions/
├── English for introductions.md
├── 01 First contact/
│   ├── 01.01 Greetings and names.md
│   └── 01.02 Talking about your day.md
└── .malt-publication.json  (added at publish)
```

MALT chooses the directory and renders notes tagged `IA`, with stable roadmap and lesson IDs, order, goals and links. It discovers these notes through the regular roadmap list and detail routes. Learner answers and review progress use the normal study routes.

## REST API

| Endpoint | Caller | Contract |
|---|---|---|
| `POST /v1/roadmap-drafts/preview` | agent | `DraftRequest` → `DraftPreview`; 200 valid, 422 with exact errors; invalid drafts create no preview; no vault writes; every edit creates a new preview ID |
| `GET /v1/roadmap-drafts/{previewId}` | trusted TUI | Fetches the ID transferred by the agent; returns the authorized exact rendered view; 404 unknown, 403 wrong owner, 410 expired |
| `POST /v1/roadmaps/publish` | trusted human TUI only | Body: reviewed `previewId` and `draftRevision` plus `idempotencyKey` (UUIDv4, required); 201 created; 409 stale preview, revision changed, or target collision; 410 expired; create-only, replays of the same key return the same result |

## MCP surface

MCP exposes only `preview_roadmap_draft` (same `DraftRequest` and `DraftPreview` types) plus the
existing read tools. The trusted TUI fetches and publishes through local REST.

## Authorization and trust

- Scope distinguishes agent sessions from trusted TUI sessions. Loopback alone does not prove
  human approval.
- Identity comes from the signed-in actor and the configured vault binding; publication binds
  the exact reviewed preview, the actor, and the vault root.
- Issue distinct least-privilege credentials. Grant agents roadmap read and draft preview scopes.
  Trusted approval requires a user-authenticated local TUI session with lookup and publish
  scopes. The TUI displays the exact file set and collects an explicit confirmation for the
  preview ID and revision before posting. POST carries the reviewed previewId, draftRevision
  and idempotencyKey. Do not expose the trusted session credentials to the agent or accept
  an agent-supplied approval flag. The authenticated learner must own the preview and vault.
- If the draft changes during review, the revision increments and the old preview goes stale.
- Idempotency is stable, scoped to actor + key. Publication never overwrites an existing target.

## Publication mechanics

- The server generates Markdown paths inside the configured managed zone. Clients send IDs and
  titles, which are never interpreted as paths. Reject escapes, unsafe names, symlink escapes and
  case-insensitive path collisions before preview and at commit. Persist generated stable IDs in
  Markdown so list, get, progress and links continue to work after an index rebuild.
- Stage all the exact rendered files plus an operation receipt in a private directory on the same filesystem as the managed root. Sync files and staging metadata before commit and sync the destination parent after commit. If the filesystem cannot perform a single no-clobber directory rename, fail publication. Commit by atomically renaming the entire directory with no-clobber semantics. The receipt binds the actor, idempotency key, preview ID and published roadmap ID.
- On retry, compare against the published receipt before testing expiry. The same request returns its original result even after restart. A key bound to a different preview returns 409. The index can rebuild from the published notes and receipt.
- Use the receipt to reconcile after an interrupted response, and serialize competing authorization,
  supersession and commit operations. Bind the receipt to the authorized actor, vault, preview
  revision and request fingerprint. Treat orphan staging as private cleanup work on startup.
- Existing answer notes, roadmap files, links and progress stay intact.

## Test plan (TDD, plan only)

| Layer | Cases |
|---|---|
| Unit (fixed clock) | Duplicate IDs; unknown prerequisite; prerequisite cycle; weekly budget exceeded; deterministic render (same input → same hashes) |
| Temp vault | Preview and rejected drafts cause zero vault writes; approve publishes 201; replay same key returns same result; target collision → 409; expired preview → 410; wrong owner or agent publish → 403; reused key with a different preview → 409; interrupted publish exposes no partial roadmap; retry after commit and restart returns the same roadmap through normal list/get |
| Smoke | Two Codex/OpenCode agent sessions with different goals and budgets produce distinguishable valid drafts; human confirms the preview ID in the TUI; Flutter journey runs separately in staging (phase 2) |

Also test malformed and oversized draft fields, a prerequisite in a later
unit or lesson, identical preview replay, concurrent previews reusing a key,
a stale preview superseded before approval, foreign-vault lookup, and rejection
when bypassing the TUI with agent credentials. Exercise the real MCP allowlist
and assert absence of both exact lookup and publication tools. Race two publish
requests for the same destination and verify one complete directory, one receipt
and clean restart. Use a test clock and an injectable filesystem failure before
and after the no-clobber commit point. Record smoke observations from separate
real agent sessions and verify the files that the human saw match the files
returned by the normal study API.
