# loop-in-city fixture plan with an order between parts

Status: approved. Slug: `loop-in-city`.

**Spec:** `tests/fixtures/derive/spec.md`

### Part 6: the city, the drill

The Mayor's own.

### Part 7: weforge-commons, the record

**Waits on:** nothing

Its plan is written later.

### Part 8: weforge-commons, carry the plan's text

**Waits on:** Part 6 merged, Part 7 closed,
other-change Part 2 closed
**Weight:** routine

Carry the part's prose.

```markdown
**Waits on:** Part 99 merged
**Weight:** heavy
```

**Requirements**

1. Carry the text.

#### Task 8.1: carry the text

**Covers:** 1

**Waits on:** this is a task's brief, and no part's line.

Verify: `cargo test --test derive`.

#### Task 8.2: chain the second task

**Covers:** 1

Verify: `cargo test --test derive`.
