# Gas City: a preview of a reload that names the sessions it would restart

Whoever changes a running city's configuration cannot see beforehand which
open sessions the change would restart. Gas City knows the answer and gives it
only by acting on it. The city asks for a preview, so that a proposal to change
a city can carry it
(`docs/superpowers/specs/2026-12-22-merged-is-running-design.md`, section 5).

**State:** drafted on 2026-12-22 against v1.5.1 from a reading of its source.
Its cold review is in the state that [the README's table](README.md) gives. The
reproduction has not been compiled or run, for the reason that [the document on
a watched change](gascity-soft-watched-change.md) gives. It carries no patch:
what the answer should hold is the maintainers' to say first, and the issue
proposes the smallest form.

## The failure

Read in v1.5.1:

- What restarts an open session is the difference between the hash it was
  started with, `started_config_hash` on its bead, and
  `runtime.CoreFingerprint` of what the config asks of it now
  (`cmd/gc/session_reconciler.go`, "Config drift"). The second comes from
  `sessionCoreConfigForHashInfo(tp, info)`, which reads the session's own bead
  as well as the config. So two resolved configs do not give the answer.
- What then happens depends on the session: an attached one is left, a named
  one is restarted in place, and others wait on activity, on pending input, or
  on open work.
- `gc start --dry-run` lists what a city would start, and compares nothing
  with an open session. `gc config show` resolves a config and knows no
  session. `gc reload` has `--soft` and no form that only answers.
- `acceptConfigDriftAcrossSessions` (`cmd/gc/soft_reload.go`) already walks the
  open sessions, computes both hashes for each, and knows which differ. It then
  writes.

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
> The controller has all of it. `acceptConfigDriftAcrossSessions` in
> `cmd/gc/soft_reload.go` already walks the open sessions and compares the
> stored hash with the one the new config gives.
>
> The smallest form we can think of is `gc reload --dry-run [--json]`, answered
> by the controller. It loads the config on disk, builds the desired state from
> it, applies and writes nothing, and prints for each open session whose hash
> would differ:
>
> - its name and template;
> - the fields that differ, as `CoreFingerprintDriftFieldsFromJSON` names them
>   today in the log;
> - what the reconciler would do as things stand: restart in place, drain, or
>   defer, with the reason (attached, active, pending input, open work);
>
> and the open sessions whose agent the new config no longer has. An answer for
> a config at another path would let the review run before the change reaches
> the city's directory. It would be welcome, and it is not needed for a first
> version.
>
> Is this something you would take, and in this shape? We can write it.
