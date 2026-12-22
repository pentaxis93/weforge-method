# Gas City: a preview of a reload that names the sessions it would restart

Whoever changes a running city's configuration cannot see beforehand which
open sessions the change would restart. Gas City knows the answer and gives it
only by acting on it. The city asks for a preview, so that a proposal to change
a city can carry it
(`docs/superpowers/specs/2026-12-22-merged-is-running-design.md`, section 5).

**State:** drafted on 2026-12-22 against v1.5.1 from a reading of its source.
Its cold review ran the same day, on `gpt-6.2-sol`, and its changes are
applied. It is a request for something Gas City does not have, so it departs
from [the README's form](README.md) in two things: it has no failure to
reproduce, only an absence that a one-line test shows, and it carries no patch,
since what the answer should hold is the maintainers' to say first. It is ready
for the Mayor to post once entry 11 has had its response.

## The failure

Read in v1.5.1:

- What restarts an open session is the difference between the hash it was
  started with, `started_config_hash` on its bead, and
  `runtime.CoreFingerprint` of what the config asks of it now
  (`cmd/gc/session_reconciler.go`, "Config drift"). The second comes from
  `sessionCoreConfigForHashInfo(tp, info)`, which reads the session's own bead
  as well as the config. So two resolved configs do not give the answer.
- What then happens depends on the session: an attached one is left; one in
  use, waiting for input, or holding open work is deferred; one whose launch
  alone changed may have its agent relaunched where it stands; and otherwise a
  configured named one is restarted in place and an ordinary one drained.
- `gc start --dry-run` lists what a city would start, and compares nothing
  with an open session. `gc config show` resolves a config and knows no
  session. `gc reload` has `--soft` and no form that only answers.
- `acceptConfigDriftAcrossSessions` (`cmd/gc/soft_reload.go`) already walks the
  open sessions that have a stored hash and an entry in the desired state,
  computes both hashes for each, and knows which differ. It then writes.

A tool outside Gas City could answer only by keeping a second copy of these
rules and following each release.

## The reproduction

A test beside those of `cmd/gc/cmd_reload_test.go`:

```go
func TestReloadHasAFormThatOnlyAnswers(t *testing.T) {
	var stdout, stderr bytes.Buffer
	cmd := newReloadCmd(&stdout, &stderr)
	if cmd.Flags().Lookup("dry-run") == nil {
		t.Fatal("gc reload has no --dry-run: nothing says which open sessions a change would restart")
	}
}
```

It fails on v1.5.1. It shows that the command is missing, and no wrong
behavior: this is a request.

## The issue's text

> **Preview a reload: which open sessions would it restart, and why**
>
> Before a config change lands in a running city we want to say, in its review,
> which open sessions it would restart. Nothing in v1.5.1 gives that.
> `gc start --dry-run` lists what a city would start and compares nothing with
> open sessions. Comparing two `gc config show` outputs does not answer either,
> since the drift hash also reads the session's own bead
> (`sessionCoreConfigForHashInfo`).
>
> The controller has all of it. The smallest form we can think of is `gc reload
> --dry-run --config <path> [--json]`, answered by the controller. It loads the
> candidate config from a path outside the city's own directory, since a
> candidate written there is picked up by the watcher first. It builds the
> desired state from it, applies and writes nothing, and prints for each open
> session, as things stand at that moment:
>
> - its name and template;
> - the fields that differ, as `CoreFingerprintDriftFieldsFromJSON` names them
>   today in the log, or that the session has no stored hash;
> - what the reconciler would do: nothing, relaunch the agent, restart in place,
>   drain, or defer, with the reason (attached, active, pending input, open
>   work);
>
> and the open sessions whose agent the candidate no longer has. We read it as a
> prediction and not a promise, since a session can become idle a moment later.
>
> Is this something you would take, and in this shape? We can write it.
