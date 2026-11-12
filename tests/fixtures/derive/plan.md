# loop-in-city fixture plan

Status: approved. Slug: `loop-in-city`.

**Spec:** `tests/fixtures/derive/spec.md`

### Part 8: weforge-commons, carry the plan's text

Carry the part's prose: `loop-in-city`.
This line completes the prose.

**Requirements**

1. Carry the text, including `code: # literal`.
   Keep this continuation.
2. Chain the second task after the first.

#### Task 8.1: carry `text: # literal`

**Covers:** 1

Keep: `backticks`, #, "quotes", \slashes and café.

```markdown
## A heading inside a code fence
### Part 99: ignore, this is code
#### Task 8.9: also code
```

Verify: `cargo test --test derive`
with the fixture's exact text.

- [ ] This checklist line is omitted.

#### Task 8.2: chain the second task

**Covers:** 2

Keep this second brief intact.

Verify: `cargo test --test derive`.

- [ ] This checklist line is omitted too.

### Another section

#### Task 8.0: outside the part

This must not be parsed as part of the build.
