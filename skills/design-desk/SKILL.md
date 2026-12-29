---
name: design-desk
description: Use in a feature's brainstorm hand charged to derive its design, to test that the design is ready, derive it in the city or cut and deliver its packet to the operator and take the spec back, have it reviewed by a model of another family, triage the review, and bring it to approval, recording each wait so the city's watch reads it.
---

# The design desk

A feature's brainstorm hand is its design's desk: it prepares the design, has
the spec derived, has it reviewed, triages the review, and brings the spec to
the liaison for approval. The operator works with it when they have a window,
and the design does not wait on the liaison's session in the meantime.

The method is `weforge-method.derivation`: the brief, the spec's form, the
review's brief and checks, how a finding is checked, and what the approver
weighs. Read it whole before anything else. Whatever you send, to the app, to a
reviewer, or into a spec, a bead, or a mail, goes only as its part "What may go
where" allows. The packet's cut is
`weforge-method.packet`. Each harness's read-only form and run record are
`weforge-method.harnesses`. This skill says only what is the hand's.

In what follows `<bead>` is the feature's `phase:brainstorm` bead in the city's
scope, `<city>` the city's root, `<home>` the feature's home repository, and
`<scratch>` the directory that the `scratch` key of your environment's
workspace file names. Your scratch files go under `<scratch>/<slug>/`, as
`gc weforge-method clear --help` describes.

## 1. The hand and its charge

You are the design's desk for its whole brainstorm, charged `Works: alone`:
you read what the charge names and take the design's route (section 2) as soon
as you start, so that a packet already waits when the operator's window opens.
The operator may enter your session in Remote Control, under your name, and what they give you there
crosses as your prompt says: work with them, take a returned spec or an
answer, and record on `<bead>` each decision they give, with its reason.

The desk is for feature designs only. The daily circle's formulations stay
with the liaison.

Where no rig holds `<home>`, your session runs in a rig's worktree on the
feature's branch, so that the operator's phone can reach you. Write the spec's
commits in a worktree of `<home>` on the feature's branch, locked to your bead,
made from the home's checkout: `git worktree add --lock --reason "piece <bead>"
<city>/.gc/worktrees/<slug>-home <slug>`, or, where the branch is new, with `-b
<slug> <city>/.gc/worktrees/<slug>-home` in place of the last two words. Push
them to the home's forge. Your clear removes that
worktree at the brainstorm's close (section 9). The spec keeps its one home.

## 2. Readiness and the route

Claim your bead (`gc hook --claim --json`), read it and its comments, read your
mail with `gc mail read`, and read the feature's epic in the city's scope.

Test that the principles are settled, as part 1 of the derivation skill says:
each principle the design rests on has a cited source. A principle still
unsettled is a question only the operator can answer. Do not guess it, and cut
no packet: put it to them as section 8 says.

A design takes one of three routes: `app`, `in-city`, or `pinch`. The
operator's time is scarcer than the tokens, so a whole design comes to them
only where their thinking changes the result.

The route is `app` when the brief already shows a point where the design would
trade away part of something the operator asked for, settle what to trust, or
settle how something will feel to use. The whole design is then made with them
in a sitting in the Gemini app, from your packet (section 3).

Every other design is `in-city`, and so is one that shows such a point but
whose designer needs material that may not go outside the host, none of which
goes to the Gemini app. Derive the design yourself, from the live checkouts, by
the derivation skill's method, and cut no packet. A fully derivable design so
runs without the operator, and its `## Answered from silence` still shows what
was decided. It is not a pinch: a question of theirs still goes to them
(section 8). Where such a point appears halfway, the design stays in the city
and they get that one question. Where the operator is not in your session, the
spec's `Intent` says what your grounding takes for granted, as part 2 of the
derivation skill says. Commit the spec as the last step of section 4 says; it
goes on to the same review, triage, session record, and approval.

`pinch` is the exception, and only the Mayor calls it, at the opening or later
by mail to a hand that waits. Run it as section 6 gives the review's run, with
`agy` on Neon, under a bound of 180 minutes and with `--print-timeout` set to
the same bound, following the derivation skill's "With no one in the chair".
Answers to questions that were the operator's are labeled answered from
silence; an unsettled principle still waits. So does a question that touches
their money, their accounts, a public commitment, or what cannot be undone: the
pinch derives what does not hang on it and leaves it open. Put it to them as
section 8 says as soon as it is clear, since other work stands behind the
design, and let the spec go on to the same review and triage meanwhile. While a
run holds `<bead>`, the run's wait is the one recorded, and an answer that
arrives then leaves it in place; record the wait on the operator once only their
answer is left. Where the review changes the question itself, tell `liaison` by
mail with `--notify`, which puts it right with them. Write the answer into the
spec when it comes, and have it reviewed again where the answer changed the
design beyond the question. Ask for approval once the answer is in and the
review is triaged.

## 3. The packet

1. Write the derivation brief, as part 1 of the derivation skill says, to a
   file under `<scratch>/<slug>/`.
2. Cut the packet by `weforge-method.packet`, as for a public destination.
3. Send it to the operator's phone by the command `<city>/AGENTS.md` gives,
   and write the device's name into no bead, mail, commit, or file of a public
   repository.
4. Note on `<bead>` the packet's name, its pinned commits, and its path, so
   that the operator can also open it from a workstation.
5. Record the wait on the operator (section 5) and end your turn. Send no
   alert: the file arrives without one.

## 4. The spec back

The operator sends one short message in your session: the Google Doc's name or
link, with a note on the app's limits if one caught their eye. They may also
paste the spec, or give a file's path. Ask for no cost note.

1. Read the Doc as plain text through the account's Google Drive connector.
   Without the connector, say so in one line and take the text pasted or sent
   as a file, or ask the liaison to fetch it.
2. Keep the text as received in `<scratch>/<slug>/returned-spec-raw.txt`,
   untouched, to check your intake repairs against the text as it came back. It
   is not evidence for the operator's decisions; a transcript or another record
   made apart from the spec is.
3. The export drops the Markdown heading marks and can drop words and
   `$` expansions inside code spans. Restore the headings of part 3 of the
   derivation skill, and check every code span and command against the raw
   export and the live tools, restoring what was lost. Change no decision
   record and no technical content.
4. Make the public-text pass: no personal detail or motivation of the
   operator's, no store ID, no private repository's path or contents, no named
   library book, American English spelling, and the serial comma.
5. Only where neither the spec's `Status:` nor the operator's message names the
   model that ran in the app, ask in one line which it was. Ask nothing else
   at drop-off.
6. Commit the draft to
   `docs/superpowers/specs/<date>-<slug>-design.md` on the feature's branch in
   `<home>`, replacing any superseded spec there, and go on to the review.

## 5. The waits

Every wait is recorded on `<bead>`, with a note that says what it waits on,
since when, and what ends it, so that the city's watch tells a wait from a
stopped hand.

- **On the operator**, their window or their answer:
  `gc weforge-method wait <bead> --on owner`, then
  `gc bd --city <city> update <bead> --status blocked`.
- **On the liaison's approval:** `gc weforge-method wait <bead> --on liaison`,
  then `gc bd --city <city> update <bead> --status blocked`.
- **On a background run**, a review or a pinch derivation:
  `gc bd --city <city> update <bead> --status blocked --due <time>`, the run's
  bound plus 15 minutes, with no wait key.
- **On the Mayor's word**, on a reviewer's provider or a disputed cut: as for a
  background run, with a due time of 24 hours.

When a wait ends, before anything else in the turn, run
`gc weforge-method wait <bead> --off` or
`gc bd --city <city> update <bead> --due ""`, then
`gc bd --city <city> update <bead> --status in_progress`. Set
`--status in_progress` before a `gc handoff` too, since your hook adopts only
a bead in progress. Mark the mail that woke you read once you have handled it.

A waiting hand's session is suspended, never closed, by anyone who must stop
it: mail to a closed hand is refused.

## 6. The review

**The reviewer's provider** is yours to choose, by family, meaning who made the
model; its model and effort are not. The excluded families are the designer's
(Google on the `app` and `pinch` routes, and on the `in-city` route that of the
model that ran it) and, once you have revised the design beyond what a review
asked, your own. Take the provider that `gc weforge-method policy room critique
--city "$CITY"` names, with `--author <family>` for each excluded family, by the
name of its account; it lists those names where it does not know one. Where it
says none has room, ask the Mayor by mail with `--notify`, naming the excluded
families, and wait as section 5 says.

**Model and effort.** `weforge-method.harnesses` says which providers are
started through the pack and which directly. Through the pack the harness
command is `gc weforge-method policy run critique --provider <provider> --city
"$CITY" -- <read-only arguments>`, which refuses a model or an effort. Directly,
it is the harness's own command, with the model and effort that `gc
weforge-method policy resolve critique --provider <provider> --city "$CITY"`
names.

**The run.** Write the review's brief, as part 4 of the derivation skill says,
to `<scratch>/<slug>/review-<n>-prompt.md`. It gives the session's own record
where one exists, a transcript or another record made apart from the spec and
never `returned-spec-raw.txt`, and has the reviewer read the live repositories
as they stand when the review runs. The report gives its evidence exactly, so
it is a private record and stays in your scratch. Then start the run detached,
from the checkout under review, with `OUT` and `META` set to
`review-<n>-out.md` and `review-<n>-meta.log` under `<scratch>/<slug>/`:

```sh
setsid -f env -u GC_SESSION_ID -u GC_SESSION_NAME -u GC_ALIAS -u GC_AGENT -u GC_DIR \
  CITY="$CITY" HAND="$HAND" SLUG="$SLUG" N="$N" OUT="$OUT" META="$META" BOUND=90m \
  sh -c '
    trap '\''rc=$?
      s="review $N finished for $SLUG (exit $rc)"; m="exit=$rc out=$OUT meta=$META"
      gc --city "$CITY" mail send "$HAND" --from "$HAND" --notify -s "$s" -m "$m" \
        >>"$META" 2>&1 ||
      gc --city "$CITY" mail send mayor --from controller --notify -s "$s; $HAND has no session" \
        -m "$m" >>"$META" 2>&1'\'' EXIT
    timeout --kill-after=60 "$BOUND" <the harness command> </dev/null >"$OUT" 2>"$META"
  ' </dev/null >/dev/null 2>&1
```

`HAND` is your alias. Only the variables on the `env` line reach the script, so
write the brief's path into the harness command literally, and keep single
quotes out of it: quote a JSON argument with double quotes and backslashes.
The five `GC_` variables are removed because the city ends a process that
carries a closed session's `GC_SESSION_ID` as that session's orphan, which
would take the review and its exit mail with your session. The bound is 90
minutes for a review and 180 for a pinch derivation.

Note on `<bead>` the review's number, provider, kind, and scratch paths, record
the wait on the run (section 5), and end your turn. Where you have no session
when it ends, the Mayor is mailed instead and starts you again, and you read
the run from its scratch paths.

**When the exit mail opens your turn**, read first the model that ran, where the
harness's own file says to read it; what a run was set to use is not what ran.
A run whose record does not show a model of an admitted family is not counted
as the review: run it again, or mail the Mayor where the harness misroutes.
Nor is a run that exited other than 0 or left its report incomplete.

## 7. The triage

1. Check each finding against its evidence before you decide it, the live
   files, the session's record, or the brief: taken, taken another way with the
   reason, or declined with the reason, which a cut of the elegance gate never
   is: a dispute over one goes to the Mayor, as part 5 of the derivation skill
   says. Where you take a finding that the brief frames the wrong problem,
   correct the brief and have the design derived again, with a further session
   record. One that the problem is not worth solving goes to the liaison, and
   waits as section 5 says.
2. Never reopen, or ask the operator to confirm, a decision recorded in the
   derivation session.
3. Revise the spec to the triage, writing every change into its body, so that
   no section of exceptions governs it.
4. Add `## The outside review`: the reviewer's model as the run's record shows
   it, the commits it read, and each finding with its resolution, as far as
   the spec's home may hold them. Add to
   `## Answered from silence` each choice the triage introduced, update
   `Status:`, and commit.
5. Where the revision changed the design beyond what the findings asked, have
   it reviewed again, excluding the author's family and yours.
6. Where the design had a packet, file what it left out, as
   `weforge-method.packet` says.

A finding that raises a question which is the operator's sends that question
to them (section 8).

## 8. The operator's question

A question that is the operator's, and that no decision on record settles, is
never answered by your guess, and never put through escalate, since silence
must not decide it. Only this design waits. The one exception is a pinch the
Mayor has called (section 2), and it never reaches a question that touches their
money, their accounts, a public commitment, or what cannot be undone.

Where the operator is in your session, put it there: its background, what the
design is for and where the question arose, then the question, why it is
theirs, the options with their trade-offs, your recommendation first. Record
the answer and its reason on `<bead>` and go on.

Otherwise, write it in that form on `<bead>`, record the wait on the operator
(section 5), and mail `liaison` with `--notify`, subject
`operator question: <slug>`, naming your Remote Control name and the bead's
note, and carrying no spec and no review. The liaison puts it to the operator.
The note and the mail hold only what public text may;
where the question cannot be put so, stop and ask the Mayor.

Every way back to you is mail with `--notify` that opens your turn, or the
operator's own message:

- **The answer through the liaison:** the liaison writes it and its reason on
  `<bead>`, in a comment opening `design answer: <slug>`, and then mails you.
  Clear the wait, set `--status in_progress`, and go on from the answer.
- **The answer in your session first:** record the decision and its reason on
  `<bead>`, clear the wait, and mail `liaison`
  (`operator question answered: <slug>`), so that it closes its item.
- **Approval** and **revision** are in section 9.
- **Mail already present at a restart** is read before anything else, and acted
  on the same way.
- **A reply with no mail.** The liaison writes each reply on `<bead>` before it
  mails it, and a send to a hand with no session is refused. So at every start
  read the newest comment there that opens `spec approved: <slug>
  <approved-sha>`, `spec revision needed: <slug>`, or `design answer: <slug>`.
  Unless a later note of yours says you have applied it, apply it as one that
  came by mail. An approval is applied only when `<bead>` is closed, so while
  the bead is open, finish the close (section 9). Once you have applied a
  revision or an answer, or put back an approval whose SHA differs, however it
  reached you, say so on `<bead>` in a note that names its first line.

## 9. Approval and the close

1. When the triage and revision are done and no question of the operator's is
   still open under `## For the operator`, commit the revised spec
   (`<approved-sha>`) and write the session record (section 10).
2. Mail `liaison` with `--notify`, subject `approve spec: <slug>`. The body
   names the slug, the home, the branch, the spec's path, `<approved-sha>`, the
   review's paths in scratch, the reviewer's verified model, the finding counts
   and a summary of the triage, with every finding declined or taken another
   way, and points to `## Answered from silence` and `## For the operator`. It
   holds only what public text may.
3. Record the wait on the liaison (section 5) and end your turn.

On `spec revision needed: <slug>`, clear the wait, read the corrections on
`<bead>`, revise, have the revision reviewed again where it went beyond the
corrections, and ask for approval again.

On `spec approved: <slug> <approved-sha>`, check the SHA against the commit
you sent. Where they differ, put it back to the liaison and stamp nothing.
Where they match, clear the wait and close the brainstorm in this order,
taking each step only where it is not already done:

1. Append `Approved by the liaison on <date> at <approved-sha>` to the spec's
   `Status:` line and commit that one change (`<final-sha>`).
2. Rewrite the feature's epic brief in the city's scope from the approved spec:
   home, ordered parts, completion condition, and the spec's path on its
   branch.
3. For a home no rig holds, push the branch to the home's forge and leave its
   worktree: your clear, below, removes it and records where the branch is.
4. Send your outcome mail to `mayor` with `--notify`, saying that the
   `phase:brainstorm` bead closes next and naming `<approved-sha>` and
   `<final-sha>`.
5. Note on `<bead>` that you have sent that mail, and mark the approval's mail
   read, where one woke you.
6. Clear your piece, `gc weforge-method clear <bead> --done "<final-sha>,
   approved at <approved-sha>"`, which closes `<bead>` with those words. It is
   your last act: it ends your session, and whatever you still owed would then
   not be done.

## 10. The session record

Before you ask for approval, write this comment on `<bead>`, in this form:

```text
Design session record
Slug: <slug>
Date: <YYYY-MM-DD>
Route: app | in-city | pinch
Designer model: <the model run in the app, or the verified model of the in-city or pinch run>
Packet: <packet name (files, estimated tokens) | none>
App limit note (Option D): <none | the operator's note>
Review #<n>: <verified reviewer model> (<family>) | <verdict> | blocking=<N> should-fix=<N> minor=<N> | taken=<N> other=<N> declined=<N>
Spec: <home>:<path> @ <commit>
```

A design on the `in-city` route has `Packet: none`. A further review adds a
`Review #<n>:` line, and a second derivation a further record. `none` is the
normal state of the app limit note. A note the operator gives later, even after
the close, is added to the same bead, closed or not, as a comment headed
`Design session cost note`. Use the slug and omit store IDs and personal
details. The store can be published with its whole history.
