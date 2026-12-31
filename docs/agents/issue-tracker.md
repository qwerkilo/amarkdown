# Issue tracker: Local Markdown

Issues and specs live under `.scratch/<feature>/`: `spec.md` and one file per ticket in
`issues/NN-<slug>.md`. `scripts/check-issues.py` validates the layout, contiguous numbering,
`Status:` values and `Blocked by:` references; labels are in `triage-labels.md`
(`claimed`/`resolved` are also valid for wayfinding).

When the user asks for a feature/change deferred pending approval, design or other work, create
`.scratch/<slug>/issues/01-<slug>.md` in the same round with the request/options and
`**Status:** needs-info` (or `ready-for-agent` when settled), mention the path, and keep it open
until implemented and merged.

Spec builds land on `integration/<feature-slug>`; review reports go under
`.scratch/<feature-slug>/reviews/`. Nothing is pushed unless the user asks.
