# Gas City: a watched config change that open sessions keep their start by

A city whose files change on disk restarts its open sessions wherever the
change moves their configuration. `gc reload --soft` avoids that, and only for
the reload it asks for itself: the controller's own file watcher starts
another, which is never soft. So an edit that is followed at once by `gc
reload --soft` may still restart a session, by a race that no one outside the
controller can win for certain. The city meets this whenever its configuration
is merged and its checkout brought level
(`docs/superpowers/specs/2026-12-22-merged-is-running-design.md`, section 5).

**State:** drafted on 2026-12-22 against v1.5.1 from a reading of its source.
Its cold review is in the state that [the README's table](README.md) gives. The
reproduction and the patch below have not been compiled or run: they were
written while the host's heavy work was reserved. They are run, and corrected
where they need it, before anything is posted.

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

A soft reload that arrives after that tick still helps: its outcome is `no
change`, and it accepts the drift and cancels a drain already queued. It cannot
bring back a session that the first tick restarted in place, which is what a
named session's drift does.

## The reproduction

A case beside `TestCityRuntimeSoftReloadAcceptsDriftForAppliedAndNoChange` in
`cmd/gc/city_runtime_test.go`, on its scaffolding. It differs from the `applied`
case in two things: no request is staged, as when the watcher alone set the
flag, and the city asks for soft reloads.

```go
func TestCityRuntimeWatchedChangeAcceptsDriftWhenConfiguredSoft(t *testing.T) {
	for _, tc := range []struct {
		name     string
		soft     bool
		wantHash string
	}{
		{name: "default-keeps-drift", soft: false, wantHash: "old-cmd"},
		{name: "soft-accepts-drift", soft: true, wantHash: "new-cmd"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			cityPath := t.TempDir()
			tomlPath := filepath.Join(cityPath, "city.toml")
			writeCityRuntimeSoftReloadConfig(t, tomlPath, "")
			cfg, configRev := loadCityRuntimeControllerConfig(t, cityPath)
			writeCityRuntimeSoftReloadConfig(t, tomlPath, "1s")
			if tc.soft {
				appendDaemonSetting(t, tomlPath, "soft_config_reload = true")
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
			dirty.Store(true) // what watchConfigTargets does; no reload is staged
			var stdout, stderr bytes.Buffer
			cr := newTestCityRuntime(t, CityRuntimeParams{
				CityPath: cityPath, CityName: "test-city", TomlPath: tomlPath,
				ConfigRev: configRev, ConfigDirty: dirty, Cfg: cfg, SP: sp,
				BuildFn: func(*config.City, runtime.Provider, beads.Store) DesiredStateResult {
					return DesiredStateResult{State: map[string]TemplateParams{
						"worker": {Command: "new-cmd", SessionName: "worker", TemplateName: "worker"},
					}}
				},
				Dops: newDrainOps(sp), Rec: events.Discard, Stdout: &stdout, Stderr: &stderr,
			})
			cr.od = nil
			cs := newControllerState(context.Background(), cfg, sp, events.NewFake(), "test-city", cityPath)
			cs.cityBeadStore = store
			cr.setControllerState(cs)
			cr.sessionDrains = newDrainTracker()
			lastProviderName := "fake"
			var prevPoolRunning map[string]bool

			cr.tick(context.Background(), dirty, &lastProviderName, cityPath, &prevPoolRunning, "watch")

			updated, err := store.Get(sessionBead.ID)
			if err != nil {
				t.Fatalf("Get(session): %v", err)
			}
			want := runtime.CoreFingerprint(runtime.Config{Command: tc.wantHash})
			if got := updated.Metadata["started_config_hash"]; got != want {
				t.Fatalf("started_config_hash = %q, want %q; stderr=%s", got, want, stderr.String())
			}
		})
	}
}
```

`appendDaemonSetting` adds a line to the test city's `[daemon]` table. Without
the patch the second case fails: the setting is unknown, and no reload that the
watcher starts accepts drift. The first case passes before and after, and holds
the default.

## The smallest fix

One opt-in setting, off by default, and one more way into the acceptance that
is already there.

```diff
--- a/internal/config/config.go
+++ b/internal/config/config.go
@@ type DaemonConfig struct {
 	// PatrolInterval is the health patrol interval. Duration string (e.g., "30s", "5m", "1h"). Defaults to "30s".
 	PatrolInterval string `toml:"patrol_interval,omitempty" jsonschema:"default=30s"`
+	// SoftConfigReload makes a reload that the config watcher starts accept
+	// per-session config drift, as `gc reload --soft` does, instead of
+	// draining the drifted sessions. A plain `gc reload` still drains them.
+	// Defaults to false.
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
sentence in `gc reload --help`. A session whose agent the change removes is
drained as it is today.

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
> wins, a named session with drift is restarted in place before the soft reload
> runs. The soft reload that follows accepts what is left and cancels queued
> drains, but the restarted session has lost its conversation.
>
> We land config changes in a running city by merging them in git and
> fast-forwarding the city's checkout, so the write and the request cannot be
> one act.
>
> Would you take an opt-in setting, `[daemon] soft_config_reload = true`, that
> gives a watched change the same acceptance? It is off by default and leaves a
> plain `gc reload` as it is. A test on the scaffolding of
> `TestCityRuntimeSoftReloadAcceptsDriftForAppliedAndNoChange` and a small
> patch are ready. If you would rather have the request carry the files' new
> revision, or hold the watcher for a moment on request, we can write that
> instead.
