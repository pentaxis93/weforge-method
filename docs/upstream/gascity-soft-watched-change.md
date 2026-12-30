# Gas City: a watched config change that open sessions keep their start by

A city whose files change on disk restarts its open sessions wherever the
change moves their configuration. `gc reload --soft` avoids that, and only for
the reload it asks for itself: the controller's own file watcher starts
another, which is never soft. So an edit that is followed at once by `gc
reload --soft` may still restart a session, by a race that no one outside the
controller can win for certain. The city meets this whenever its configuration
is merged and its checkout brought level
(`docs/superpowers/specs/2026-12-22-merged-is-running-design.md` at
`f91be196`, section 5).

**State:** drafted on 2026-12-22 against v1.5.1 from a reading of its source.
Its cold review ran the same day, on `gpt-6.2-sol`, and its changes are
applied. The reproduction and the patch below have not been compiled or run,
so it is not ready to post. What is owed first: both compiled and run on v1.5.1
and with the patch, a case with a configured named session whose runtime is
seen to stop and start, and a cold review of the text as it then stands.

## The failure

Read in v1.5.1, in `cmd/gc`:

- `watchConfigTargets` (`controller.go`) sets the city's `configDirty` flag and
  pokes the loop once a changed file has been quiet for `debounceDelay`.
- `handleReloadRequest` (`city_runtime.go`) stages the request in
  `activeReload` and sets the same flag.
- The tick takes the flag with `dirty.Swap(false)` and then looks for a staged
  request. With none, the source is `reloadSourceWatch` and `manualReload` is
  nil.
- Only `manualReload != nil && manualReload.soft` leads to
  `applySoftReloadAcceptance`. So a tick that the watcher started goes on to
  `beadReconcileTick` with every session's stored hash as it was, and drains or
  restarts those whose configuration moved.

An attached session is left alone, and one that is in use, waits for input, or
holds open work is deferred. A configured named session that is idle is killed
and started in place (`resetConfiguredNamedSessionForConfigDriftInfo`), and an
idle ordinary one is drained. A soft reload that arrives after that tick still
helps: its outcome is `no change`, it accepts the drift that is left, and it
cancels a drain already queued. It cannot undo a restart in place. The
session's key is kept for a resume where there is one, so what is lost is the
running process and what the harness did not save.

## The reproduction

Two cases beside `TestCityRuntimeSoftReloadAcceptsDriftForAppliedAndNoChange` in
`cmd/gc/city_runtime_test.go`, on its scaffolding. They differ from its
`applied` case in one thing: no request is staged, as when the watcher alone set
the flag. The first uses only what v1.5.1 accepts and shows its behavior: the
reload is applied, and the open session's drift stands for the reconciler to
act on. The second is the patch's.

```go
func runWatchedChange(t *testing.T, daemonLine string) (storedHash, stdout string) {
	t.Helper()
	cityPath := t.TempDir()
	tomlPath := filepath.Join(cityPath, "city.toml")
	writeCityRuntimeSoftReloadConfig(t, tomlPath, "")
	cfg, configRev := loadCityRuntimeControllerConfig(t, cityPath)

	// The change on disk. The fixture ends with its [daemon] table, so a line
	// appended to the file belongs to that table.
	writeCityRuntimeSoftReloadConfig(t, tomlPath, "1s")
	if daemonLine != "" {
		f, err := os.OpenFile(tomlPath, os.O_APPEND|os.O_WRONLY, 0o644)
		if err != nil {
			t.Fatalf("open config: %v", err)
		}
		if _, err := f.WriteString(daemonLine + "\n"); err != nil {
			t.Fatalf("append config: %v", err)
		}
		if err := f.Close(); err != nil {
			t.Fatalf("close config: %v", err)
		}
	}

	store := beads.NewMemStore()
	sessionBead, err := store.Create(beads.Bead{
		Title:  "worker",
		Type:   sessionBeadType,
		Labels: []string{sessionBeadLabel},
		Metadata: map[string]string{
			"session_name":        "worker",
			"template":            "worker",
			"started_config_hash": runtime.CoreFingerprint(runtime.Config{Command: "old-cmd"}),
			"generation":          "1",
			"state":               "active",
		},
	})
	if err != nil {
		t.Fatalf("Create(session): %v", err)
	}
	sp := runtime.NewFake()
	if err := sp.Start(context.Background(), "worker", runtime.Config{Command: "old-cmd"}); err != nil {
		t.Fatalf("Start(worker): %v", err)
	}
	dirty := &atomic.Bool{}
	dirty.Store(true) // what watchConfigTargets does; no reload request is staged
	var out, errOut bytes.Buffer
	cr := newTestCityRuntime(t, CityRuntimeParams{
		CityPath:    cityPath,
		CityName:    "test-city",
		TomlPath:    tomlPath,
		ConfigRev:   configRev,
		ConfigDirty: dirty,
		Cfg:         cfg,
		SP:          sp,
		BuildFn: func(*config.City, runtime.Provider, beads.Store) DesiredStateResult {
			return DesiredStateResult{State: map[string]TemplateParams{
				"worker": {Command: "new-cmd", SessionName: "worker", TemplateName: "worker"},
			}}
		},
		Dops:   newDrainOps(sp),
		Rec:    events.Discard,
		Stdout: &out,
		Stderr: &errOut,
	})
	cr.od = nil
	cs := newControllerState(context.Background(), cfg, sp, events.NewFake(), "test-city", cityPath)
	cs.cityBeadStore = store
	cr.setControllerState(cs)
	cr.sessionDrains = newDrainTracker()
	lastProviderName := "fake"
	var prevPoolRunning map[string]bool

	cr.tick(context.Background(), dirty, &lastProviderName, cityPath, &prevPoolRunning, "watch")

	if !strings.Contains(out.String(), "Config reloaded:") {
		t.Fatalf("the watched change was not applied; stdout=%s stderr=%s", out.String(), errOut.String())
	}
	updated, err := store.Get(sessionBead.ID)
	if err != nil {
		t.Fatalf("Get(session): %v", err)
	}
	return updated.Metadata["started_config_hash"], out.String()
}

func TestCityRuntimeWatchedChangeLeavesDriftByDefault(t *testing.T) {
	got, _ := runWatchedChange(t, "")
	if want := runtime.CoreFingerprint(runtime.Config{Command: "old-cmd"}); got != want {
		t.Fatalf("started_config_hash = %q, want the one the session started with, %q", got, want)
	}
}

func TestCityRuntimeWatchedChangeAcceptsDriftWhenSoft(t *testing.T) {
	got, _ := runWatchedChange(t, "soft_config_reload = true")
	if want := runtime.CoreFingerprint(runtime.Config{Command: "new-cmd"}); got != want {
		t.Fatalf("started_config_hash = %q, want the accepted one, %q", got, want)
	}
}
```

The first passes on v1.5.1 and after the patch, and holds the default. The
second fails on v1.5.1. Neither shows a restart: the fixture's config declares
no agent `worker`, so the reconciler's drift branch passes the session over.
That is what the owed case with a named session is for.

## The smallest fix

One opt-in setting, off by default, and one more way into the acceptance that
is already there.

```diff
--- a/internal/config/config.go
+++ b/internal/config/config.go
@@ type DaemonConfig struct {
 	// PatrolInterval is the health patrol interval. Duration string (e.g., "30s", "5m", "1h"). Defaults to "30s".
 	PatrolInterval string `toml:"patrol_interval,omitempty" jsonschema:"default=30s"`
+	// SoftConfigReload makes a reload that the config watcher starts in a
+	// running city accept per-session config drift, as `gc reload --soft`
+	// does, instead of draining the drifted sessions. A plain `gc reload`
+	// still drains them, and so does the reload at the controller's own
+	// start. Defaults to false.
+	SoftConfigReload bool `toml:"soft_config_reload,omitempty"`
--- a/cmd/gc/city_runtime.go
+++ b/cmd/gc/city_runtime.go
@@ func (cr *CityRuntime) tick(
-	if manualReload != nil && manualReload.soft && manualReloadCompleted &&
-		(manualReply.Outcome == reloadOutcomeApplied || manualReply.Outcome == reloadOutcomeNoChange) {
+	softManual := manualReload != nil && manualReload.soft && manualReloadCompleted &&
+		(manualReply.Outcome == reloadOutcomeApplied || manualReply.Outcome == reloadOutcomeNoChange)
+	// cr.cfg is the config this tick applied, so the change that turns the
+	// setting on is itself accepted softly.
+	softWatched := configChanged && manualReload == nil && cr.cfg.Daemon.SoftConfigReload &&
+		manualReply.Outcome == reloadOutcomeApplied
+	if softManual || softWatched {
 		phaseStart = time.Now()
 		cr.applySoftReloadAcceptance(&manualReply, result.State, sessionBeads)
```

With it go the configuration reference that is generated from the struct, and a
sentence in `gc reload --help`. Three edges, each as `gc reload --soft` has it
or left alone. A change to orders alone is also `applied`, so it accepts any
drift that stands then. The reload at the controller's start
(`applyStartupConfigReload`) runs outside the tick and is not covered. A session
whose agent the change removes is drained as it is today.

## The issue's text

> **A config change the watcher picks up can restart sessions that `gc reload
> --soft` would have kept**
>
> `gc reload --soft` lets a running city take an edited config without draining
> the sessions it drifts. It covers only the reload it asks for. The config
> watcher sets the same dirty flag when the file on disk has settled, and a
> tick that finds the flag with no staged request reloads with
> `reloadSourceWatch` and never reaches `applySoftReloadAcceptance` (v1.5.1,
> `cmd/gc/city_runtime.go`, `tick`). So "write the files, then `gc reload
> --soft`" is a race between the debounce and the request. When the watcher
> wins, a configured named session that is idle is restarted in place before the
> soft reload runs. The soft reload that follows accepts what is left and
> cancels queued drains, but it cannot undo that restart.
>
> We land config changes in a running city by merging them in git and
> fast-forwarding the city's checkout, so the write and the request cannot be
> one act.
>
> Would you take an opt-in setting, `[daemon] soft_config_reload = true`, that
> gives a watched change the same acceptance? It is off by default and leaves a
> plain `gc reload` as it is. We have a test on the scaffolding of
> `TestCityRuntimeSoftReloadAcceptsDriftForAppliedAndNoChange` and a small
> patch.
