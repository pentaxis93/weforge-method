# Gas City has two build lines. Release keeps the qualified tagged build;
# main pins upstream's native-read lane for weekly rebases and proving before
# deployment. The selector in gascity-line.txt changes the default outputs,
# while both lines remain available for testing and returning to release.
# Each line reads its series in order and builds static with its pinned Go.
# A patch is developed in the routine's checkout and exported from its commit.
{
  lib,
  buildGoModule,
  fetchFromGitHub,
  fetchurl,
  git,
  go_1_26,
  go_1_27,
  line ? "release",
  jq,
  lsof,
  procps,
  tmux,
  util-linux,
}:
assert builtins.elem line [ "release" "main" ];
let
  main = line == "main";
  base = if main then builtins.fromJSON (builtins.readFile ./gascity-main/base.json) else null;
  seriesFile = if main then ./gascity-main/series.txt else ./gascity-series.txt;
  patchDir = if main then ./gascity-main else ./.;
  # The patches, one name a line, in the order they apply.
  series = lib.filter (name: name != "") (
    map lib.strings.trim (lib.splitString "\n" (builtins.readFile seriesFile))
  );
  release = "1.5.1";

  # Each line uses the exact Go version its source requires.
  go = (if main then go_1_27 else go_1_26).overrideAttrs (old: rec {
    version = if main then "1.27.4" else "1.26.10";
    src = fetchurl {
      url = "https://go.dev/dl/go${version}.src.tar.gz";
      hash = if main then "sha256-c8+4VxrsDAEXdofbhxY9Rqog6XeWcncokaoXZU2aYJk=" else "sha256-/WPog7ovK/ypPBZGsx6+9j4rHk0rMXyXidl2po2B828=";
    };
  });
in
rec {
  gc = (buildGoModule.override { inherit go; }) rec {
    pname = "gascity";
    # gc version reports the line's base and the series' names joined by dots,
    # which stay one semver build metadata.
    version = "${if main then "${base.nextPatch}-main.${base.commitDate}" else release}+${lib.concatStringsSep "." series}";
    src = fetchFromGitHub ({
      owner = "gastownhall";
      repo = "gascity";
    } // (if main then {
      inherit (base) rev hash;
    } else {
      tag = "v${release}";
      hash = "sha256-ZvMkHGt6qG2CME1a+cE/lltB9tfG0nsKXpyExgYuiM4=";
    }));
    patches = map (name: patchDir + "/gascity-${name}.patch") series;
    vendorHash = if main then "sha256-Jyow1cfAnqrMt5G++WXr8YsMamEh0h7oudMsKQLE4hM=" else "sha256-m5hgZE7DLwdpDSgt91A1PgJnRopzBXndppNT5hDywdo=";
    subPackages = [ "cmd/gc" ];
    env.CGO_ENABLED = "0";
    # Stamp the pinned commit and its time. buildGoModule adds -trimpath and
    # -buildid=, and a build from a source tarball embeds no VCS stamps.
    ldflags = [
      "-s"
      "-w"
      "-X main.version=v${version}"
      "-X main.commit=${if main then base.rev else "4f698fe2a7eefae49e545c5e38189f1b63fb9b39"}"
      "-X main.date=${if main then base.commitTime else "2026-10-24T09:43:04Z"}"
      "-X github.com/gastownhall/gascity/internal/productmetrics.compiledReleaseTag=${version}"
    ];
    # The tools gc's queries and hooks run.
    nativeCheckInputs = [
      git
      jq
      lsof
      procps
      tmux
      util-linux
    ];
    # The series changes cmd/gc and internal/config, and, for the load memo,
    # the packages that write config and so reset it (internal/configedit,
    # internal/doctor, internal/importsvc, internal/migrate, internal/packman),
    # and, for the hook patch, internal/events, internal/api and
    # internal/mail/beadmail.
    # #7497's own tests run by name, then internal/config whole, which holds the
    # memo's and the copier's tests, and cmd/gc's tests of what the series
    # changes: hooks, claims, demand, work queries and routing, and the memo's
    # command tests. The two tests that show a writer resets the memo, in
    # internal/doctor and internal/migrate, run by name. The hook patch's tests
    # in cmd/gc are in that selection (`Hook` takes the hook's load, timeout and
    # event tests; `BdTimeoutKills`, `MailCheck` and `NudgeDrain` take the bd
    # timeout's group, the mail check and the nudge drain), and its payload and
    # route tests in internal/api and internal/mail/beadmail run by name. Its
    # timeout tests use a fake dolt and so run here; a hook test that needs a
    # real Dolt goes in that selection's skip and runs only by
    # ./gascity-series.sh. The rest of cmd/gc is not run: in the sandbox some
    # fifty of its tests fail, the same set with the patch and without it, on
    # /usr/bin/env, /bin/echo and python3, which the sandbox lacks, and on
    # inspecting fake Dolt servers' processes; the set changed between runs.
    # The main line's native-reads patch changes internal/beads' native
    # conversion: its conformance case, which reads one set of rows through the
    # native and bd stores and compares the whole Bead, and the two upstream
    # tests it changed run by name. The 7835 patch makes only a long-lived open
    # spend the admission ladder's recover rung: the zombie ladder's cases
    # (internal/beads) and the one-shot case of TestProxiedReopenEscalationLadder
    # (cmd/gc) run by name. The spawn-storm patch changes the order's script
    # to read its pool and id lists through pipes: the order's tests
    # (examples/gastown, the TestSpawnStormDetect family, which holds the two
    # cases that pin the pipes) run, after the script's shebang names the
    # sandbox's bash, since the sandbox has no /usr/bin/env. The
    # antigravity-skills patch gives the antigravity provider a skill sink:
    # internal/materialize's sink cases and the cmd/gc case that resolves a
    # wrapped antigravity provider to that sink run by name. The release
    # line's antigravity-session patch adds the copies a session's directory
    # gets, the command rendered at the scope root for the retarget, and the
    # trust of the session's own directory; its cases run by name beside.
    # The release line's ready-blockers patch changes the readiness check's
    # blocker lookup in internal/beads: BdStore's Ready cases
    # (TestBdStoreReady*), which hold the patch's own, run by name. They hold
    # the demand-reads patch's blocker-memo cases too; its cmd/gc cases are in
    # the `Demand` selection. The orders-lane patch's cases (the lane's own, the
    # tick that no longer dispatches, the standalone store reload, the
    # retention watchdog) run by name, with the upstream cases that patch
    # changed (the FS-pressure skip and the two watchdogs). The release line's
    # completions-sweep and 7809 patches' cases run by name, with the upstream
    # test 7809 changed that holds every Bead field to be compared or exempt.
    # The release line's rig-roster case runs by name, and its config.LoadRigs
    # cases with internal/config; the open-once cases are in the `Demand`
    # selection. The suspended-named cases are in the `NamedSession` selection,
    # on both lines.
    # The release line's doctor-reads patch is upstream's #7340: its memo's
    # cases and those of the two checks it changed run by name.
    # The release line's 7873 patch dates a store's first reconcile from its
    # prime: its own case, the due time's upstream case and the test that holds
    # every cache field to be compared or exempt run by name.
    # Release's two skipped tests match the selection by name and resolve a provider
    # through /bin/echo. Main adds StagesUninstalledMergeableCodexHook with
    # the same provider fixture, so its skip also names that test.
    checkPhase = ''
      runHook preCheck
      export HOME="$TMPDIR/home"
      mkdir -p "$HOME"
      go test -count=1 -v ./cmd/gc -run '^(TestHookClaimMatchesRouteWorkflowRunTargetFallback|TestHookClaimAndDemandRejectRoutedTopology|TestFilterUnreadyHookCandidatesPreservesOwnedWorkflowAnchor|TestDemandCountsExactlyTheClaimableRows|TestSlotSuffixCollapseIsPersistedForClaimableFormsOnly|TestGoPredicateAndGeneratedQueryAgreeRowByRow)$'
      go test -count=1 -v ./internal/config -run '^(TestEffectivePoolDemandQueryDoesNotCountStructuralLatches|TestWorkQueryGolden)$'
      go test -count=1 -p "$NIX_BUILD_CORES" ./internal/config
      go test -count=1 -v ./internal/doctor -run '^TestImplicitImportCacheFixResetsTheLoadMemo$'
      go test -count=1 -v ./internal/migrate -run '^TestApplyResetsTheLoadMemo$'
      go test -count=1 -v ./internal/api -run '^(TestHookTimedOutPayloadIsRegisteredWithItsThreeFields|TestHookTimedOutPayloadOmitsAnEmptySessionID|TestEveryKnownEventTypeHasRegisteredPayload)$'
      go test -count=1 -v ./internal/mail/beadmail -run '^TestCheckRoutesReadsUnreadMessagesForTheGivenRoutes$'
      go test -count=1 -v ./internal/materialize -run '^(TestVendorSink|TestSupportedVendorsStable)$'
      go test -count=1 -v ./cmd/gc -run '^TestEffectiveAgentProviderFamily_WrappedAntigravityHasSkillSink$'
      go test -count=1 -v ./cmd/gc -run '^TestPollerSessionIdleEnoughReadsAntigravityFooter$'
      ${lib.optionalString (!main) "go test -count=1 -v ./internal/runtime/tmux -run '^TestProviderPeekReadsTheAgentPaneOfASplitSession$'"}
      ${lib.optionalString (!main) "go test -count=1 -v ./internal/materialize -run '^(TestRunCopyLinksLeavesRealDirectories|TestRunCopyLinksRefreshesAndPrunesCopies|TestRunCopyLinksLeavesUserDirectories|TestRunWithoutCopyLinksMakesLinks)$'"}
      ${lib.optionalString (!main) "go test -count=1 -v ./cmd/gc -run '^(TestInternalMaterializeSkillsAntigravityLeavesCopiesInASessionWorkdir|TestInternalMaterializeSkillsAntigravityKeepsLinksAtTheScopeRoot|TestResolveTemplateAntigravityAtScopeRootRendersMaterializeForRetarget|TestWithAntigravityTrust|TestBuildPreparedStart_AntigravityTrustsItsWorkDir)$'"}
      ${lib.optionalString (!main) "go test -count=1 -v ./internal/beads -run '^TestBdStoreReady'"}
      ${lib.optionalString (!main) "go test -count=1 -v ./cmd/gc -run 'OrdersLane|TickDoesNotDispatchOrders|TickSkipsDueOrderDispatch|StandaloneStoreReload|NudgeMailSweepWatchdog|OrderTrackingWatchdogs|^TestOrderTrackingRetentionWatchdog|HistoryWatchdogs|RunDispatchesOrdersBeforeStartupReconcile|StartupDispatchClosesStaleTrackingFirst'"}
      ${lib.optionalString (!main) "go test -count=1 -v ./internal/mail/beadmail -run '^TestSweepReadMessagesBeforeContextStopsAfterTheBeadInHand$'"}
      ${lib.optionalString (!main) "go test -count=1 -v ./cmd/gc -run '^(TestEventExportConfiguredReadsTheSupervisorsConfig|TestCompletionsDeltaPassReadsNoStoreWithoutAnExport|TestBeadCopyDifferenceWitnessesEveryDurableField)$'"}
      ${lib.optionalString (!main) "go test -count=1 -v ./internal/beads -run '^(TestCachingStoreOverBdLiveOpenSkipsParkedRows|TestBdStoreStatusMapping)$'"}
      ${lib.optionalString (!main) "go test -count=1 -v ./cmd/gc -run '^TestProviderScopeOwnershipKeyDoesNotComposeTheCity$'"}
      ${lib.optionalString (!main) "go test -count=1 -v ./cmd/gc -run '^(TestDoctorBdReadMemo|TestBdReadMemo|TestWithBdReadMemo|TestDoctorRoutedToForks|TestV2RoutedToNamespaceCheck|TestHoldLabelConventionsCheck)'"}
      ${lib.optionalString (!main) "go test -count=1 -v ./internal/doctor -run '^TestDoctorBeforeFixPrecedesFixAndVerify$'"}
      ${lib.optionalString (!main) "go test -count=1 -v ./internal/beads -run '^(TestCachingStoreWritesDoNotPostponeTheFirstReconcile|TestCachingStoreNextReconcileDelayUsesFreshnessWatchdog|TestMergeOracleFieldCoverage)$'"}
      ${lib.optionalString main "go test -count=1 -v ./internal/beads -run '^(TestNativeReadParityConformance|TestNativeDoltStoreConvertsDefaultPriorityAsP2|TestNativeDoltCreatedFormFollowsTheStore|TestZombieLadder.*)$'"}
      ${lib.optionalString main "go test -count=1 -v ./cmd/gc -run '^TestProxiedReopenEscalationLadder$'"}
      ${lib.optionalString main "patchShebangs internal/bootstrap/packs/core/assets/scripts/spawn-storm-detect.sh"}
      ${lib.optionalString main "go test -count=1 -v ./examples/gastown -run '^TestSpawnStormDetect'"}
      go test -count=1 -p "$NIX_BUILD_CORES" ./cmd/gc \
        -run 'Hook|BdTimeoutKills|MailCheck|NudgeDrain|Claim|Demand|ScaleCheck|NamedSession|WorkQuery|RunTarget|GoPredicate|SlotSuffix|TierThree|ControlRow|Agreement|Routed|Topology|Latch|LoadMemo|MeasuredCommands|MemoNeverBegins|EditThenReadBack|ImportInstallIsSeen|BuiltinRefreshThatWrites|RigAddIsSeen|SupervisorLoadsAsUpstream' \
        -skip '^(TestMaterializeProviderOverlays_SkipsMergeableCodexHook|TestPrepareTemplateResolution_LaterOverlayLayerOverridesManagedHook${lib.optionalString main "|TestMaterializeProviderOverlays_StagesUninstalledMergeableCodexHook"})$'
      runHook postCheck
    '';
    meta.mainProgram = "gc";
  };

  src = gc.src;

  # The Go the build uses, for the routine's checkout.
  inherit go;
}
