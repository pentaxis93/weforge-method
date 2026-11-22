# Gas City (gc) pinned to the release WeForge tested for the gascity-pilot
# change, 1.5.1, with a series of patches: the operator's machines run that
# build and no other, and Gas City is not in nixpkgs. 1.5.1 lets a worker claim
# a drain item's workflow root, and closing it ends the item; #7497 (upstream
# commit 2f9b10d5c22e61354b374acbe44ade592d525dfc) keeps expanded latches out
# of worker claims and demand, and no release carries it; and 1.5.1 loads the
# whole config at each place that needs it, so one command loads it many times,
# and the load memo serves a command's later loads from its first. No release
# carries the memo either. 1.5.1's hook also makes a load of its own, a mail
# check and a nudge drain each resolve their session by a ladder of scans, and
# a timed-out hook leaves its clients running and no record, so the hook patch
# removes the load, resolves the session once, ends the hook's clients and
# records the timeout. No release carries it. So gc is built from the release's
# source with the patches of ./gascity-series.txt applied, in the order it
# lists them, each as ./gascity-<name>.patch, in the release's own form:
# Go 1.26.10, CGO_ENABLED=0 and so static, and the release's ldflags.
# The build returns to a release's own, fetched by URL and SHA-256, only once
# every patch in the series has retired: the first release that carries all of
# them. The routine ./gascity-series.sh applies the series to a checkout of the
# tag, runs Gas City's suite there and regenerates the patch files.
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
  # The patches, one name a line, in the order they apply.
  series = lib.filter (name: name != "") (
    map lib.strings.trim (lib.splitString "\n" (builtins.readFile ./gascity-series.txt))
  );
  release = "1.5.1";

  # The release was built with Go 1.26.10, which its go.mod requires.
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
    # gc version reports this: the release, and the series' names joined by
    # dots, which stay one semver build metadata.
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
    # The release's ldflags, with the tag's commit and commit time in place of
    # the release's commit and build time. buildGoModule adds -trimpath and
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
    # The two skipped tests match the selection by name and resolve a provider
    # through /bin/echo.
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
