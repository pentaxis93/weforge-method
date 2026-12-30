# Build the pinned Gas City release with the pack's ordered patch series.
{
  lib,
  buildGoModule,
  fetchFromGitHub,
  fetchurl,
  git,
  go_1_26,
  jq,
  lsof,
  procps,
  tmux,
  util-linux,
}:
let
  series = lib.filter (name: name != "") (
    map lib.strings.trim (lib.splitString "\n" (builtins.readFile ./gascity-series.txt))
  );
  release = "1.5.1";

  go = go_1_26.overrideAttrs (old: rec {
    version = "1.26.10";
    src = fetchurl {
      url = "https://go.dev/dl/go${version}.src.tar.gz";
      hash = "sha256-/WPog7ovK/ypPBZGsx6+9j4rHk0rMXyXidl2po2B828=";
    };
  });
in
rec {
  gc = (buildGoModule.override { inherit go; }) rec {
    pname = "gascity";
    # gc version joins the patch names as semver build metadata.
    version = "${release}+${lib.concatStringsSep "." series}";
    src = fetchFromGitHub {
      owner = "gastownhall";
      repo = "gascity";
      tag = "v${release}";
      hash = "sha256-ZvMkHGt6qG2CME1a+cE/lltB9tfG0nsKXpyExgYuiM4=";
    };
    patches = map (name: ./. + "/gascity-${name}.patch") series;
    vendorHash = "sha256-m5hgZE7DLwdpDSgt91A1PgJnRopzBXndppNT5hDywdo=";
    subPackages = [ "cmd/gc" ];
    env.CGO_ENABLED = "0";
    # Stamp the pinned commit and its time. buildGoModule adds -trimpath and
    # -buildid=, and a build from a source tarball embeds no VCS stamps.
    ldflags = [
      "-s"
      "-w"
      "-X main.version=v${version}"
      "-X main.commit=4f698fe2a7eefae49e545c5e38189f1b63fb9b39"
      "-X main.date=2026-10-24T09:43:04Z"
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
    # Run the suite in internal/config and the cases affected by the patches
    # elsewhere. The full cmd/gc suite needs tools, paths and services the
    # sandbox lacks. Use gascity-series.sh for the whole suite.
    # Preserve the script's blank lines so the release derivation stays identical.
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
      go test -count=1 -v ./internal/runtime/tmux -run '^TestProviderPeekReadsTheAgentPaneOfASplitSession$'
      go test -count=1 -v ./internal/materialize -run '^(TestRunCopyLinksLeavesRealDirectories|TestRunCopyLinksRefreshesAndPrunesCopies|TestRunCopyLinksLeavesUserDirectories|TestRunWithoutCopyLinksMakesLinks)$'
      go test -count=1 -v ./cmd/gc -run '^(TestInternalMaterializeSkillsAntigravityLeavesCopiesInASessionWorkdir|TestInternalMaterializeSkillsAntigravityKeepsLinksAtTheScopeRoot|TestResolveTemplateAntigravityAtScopeRootRendersMaterializeForRetarget|TestWithAntigravityTrust|TestBuildPreparedStart_AntigravityTrustsItsWorkDir)$'
      go test -count=1 -v ./internal/beads -run '^TestBdStoreReady'
      go test -count=1 -v ./cmd/gc -run 'OrdersLane|TickDoesNotDispatchOrders|TickSkipsDueOrderDispatch|StandaloneStoreReload|NudgeMailSweepWatchdog|OrderTrackingWatchdogs|^TestOrderTrackingRetentionWatchdog|HistoryWatchdogs|RunDispatchesOrdersBeforeStartupReconcile|StartupDispatchClosesStaleTrackingFirst'
      go test -count=1 -v ./internal/mail/beadmail -run '^TestSweepReadMessagesBeforeContextStopsAfterTheBeadInHand$'
      go test -count=1 -v ./cmd/gc -run '^(TestEventExportConfiguredReadsTheSupervisorsConfig|TestCompletionsDeltaPassReadsNoStoreWithoutAnExport|TestBeadCopyDifferenceWitnessesEveryDurableField)$'
      go test -count=1 -v ./internal/beads -run '^(TestCachingStoreOverBdLiveOpenSkipsParkedRows|TestBdStoreStatusMapping)$'
      go test -count=1 -v ./cmd/gc -run '^TestProviderScopeOwnershipKeyDoesNotComposeTheCity$'
      go test -count=1 -v ./cmd/gc -run '^(TestDoctorBdReadMemo|TestBdReadMemo|TestWithBdReadMemo|TestDoctorRoutedToForks|TestV2RoutedToNamespaceCheck|TestHoldLabelConventionsCheck)'
      go test -count=1 -v ./internal/doctor -run '^TestDoctorBeforeFixPrecedesFixAndVerify$'
      go test -count=1 -v ./internal/beads -run '^(TestCachingStoreWritesDoNotPostponeTheFirstReconcile|TestCachingStoreNextReconcileDelayUsesFreshnessWatchdog|TestMergeOracleFieldCoverage)$'




      go test -count=1 -p "$NIX_BUILD_CORES" ./cmd/gc \
        -run 'Hook|BdTimeoutKills|MailCheck|NudgeDrain|Claim|Demand|ScaleCheck|NamedSession|WorkQuery|RunTarget|GoPredicate|SlotSuffix|TierThree|ControlRow|Agreement|Routed|Topology|Latch|LoadMemo|MeasuredCommands|MemoNeverBegins|EditThenReadBack|ImportInstallIsSeen|BuiltinRefreshThatWrites|RigAddIsSeen|SupervisorLoadsAsUpstream' \
        -skip '^(TestMaterializeProviderOverlays_SkipsMergeableCodexHook|TestPrepareTemplateResolution_LaterOverlayLayerOverridesManagedHook)$'
      runHook postCheck
    '';
    meta.mainProgram = "gc";
  };

  src = gc.src;

  # The Go the build uses, for the routine's checkout.
  inherit go;
}
