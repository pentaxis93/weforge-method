# Answer what was written on a proposal

Write the factory's one answer on a proposal that waits for its owner, and
record on the bead which entries it answers, so that the patrol does not mail
them again. The Mayor runs it, after reading the proposal with `weforge-forge
comments`.

```sh
gc weforge-method answer <bead> --body-file <file> --entries <key>[,<key>...] [--city <path>]
```

- `<bead>` is the bead that holds the wait's record: a part, or the phase bead
  of a plan.
- `--body-file <file>` is the answer, written on the proposal under the
  factory's own identity.
- `--entries <key>,...` are the entries it covers, each
  `<kind>:<id>@<version>` as `comments` gives them and the patrol's mail lists
  them. `<kind>` is `comment`, `review` or `code`.
- `--city <path>` names the city whose stores hold the bead, when `GC_CITY`
  does not.

## The order of the two writes

The comment first, through `weforge-forge comment` with the record's
repository and proposal. Only where the forge took it are the entries added
to `weforge.wait.read`, so that no entry is marked as answered by an answer
that was never written. A success also removes `weforge.wait.unanswered`.

An entry that needs no answer is added with `gc bd update`, not with this
command.

## An answer that cannot be written

Where the forge refuses the comment or the write fails, the entries are not
recorded. The command writes `weforge.wait.unanswered` on the bead as
`<reason>: <message>`, the reason being the forge's refusal or `failed`, so
that the card can say an answer could not be written. Where the bead held no
such note, it first mails the Mayor. A mail that cannot be sent leaves no
note, so that the next failure mails.

Where the comment is written and the record is not, the run fails and says
so: running it again would write a second comment, so add the entries with
`gc bd update`.

## Output and exit status

```text
answered: <comment id>
```

`0` the comment is written and its entries recorded; `1` a command failed;
`2` a refusal: a malformed key, an empty or unreadable answer, a bead with no
proposal that waits, all before any write, or the forge's refusal of the
comment, after the note and the mail.
