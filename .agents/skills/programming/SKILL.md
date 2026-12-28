---
name: programming
description: >-
  Load this skill for programming tasks, including writing, refactoring,
  debugging, testing, or reviewing code and related commits or PRs.
---

# Programming

## Workflow

1. Clarify the requested behavior and the expected complexity. For nontrivial
   work, state a short plan before editing.
2. Inspect `git status` and read the relevant source, tests, callers, and
   manifests before editing. Follow existing patterns; do not overwrite or
   include unrelated changes.
3. Implement the simplest concise solution with a minimal diff. Prefer clear
   code over clever code; avoid speculative abstractions and unrelated cleanup.
4. Add or update focused tests for behavior changes. Run the project's
   documented formatting, test, and build checks.

   If a check fails, report the error and whether it predates the change. Do
   not hide a failure by weakening tests or lint rules.
5. Review the diff and use small, targeted, independently reviewable commits.
   Stage only the files belonging to each commit; never include unrelated or
   pre-existing changes.

## Unexpected complexity and design choices

If an unexpected difficulty makes the implementation substantially more complex
than the user expected, pause before expanding the design and explain the impact
concisely.

If that difficulty has several reasonable solutions, present the options and
their trade-offs and wait for user feedback before proceeding. Do not silently
choose a large refactor or a new architecture.

## Communication and commits

For answers, commit messages, PR descriptions, and comments, prepare a draft
first (internally or in the scratchpad), then deliver a concise final version.
Do not include the draft or private deliberation unless asked.

- Commit subjects: short, simple, and understandable at a glance, scoped to
  the affected component or module when useful. Use the user's suggested title
  when it accurately describes the change; simple or informal wording is fine.
- Commit bodies: omit them when the subject is sufficient and the user prefers
  a title-only commit. Otherwise, state what changed, why, and how it was
  verified.
- PR descriptions: state what changed, why, and how they were verified; omit
  narrative about alternatives already rejected.
- Code comments: describe behavior or non-obvious constraints, not the thought
  process behind writing the code.
- Final responses: summarize the changes, checks run, and any open question.

Example of concise user-facing text:

```text
Added token validation with focused tests.
Verified with the project's test command.
```

## Difficulties log

Maintain `DIFFICULTIES.md` at the workspace root. Append an entry when a task
reveals a difficulty the user did not mention, requires more complexity than
expected, or presents a design choice needing feedback. Include the task, the
expected and actual complexity, the difficulty, options considered, the user's
decision, and the resolution. Keep entries factual and concise, and link to the
relevant commit or PR when useful.

Use this entry format:

```markdown
## YYYY-MM-DD - Short title

- Task and expected complexity:
- Unexpected difficulty:
- Options and trade-offs:
- User feedback or decision:
- Resolution and verification:
```
