# Issue tracker: Local Markdown

Issues and specs for this repo live as markdown files in `.scratch/`.

## Conventions

- One feature per directory: `.scratch/<feature-slug>/`
- The spec is `.scratch/<feature-slug>/spec.md`
- Implementation issues are one file per ticket at `.scratch/<feature-slug>/issues/<NN>-<slug>.md`, numbered from `01`, never a single combined tickets file
- Triage state is recorded as a `Status:` line near the top of each issue file (see `triage-labels.md` for the role strings)
- Comments and conversation history append to the bottom of the file under a `## Comments` heading

## When a skill says "publish to the issue tracker"

Create a new file under `.scratch/<feature-slug>/` (creating the directory if needed).

## When a skill says "fetch the relevant ticket"

Read the file at the referenced path. The user will normally pass the path or the issue number directly.

## When the user asks for a feature or change outside a spec

When the user explicitly asks for a feature or change that is deferred pending approval, design, or other work, do not leave it only in chat:

- Immediately create `.scratch/<slug>/issues/01-<slug>.md` recording the user's request, any proposed options/default, and `**Status:** needs-info` (use `ready-for-agent` when the requested scope is already settled).
- Mention the ticket path in the reply and keep it open until the work is implemented and merged, then update its status/comments like any other ticket.

This keeps explicit requests visible across compaction and long sessions instead of relying on chat history.

## Wayfinding operations

Used by `/wayfinder`. The **map** is a file with one **child** file per ticket.

- **Map**: `.scratch/<effort>/map.md` (the Notes / Decisions-so-far / Fog body).
- **Child ticket**: `.scratch/<effort>/issues/NN-<slug>.md`, numbered from `01`, with the question in the body. A `Type:` line records the ticket type (`research`/`prototype`/`grilling`/`task`); a `Status:` line records `claimed`/`resolved`.
- **Blocking**: a `Blocked by: NN, NN` line near the top. A ticket is unblocked when every file it lists is `resolved`.
- **Frontier**: scan `.scratch/<effort>/issues/` for files that are open, unblocked, and unclaimed; first by number wins.
- **Claim**: set `Status: claimed` and save before any work.
- Resolve: append the answer under an `## Answer` heading, set `Status: resolved`, then add a context pointer (gist + link) under the `## Decisions so far` heading in `map.md`.

## Spec builds and closing implementation tickets

Used by `/to-spec`, `/to-tickets`, `/implement-spec` and `/code-review`.

- **Closing a ticket**: change the ticket's `**Status:** ready-for-agent` line to `**Status:** resolved`, then append a `## Comments` entry naming the integration merge, the code-review fix commit (if any), and the verification result (e.g. test count). Device-only items that remain unverified are called out with a pointer to `docs/android-saf-manual-verification.md`.
- **Integration branch**: a spec build lands on `integration/<feature-slug>` (for example `integration/amarkdown-v1`); the base is `main`. Individual ticket branches merge into it; nothing is pushed unless the user asks.
- **Code review fixed point**: unless the user names another fixed point, `/code-review` for a spec build diffs against `main` (the commit the integration branch started from). Store the review reports under `.scratch/<feature-slug>/reviews/` so they live beside the spec and tickets.
