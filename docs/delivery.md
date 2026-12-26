# Delivering WeForge Method

WeForge Method is delivered as the factory: one Nix profile of an account,
`~/.local/state/nix/profiles/weforge-factory`, holding Gas City, `bd`, Dolt, the
harnesses, their tools, the packs, the programs and the city template at one
revision of this repository. A merge to `main` is delivered to an account when
its installed factory is at a revision that holds it, and only its owner's
command moves it. WeForge's own city takes the pack and the programs
[another way](#a-pinned-city).

## A pinned city

WeForge's city runs the pack
pinned through `packs.lock`, and its programs as Babbie, the machine it runs on,
has them installed by the procedure below. The city's own `pin` order moves the
pin once the installed programs are the head's, and `weforge-pin --check` says
which is behind. A merge is delivered there when pentaxis93-nix-config's
`weforge-method` input names it, Babbie has been rebuilt from it, and the pin
has moved to a commit compatible with the installed build.

Babbie's system takes the [programs](#programs) from this repository's flake
package `weforge-method`. The pack's orders, commands and gate call them by name
on `PATH`, so a pack commit and an installed build must agree on the programs'
contracts.

A city pinned through `packs.lock`, as the weforge city is, runs `weforge-pin` from an order of its own files; the
pack ships no such order. `weforge-pin` moves the city's pin to the head of the
default branch once the installed programs are the head's. It reads the
installed build from `/run/current-system/sw/bin/weforge-forge --version`,
Babbie's system profile, and never from a `PATH` that an order's override sets.
The programs are the head's when nothing differs between the installed commit
and the head under `src/`, `Cargo.toml`, `Cargo.lock`, `flake.nix`,
`flake.lock`, `nix/`, `rust-toolchain.toml`, and the two skill files the packet
program compiles in, `skills/derivation/SKILL.md` and
`skills/packet/selection-rules.md`: the constant `PROGRAM_PATHS` in
`src/pin.rs`. A build that prints no commit differs.

### Procedure

Delivery follows the merge, as ship's final step. Run each command from the
checkout it names.

1. A commit whose pack ships no `pin` order is delivered to Babbie only once
   the city's own `pin` order has been seen to run and the operator's
   configuration that Babbie is built from names the package `weforge-method`.
   In pentaxis93-nix-config, edit the `rev` of the `weforge-method` input to
   the merged commit and update the lock:

       nix flake lock --update-input weforge-method

   Commit and deliver that change as the repository's own procedure directs.
2. In weforge-infra, edit the `rev` of the `pentaxis93-nix-config` input to
   the commit from step 1 and update the pin:

       bin/nix flake lock --update-input pentaxis93-nix-config

   Check the result with `tests/run --check guest-babbie`, outside a reading
   under [Readings, deploys and lane changes](#readings-deploys-and-lane-changes)
   below. Commit and deliver it as weforge-infra's own procedure directs, and
   run the full `tests/run` on the merged commit. Then deploy that commit to
   `.#metal-1`, of which Babbie is a guest, from Babbie, following that
   section's checks before and after.

   A deploy that leaves Babbie running is the city's to run, from Babbie. One
   that restarts Babbie stops the city's sessions with it, and takes one of two
   routes, told apart by who controls its moment.

   Where the city controls it, it takes the restart deploy, since plain
   `bin/deploy` refuses a restart inside the guest: `bin/deploy --restart`,
   which Babbie's next boot confirms or the host rolls back ("The restart
   deploy" in weforge-infra's `docs/operations.md`). The Mayor runs it at a
   seam of the builds under way, letting those publish first, and holds no
   ready change back for a batch. It suspends the `benchmark` order and
   confirms the reading's lock free, as the section below says, then mails the
   liaison with `--notify` and waits for it to set down its item. Then, from
   weforge-infra's checkout at the merged commit, it starts this command as a
   systemd user unit so that ending the session's control group does not end
   the command:

       mkdir -p /var/mnt/scratch/restart-deploy
       systemd-run --user --unit=weforge-restart-deploy-<UTC> \
         --working-directory="$PWD" \
         --setenv=PATH="$PATH" --setenv=GC_CITY=<city> \
         --setenv=TMUX_TMPDIR --setenv=GC_HOME --setenv=XDG_STATE_HOME \
         --setenv=SSH_AUTH_SOCK \
         --property=StandardOutput=append:/var/mnt/scratch/restart-deploy/<UTC>.log \
         --property=StandardError=inherit \
         flock /var/mnt/scratch/heavy-run.lock sh -c '
           set -e
           note() { logger -t weforge-restart-deploy "$1 $(date -u +%Y-%m-%dT%H:%M:%SZ)"; }
           late() { [ "$(date -u +%s)" -le "$d" ] || { note "late: $1, no deploy"; exit 1; }; }
           on_exit() {
             s=$?
             [ $s -eq 0 ] || {
               gc --city "$GC_CITY" mail send mayor --notify --from controller \
                 -s "restart deploy failed ($s)" \
                 -m "Read /var/mnt/scratch/restart-deploy/<UTC>.log and journalctl -t weforge-restart-deploy." || true
               exit $s
             }
           }
           trap on_exit EXIT
           s=0; c=$(git rev-parse HEAD); bin/deploy --restart --prepare --skip-checks .#metal-1 || s=$?
           if [ $s -eq 4 ]; then note "plain: the guest keeps running"; bin/deploy --skip-checks .#metal-1; exit; fi
           [ $s -eq 0 ] || { note "refused: $s"; exit $s; }
           d=$(($(date -u +%s) + 300)); t=$(date -u -d @$d +%H:%M:%S)
           note "prepared: the notice names $t UTC"
           gc --city "$GC_CITY" mail send --all --notify --from mayor \
               -s "restart at $t UTC: Babbie" \
               -m "Babbie restarts at $t UTC: finish your step and write your note"
           late broadcast; note "broadcast: $t"
           weforge-benchmark watch --city "$GC_CITY" --planned-restart <minutes>
           late mark; note mark
           w=$((d - $(date -u +%s))); [ $w -eq 0 ] || sleep $w
           timeout --kill-after=10 60 gc --city "$GC_CITY" mail archive --all-recipients \
               --from mayor --subject-prefix "restart at $t UTC:" --limit 1000 ||
               note "the notice was not archived"
           [ "$(git rev-parse HEAD)" = "$c" ] || { note "moved: the checkout left $c, no deploy"; exit 1; }
           note activation
           bin/deploy --restart --skip-checks .#metal-1 || { s=$?; note "failed: $s"; exit $s; }
         '

   `<city>` is the city's path, `<UTC>` the time of the start, and `<minutes>`
   covers the notice's five, the deploy, the restart, the confirmation window
   and the settle period. Transient units do not inherit every variable from the
   launching shell, so the command passes `PATH`, `GC_CITY`, and any set
   `GC_HOME`, `XDG_STATE_HOME` or `SSH_AUTH_SOCK`. It passes `TMUX_TMPDIR` too,
   without which `gc` finds no session and the notice wakes no one. It leaves
   `--collect` off so a failed unit stays failed beside the mail its exit trap
   sends the Mayor. The command holds the heavy-run lock throughout, and
   prepares the candidate before anyone is told: the check of protected paths,
   the guard and the build. Where Babbie keeps running, it runs the plain
   deploy and nothing else. Where the preparation is refused or fails, it gives
   no notice. Otherwise it broadcasts the time five minutes on, opens the
   planned-restart mark, and at that time archives the notice's unread copies
   and activates the candidate it prepared. A broadcast or a mark that returns
   after that time deploys nothing, and so does a checkout that has moved since
   the preparation, whose new commit no one has checked or prepared.

   A restart may still be coming after the `activation` note, or after a
   `failed:` one that followed it, since a connection lost at the launch leaves
   the host's activation running. While the marker,
   `~/.local/state/weforge/restart-deploy/pending.json`, stands and its
   `confirm_by` is ahead, the Mayor neither calls the restart off, resumes the
   order nor runs the command again.

   Where Babbie does not restart, after the plain deploy, a refusal, a late
   broadcast or mark, a step that failed or a command that did not start, the
   Mayor reads the log, `journalctl -t weforge-restart-deploy` and
   `journalctl --user -u weforge-restart-deploy-<UTC>`, resumes the
   `benchmark` order at once and tells the liaison why. After the plain deploy
   it runs [Babbie's verification](#babbies-readings-and-programs). Otherwise
   it calls off a notice that went out, by a broadcast as its prompt says
   (where the time it named has passed, it archives the notice's unread copies
   first), puts right what a refusal's `to proceed:` names and runs the command
   again. A refusal that says to deploy from a workstation is met as below.

   After a restart, each step is the Mayor's, in its new session, in this order:

   1. Read what the command did before the restart, `journalctl -t
      weforge-restart-deploy` (`prepared`, `broadcast`, `mark`, `activation`),
      and what the boots after it found, `journalctl --user -t
      weforge-restart-confirm`: `confirmed:`, or `rolled back:`, `unhealthy:`,
      `expired:` or `host:`. A deploy not confirmed is recorded as it happened,
      and the Mayor finds why before running it again. Where the journal says
      the notice was not archived, archive it now, by the time the `prepared:`
      line names, with the command its prompt gives.
   2. Run [Babbie's verification](#babbies-readings-and-programs) below.
   3. Resume the `benchmark` order as the section below says, once
      `weforge-pin --check --city <city>` prints `level:`.
   4. Run the seed's check where the deploy changed the seed, and start
      Gazette's day where the deploy cut it, both as weforge-infra's
      `docs/operations.md` gives them.
   5. Close the deploy's task on the confirmation's record.

   The restart deploy's check refuses a change to a protected path, which
   weforge-infra's `docs/operations.md` lists, whether or not Babbie restarts.
   One that leaves Babbie running still deploys by plain `bin/deploy` from
   Babbie, which refuses where Babbie would restart. One that restarts Babbie
   runs from Oreb or Mani by the operator's hand, as does any deploy whose
   refusal says so, and recovery, as weforge-infra's `docs/recovery.md` says;
   no session logs into those machines. Either way, the city's later restart
   deploys are refused too until a deploy from a workstation has advanced the
   check's base past the change, which it says as `base: <commit>`;
   `base not advanced:` leaves them refused. The Mayor names that dependency in
   its wait.

   The operator's route is for a protected change, for a deploy while Babbie is
   unavailable, for any deploy whose refusal says so, and for recovery. It runs
   on Oreb or Mani by the operator's hand and on their authority, which reaching
   those machines gives no session. The Mayor escalates it as a proposal that waits, with one act
   for the operator to run on the workstation from weforge-infra. Nobody asks
   the liaison first, since the act runs at a time nobody knows.

   The command below is the notice and the switch, in the order native-watch's
   Decision 25 sets, and the feature's one-shot act supplies its preflight
   before the notice and its second check before the switch, by the rules for
   an act in weforge-commons' ADR 0053. Before the notice the act checks, by
   the deploy path's own guards, the cleared canonical commit, the target, the
   scheduled jobs' recorded run windows, the benchmark's reading lock and the
   heavy-run lock (`/var/mnt/scratch/heavy-run.lock`). It prints what it will
   interrupt, every open hand by its alias first and then the other affected
   sessions, with no charge's text and nothing about who is there. It reads the
   same preconditions again after the five minutes, before it switches. A
   scheduled job that cannot be held at run time makes the act refuse while it
   would cross that job, naming the next safe opening from the job's recorded
   schedule. Where the act, when run, cannot establish a clear interval, it
   refuses and names what it waits on. Where no act can be written to clear
   such a conflict when it starts, the proposal names what stands still and
   carries that cause. A failure names the first step that failed, the target
   and commit, what reached activation and when to try again. A city that
   cannot be read leaves the outcome open until it can be. Whoever writes such
   an act is charged with these instructions and that record.

   The command runs as one, so that nothing waits on the operator's hand between
   the broadcast and the deploy. It sends the broadcast to every running session,
   from Babbie, naming the time five minutes on by Babbie's clock, so that a
   hand finishes its step and writes its note before the restart; Babbie fixes
   that time as it sends, so the notice is five minutes however long the ssh
   takes, and gives it back to the command as the deadline. It then opens the
   planned-restart mark on Babbie, whose window therefore opens five minutes
   before the restart, with minutes that cover those five, the deploy and the
   restart, and at the time the broadcast named it archives the notice's unread
   copies, which tell no one anything from then on and would stand as mail no
   session will take, and deploys. An archive that fails, or that ssh or the
   store holds up for more than about a minute and a half, does not stop the
   deploy; `gc weforge-method lost` then lists the copies left. If the broadcast
   or the mark came back after that time, it stops and deploys nothing, since the
   hands were told a time that has passed, and the act is run again. It runs
   detached, so that Babbie's restart does not end it. Nothing is carried back
   from its log, `deploy.log` on the workstation, but the `base` line after a
   protected change: the city reads the result.

       nohup sh -c '
         set -e
         d=$(ssh babbie "
           set -e
           d=\$((\$(date -u +%s) + 300))
           t=\$(date -u -d @\$d +%H:%M:%S)
           gc --city <city> mail send --all --notify --from mayor \
               -s \"restart at \$t UTC: Babbie\" \
               -m \"Babbie restarts at \$t UTC: finish your step and write your note\" >&2
           echo \$d")
         [ $(date -u +%s) -lt $d ] || {
           echo "the broadcast came back after the announced time: no deploy" >&2; exit 1; }
         ssh babbie weforge-benchmark watch --planned-restart <minutes>
         w=$((d - $(date -u +%s)))
         [ $w -ge 0 ] || {
           echo "the mark came back after the announced time: no deploy" >&2; exit 1; }
         [ $w -eq 0 ] || sleep $w
         timeout --kill-after=10 90 ssh -n -o ConnectTimeout=10 -o ServerAliveInterval=10 -o ServerAliveCountMax=3 babbie "
           t=\$(date -u -d @$d +%H:%M:%S) &&
           timeout --kill-after=10 60 gc --city <city> mail archive --all-recipients \
             --from mayor --subject-prefix \"restart at \$t UTC:\" --limit 1000 >&2" ||
           echo "the notice was not archived; the deploy goes on" >&2
         bin/deploy --skip-checks .#metal-1
       ' >deploy.log 2>&1 &

   Once Babbie is back, the Mayor reads its health checks and confirms the
   installed build by [Babbie's verification](#babbies-readings-and-programs)
   below, with the restart deploy's confirmation record where that route ran,
   and resumes the `benchmark` order where it suspended it, as the section
   below says. Where a protected change was deployed, the city cannot read the
   check's new base, so the Mayor asks the operator for the log's `base` line,
   and the wait on that change ends only at `base: <commit>`. "Deploy and roll
   back" in weforge-infra's `docs/operations.md` gives the procedure.
3. The city's pin moves by itself. The city's own `pin` order runs
   `weforge-pin`, which moves the pin in `packs.lock` to the head of the default
   branch once the installed programs are the head's, as the opening section
   defines. Until step 2 has deployed a build whose programs match, the order
   waits: it keeps one open task labelled `weforge-pin` in the city's scope and
   mails the Mayor once. Nothing moves the pin by hand, and nothing names a
   pack whose programs are not installed, so a commit that changes a program's
   contract reaches the city only after step 2. A failed check of the move
   (`gc import install`, `gc lint` or the two `formulas-win` checks, run in a
   scratch copy of the city) leaves the pin where it was and records a task
   labelled `weforge-pin`; fix what the check found in the pack and merge it.
   In a city of the policy's shape the run also moves the routes
   ([ADR 0067](adr/0067-a-move-of-the-pack-leads-the-new-routes-in-ahead-of-it.md)).
   An apply that fails ends the run with exit 1 and `policy: apply failed`; the
   pack has moved on the new routes, and the next run applies again. A move
   that adds an agent may make one command run beside it fail for naming an
   agent the city lacks; run the command again.
   A merge of the move that the forge refuses, and that the run cannot make
   again by itself, records such a task too. The run leaves the proposal as it
   is, and that head alone while the task is open: settle the proposal on the
   forge, then close the task.
   A move that changes a formula, step prompt, check, worker role or a program
   a step or gate runs also opens the route audit described below. The pin is
   moved when
   `weforge-pin --check --city <city>` prints `level:`. An order's override in
   `city.toml` that sets `PATH` runs a program ahead of Babbie's; remove it,
   which `weforge-pin --check` names, since the pin reads the installed build.

### Babbie's readings and programs

[Readings, deploys and lane changes](#readings-deploys-and-lane-changes) holds
for every deploy of this city. Its commands run on Babbie, where the city runs,
even when the deploy itself runs on a workstation, and weforge-infra's VM tests
on metal-1 are heavy work that waits for a reading to end. Run the deploy
detached, as step 2 does.

To verify a delivery, confirm on Babbie that the programs are installed, by the
line under [Verification](#verification) with `weforge-pin` added. Then confirm
the installed build is the merged commit: `weforge-forge --version` prints
`weforge-forge <commit>`, and the commit is the merged commit (`unknown` is a
build that does not know its commit, and the pin treats it as differing). Run it
from `/run/current-system/sw/bin`, the build the pin reads. Then confirm the
city runs the new pack: once the `pin` order has moved the pin, `packs.lock`
names the merged commit or a later head, and the order is listed once in
`gc --city <city> order list`. Run `weforge-pin --check --city <city>`: it prints
`level:` when the pin, the head and the installed programs agree, and names the
one that is behind when they do not.

### Starting Wheel entries

After the Wheel's entry routine and craft are on canonical main,
enable the Wheel case of the city sweep by adding the following to the
existing `wake-sweep` order's environment override. Use absolute paths.

```toml
WEFORGE_WAKE_WHEEL_REPO = "/path/to/the/Wheel/checkout"
WEFORGE_WAKE_WORKINGS_REPO = "/path/to/the/circle/checkout"
```

Use the circle's own checkout, where its pushes update
`refs/remotes/origin/main`. The sweep reads that committed ref. It
runs neither a fetch nor a checkout there. Babbie's inward archive
directory is `/var/lib/device-tasks/sealing/in`. A test city can set
`WEFORGE_WAKE_SEALING_INBOX` to an isolated inbox.

A sealing starts its working's entry once the Field Notes are closed; no
wear close is asked of it, since the sealing ends the wear. Until then the
liaison is told the sealing's day, and whether a draft waits for the
operator's yes or no text is on record.

The case also starts the entry of a working that answers a face, one whose
`working.toml` holds `answers` in place of `face`. It has no sealing: every
sweep reads the pushed record for it, and starts its hand once its wear
close and its Field Notes close are both there. Where the notes are closed
and the wear is not, the liaison is told. After both closes, look for one
`wheel-entry` bead whose charge names the casting and no archive, and its
city hand. Where the Wheel already holds its entry and no bead exists, the
sweep makes neither and tells the Mayor.

Finish any manual entry hands before enabling the case. Check the inward
directory and confirm that each archive still there is unclaimed and due
to start an entry. Resolve any leftover from a manual hand before
enabling. Verify the first sealing after the pin moves. If the Field Notes are
not closed at arrival, the liaison receives the reminder above. Once the close
is on the pushed record, look for one `wheel-entry` bead with a charge for the
exact archive and casting, and its city hand. After a repeat sweep the same
bead and hand hold the work. Live verification and notice remain the entry
hand's steps.

## Install

The [README](../README.md#install-the-factory) gives the steps by hand, from
building `factory` at a revision to making a city. On WeForge's hosting the
flake's `nixosModules.default` declares the machine's city and gives its
account the factory instead; the city is still made in that account, as the
README says. A first install by hand sets the profile:

    factory=$(nix build --no-link --print-out-paths '<the factory's address>?rev=<commit>#factory')
    profile=$HOME/.local/state/nix/profiles/weforge-factory
    mkdir -p "$(dirname "$profile")"
    [ -e "$profile" ] || [ -L "$profile" ] || nix-env --profile "$profile" --set "$factory"

A profile that is already there is left as it is, and moves by the
[upgrade](#upgrade) alone.

What an install places outside the Nix store, and what removes each thing, is
listed in [`factory/manifest.toml`](../factory/manifest.toml), installed as
`share/weforge-factory/manifest.toml`.

## Upgrade

The owner moves an installed factory with one command, run in a city, giving it
the revision:

    gc weforge-method upgrade '<the factory's address>?rev=<commit>'

No order runs it, no file names a target, and nothing in the factory looks for a
newer version. No file in a city changes. The [command's
help](../commands/upgrade/help.md) gives the forms of a revision, the output and
the exit status. A run takes the account's one lock and then:

- **Checks** the target, built from the revision, in a scratch copy of each of
  the account's factory cities, with the target's own programs, before anything
  moves. A build or a check that fails is recorded in a task and mailed to a
  Mayor, and nothing is switched.
- **Audits the route.** A target that changes a formula, a step's prompt, a
  check or a role opens a `route-audit` task in each city.
- **Waits for a seam.** The profile is switched only when no dispatched build is
  in flight in any of the account's factory cities; a build stopped at its
  proposal for the owner's merge does not hold it, nor do a hand's session and
  the Mayor's. Otherwise a task labelled `weforge-upgrade` records that the
  upgrade waits, and the Mayor makes a seam by starting no new build, in the way
  its instructions give, and runs the command again.
- **Switches** the profile and reloads each city softly, so that no session
  restarts for the new configuration. A session reads the new text of the files
  it already had at once, and its new prompt and skills at its next start.
- **Restarts** the supervisor's unit only where Gas City, the unit, or what the
  starter and `gc` hand the supervisor changed, keeping the sessions.

`gc weforge-method upgrade --check` says whether an upgrade waits, and the
doctor's check `weforge-method:upgrade-waits` warns of one.

**Rollback.** `gc weforge-method upgrade --rollback` returns to the generation
before the installed one, under the same seam, and holds the revision it left.
The profile keeps the installed generation and the one before it.

An upgrade trusts the revision it is given: there is no release yet and no
signature to verify, so whoever runs the command chooses the commit.

## Programs

The programs are `weforge-forge`, `weforge-bridge`, `weforge-merged-check`,
`weforge-hand`, `weforge-stop`, `weforge-close`,
`weforge-channel`, `weforge-watchdog`, `weforge-wake`, `weforge-derive`,
`weforge-evidence-check`, `weforge-capacity`, `weforge-pin`,
`weforge-policy`, `weforge-launch`, `weforge-own-pack`, `weforge-wait`,
`weforge-benchmark`, `weforge-city-move`, `weforge-packet`, `weforge-item`,
`weforge-settings`, `weforge-github-token`, `weforge-identity`,
`weforge-github-register`, `weforge-github-send` and `weforge-upgrade`,
built from this repository's flake package `weforge-method`. The installed
factory holds them in its profile's `bin`, all but `weforge-pin`, which only a
city pinned through `packs.lock` runs. The pack's orders, commands and gate
call the programs by name, so a factory installs the two together and they
cannot disagree.

An account's `~/.config/weforge/workspace.toml` ([ADR
0012](adr/0012-an-environment-configures-where-scratch-and-worktrees-go.md))
belongs to its owner or its machine, and delivery does not place it. Its
`scratch` is read by the close's sweep and the wake's doctor run
([ADR 0039](adr/0039-a-closed-change-s-scratch-is-removed-and-a-filling-share-is-told.md)).

An owner's [own pack](../README.md#a-persons-own-pack), imported by a path, needs
no delivery: a change to it reaches the Mayor at its next start.

## A machine that works on GitHub

A machine on which a factory works on GitHub needs `gh`, `openssl` and `curl`,
the minter `weforge-github-token` run by a timer as an account of its own, and
the factory's settings for GitHub in the workers' account. The minter's unit and
its account need `curl` on their path: the calls made with the App's JWT are
`curl`'s. The machine's own configuration
declares them. `weforge-github-register` writes the settings and the key, once,
as the minter's account.

### A machine with a sender

A public project may place a private check of its own before everything its
city writes to its GitHub repository
([the record](adr/0059-what-a-city-writes-to-github-passes-the-project-s-own-check-in-an-account-the-sessions-are-not.md)).
A machine that holds one has, beside the minter, whose account is
`weforge-github`:

- the account `weforge-github-send`, home `/var/lib/weforge-github-send`, mode
  0700, which holds the checks and their lists;
- the file `/etc/weforge/github-send`, one line naming the sender's directory,
  which is not the sessions' token directory;
- in that directory, `token`, the token that writes, which the minter writes and
  the sender reads, and the socket `socket`;
- on the socket, one `weforge-github-send` started for each connection, the
  socket its standard input and output, and the time a check is given in
  `WEFORGE_OUTBOUND_CHECK_TIMEOUT`, 120 seconds where unset;
- in the city's account, a token whose permissions are all to read. Every push,
  deletion and call of the factory's that writes goes to the socket. GitHub still let that token open an
  issue on a public repository outside the installation, which no check read.

The sender pushes and deletes no tag, and refuses one before the check is asked
anything. A session's push goes to it as to any git repository, one ref a push
and at most the 2 GiB GitHub takes, and is at GitHub before the session is told
that it was taken.

**Placing a check.** The hand that deploys the machine places it, through the
deploy's own admin login; no session of a city can. The check is the executable
`checks/<id>/check` under the sender's home, its list beside it, `<id>` the
repository's number, which `gh api repos/<owner>/<name> --jq .id` prints. A
repository without one gets nothing sent. One that is wanted unchecked gets a
check that passes.

**What a check is asked.** It runs as git runs a `pre-receive` hook, with one
mode added, and with `WEFORGE_REPOSITORY` and `WEFORGE_REPOSITORY_ID` set:

- `check push` reads `<old> <new> <ref>` on its standard input, `<new>` forty
  zeros for a deletion, which brings nothing to list. `GIT_DIR` and, where
  something is brought, the object variables are set, and the repository's refs
  are what GitHub held when the push began. `<old>` is what the session said
  the ref holds; where GitHub holds another commit there, nothing is sent. What
  is new is listed by `git rev-list --objects <new> --not --all`: commits, which
  hold the message, the names and addresses of author and committer and any
  further header; trees, which hold every file's and directory's name; and
  files, with their content, of every commit on the way and not the tip's
  alone. `git cat-file --batch` reads each. The path printed beside an object
  is a hint only, since one object may have many names.
- `check text <field>` reads one value of a call on its standard input. Every
  value of every call is asked, `title`, `head`, `base`, `body`, `state`,
  `merge_method` and `sha`.

Exit 0 sends and exit 1 refuses; any other exit, a signal and a check that
outlives its time send nothing. Say the verdict with an explicit `exit`: a
script that ends on a search takes the search's status, which is 0 for a match
and 1 for none, the reverse of the verdict. A search has three outcomes and
each gets its own answer: a match refuses, a clean search with no match
passes, and a search that could not run is a failure. So are a listing or a
read of an object that fails (`set -o pipefail`): never take a search or a
listing that did not succeed for one that found nothing. The check's output
reaches nobody. Keep the list
out of its children's arguments, which every account reads in `/proc`: give a
search its list as a file.

**Standing conditions.** The city's account holds no other credential for
GitHub: no stored `gh` login, no SSH key, no token in an environment. A
protected repository has Actions' own token set to read and no secret in a
workflow.

**The mark.** The first time the minter writes both tokens it leaves
`key/sender-required` in its home. With the mark and without the file it mints
nothing, so that a declaration rolled back stops the factory and does not open
it. To remove a sender, root removes the mark.

**A rename.** Before a repository is renamed, or its name given to another,
stop the sender's socket and see that every running `weforge-github-send@`
instance has ended. The socket stays stopped until the checks stand under the
right numbers.

**The order.** On a machine whose first generation with a minter also holds the
sender, the sender is on, and shown to send nothing, before the App is
registered. A machine whose sessions have held a token that writes goes the
longer way: the sender on; one later run of the minter that writes both
tokens; an hour from that run's end, which is that token's life; no other
credential in the city's account; and only then a protected repository added
to the installation.

## Readings, deploys and lane changes

A reading judges one configuration. Its deploy side names `gc version`'s
first line, the pack's pin and the lane read from the supervisor's environment.
The reading records that side at its start and at its end; if it changed, the
reading is kept, marked not judged. A deploy, a lane change, a move of the
pack's pin and a restart's start-up completion sweep must therefore settle
before the next reading begins.

Before a deploy or a lane change that the city runs, the Mayor suspends the
`benchmark` order so that its trigger cannot start a reading during the change.
In the city's
`city.toml`, set `WEFORGE_BENCHMARK = "off"` in the `[orders.overrides.env]`
table of the `[[orders.overrides]]` entry named `benchmark`. This also turns
off the order's watch and its stop-rule reports until the order is resumed.
Set `GC_CITY` to the city's path, or pass `--city <city>` to each
benchmark command. Confirm that no reading holds the lock
at `<city>/.gc/runtime/packs/weforge-method/benchmark/lock`: a lock naming a
live process means a reading still runs; a stale file alone does not. The lock
and this section's commands are on the machine the city runs on, even when
a deploy is run from another. An ordinary change waits for the reading
to end, so it can judge the configuration it started with.

Once the lock is free, mark the planned restart just before it happens:

    weforge-benchmark watch --planned-restart <minutes>

The window starts when this command runs. Choose enough minutes to cover the
restart, so the watch keeps it out of the supervisor's unexpected-exit count.

A stop rule's action does not wait for a reading. Stop it on the city's machine
with `weforge-benchmark reading --stop`, with the city set as above. The reading
keeps its samples, marked not judged with the note `stopped`, and releases its
lock. Confirm that release before changing the configuration; sending the
signal alone does not mean the reading has finished.

Resume the order by setting `WEFORGE_BENCHMARK = "on"` in that same table
once the supervisor is up, its start-up completion sweep has ended and what
was delivered is seen to be in place. On the release line only a supervisor that
exports events runs that sweep: one whose `supervisor.toml` gives
`[events.export]` an `endpoint`, or cannot be read. Any other has nothing to
wait for. On the `main` line every supervisor runs it. Where it runs, Gas City
writes `completions sweep: reason=startup` to the supervisor's log when the
sweep ends, so look for a line written since the restart; an installed
factory's log is `journalctl --user -u weforge-factory.service`. The proof
depends on how the city takes the pack. In a city pinned through
`packs.lock`, `weforge-pin --check --city <city>` prints `level:`. In a city
of an installed factory, `gc supervisor status` answers, the installed
`share/weforge-factory/release.toml` names the revision last asked for, `gc
weforge-method upgrade --check` exits 0, and `gc weforge-method upgrade` of
that same address prints `level:` and exits 0. The last run also finishes a
restart or a reload that the switch could not, which `--check` does not
report. The wait for the sweep keeps start-up work out of the next reading,
and these checks a pending move. The order's next run then takes the new
side's reading.

The heavy work of a rebase, its suite, build and scratch city, and the virtual
machine checks never run on the machine a reading judges while it runs: their
load would enter the figures. The Mayor schedules that work and chooses the
rebase's day so its deploy does not fall on the week's other readings. Run heavy
work detached and read its log, so it can finish after the launching session
ends.

A deploy that the operator's hand runs suspends nothing while it waits, since
its moment is unknown: a reading may still start, so the act checks the lock and
the recorded windows when it runs, and its planned-restart mark only keeps the
restart out of the watch's count.

## Moving what the factory is built from

A Gas City bump takes the counts before it is delivered. In a scratch city
(`gc init`, which holds no copy of a store) on the new build, with its
supervisor running, make the benchmark's session once and run the counts:

    weforge-benchmark session create --city <scratch city>
    weforge-benchmark counts --city <scratch city> --bead <bead> --hook --ticks 3

`--bead` names the bead `gc bd show` reads: the benchmark's own, which is the
`GC_SESSION_ID` that `weforge-benchmark session env --city <scratch city>`
prints, or any other bead the scratch city holds. `--hook` runs the hook
pair once under the benchmark's session and refuses when that session is not
made or is no longer its own. Compare the lines with the last kept counts. Each
`<what> <n>` is a config load count (`bd-show`, `mail-check`, `nudge-drain`,
`events`) or a bd process count (`hook-mail-check-bd`, `hook-nudge-drain-bd`,
`supervisor-bd`, `supervisor-bd-per-tick`). A count that has risen means the
bump added a config load or a store question, and the bump waits for the cause.
A load count that is `unknown` means the build prints no load line, which only
a `gc` carrying the pack's load patch does, so the build under test is not the
one the counts are kept for. `--ticks 3` watches the supervisor for three of the
city's patrol intervals and counts the bd processes it starts itself, of the
supervisor that runs in the `GC_HOME` the program is given (the scratch city's,
not the live city's beside it; it refuses when a supervisor's environment cannot
be read, so that it cannot be told apart); a bd that
lives less than 100 ms is missed, so the count is a lower bound, and the same
count on each side of the bump is the comparison.

In the same scratch city, repeat the proof of the benchmark's session, since
that identity rests on the reconciler skipping a state it does not know: read
the bead with `bd show <id> --json`, let twenty ticks pass, stop the supervisor
and kill its tmux server, start the supervisor again, let ten ticks pass, and
read the bead again. It is unchanged, `updated_at` included, and open, and no
tmux session or pane has started for it. Each hook's child run under
`weforge-benchmark session env`, with its standard input closed, resolves the
bead. [The proof's record](superpowers/builds/city-performance-plan/benchmark-session.md)
holds the commands and the readings of the run it was written from.

The gascity packs have a pin of their own. Both packs copy files from
gascity-packs, and each pack's `upstream.toml` lists its copies with the commit
they were taken from and the SHA-256 of each upstream file. A copy substitutes
one string, appends one paragraph, or both, as its record says. When the factory's
`gascity-packs` flake input moves to a new commit,
re-read each copy that the two records list against upstream at that commit,
carry upstream's changes into the copy, and rewrite both records' `commit` and
`sha256` values from the locked flake input with `sha256sum`, so that both name
the new commit. After updating the input and its lock, resolve its source with
`nix flake archive --json | jq -r '.inputs["gascity-packs"].path'` and read each
record's `upstream_path` under that directory. Set `GASCITY_PACKS_SRC` to this
path for a local `cargo test --test upstream`; the flake's `programs` check
sets it to the same input automatically. This checks the recorded upstream
digests as well as the copies. The tests remove any recorded appended paragraph
and undo any recorded substitution before checking the upstream digest, so they
pass only on a faithful copy.

A pin bump also re-reads the pack's shadows that are its own text, not recorded
copies: the publish pointers and `build-from-convoy-base/prepare-review.md`.
Read each against upstream's step of the same name at the new commit, and carry
over what upstream changed.

A pin bump that brings upstream's own wake order retires the pack's
`wake-closed` when its replacement arrives, so the city runs one. A pin move
that changes a formula, step prompt, check, worker role or a program a step or
gate runs also opens the route audit described in
[ADR 0024](adr/0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md).
An upgrade opens it in each city's scope, and a pinned city's `pin` order opens
it in that city's.

### The weekly rebase

The city's `gc` is built from the release line. The main line
(`nix/gascity-main/`) is carried beside it, pinned at its base: the city ran
it in the move's stage 1, which failed its gate, and went back to the release
line ([the record](evidence/2026-11-gc-main-lane-readings.md)).
[ADR 0036](adr/0036-the-pack-carries-a-pinned-gas-city-main-line-beside-the-release-line-the-city-runs.md)
records the decision and the [design](superpowers/specs/2026-11-22-gc-main-lane-design.md)
gives the reasons. The main line is rebased when the operator decides to move
the city to main again. Once a week after that move's stage 2 has its judged
reading, the main line moves to main's newest commit, as this section
describes. The Mayor chooses the day, outside a reading, since the suite,
the build and the scratch cities load the machine; start each long command
detached and read its log, as the heavy work in
[Readings, deploys and lane changes](#readings-deploys-and-lane-changes)
requires.

Rebase in this order, each step from the pack's checkout:

1. Read the newest main commit's values with
   `nix/gascity-series.sh base <commit>`, which prints `rev`, `hash`,
   `commitTime`, `commitDate` and `nextPatch` and writes nothing. Write them
   to `nix/gascity-main/base.json`.
2. Unpack the new base and apply the series with
   `nix/gascity-series.sh checkout --line main <dir>`. The routine applies
   each patch with its own `git am` and stops at the first that conflicts,
   leaving `<dir>` with that patch half applied and the later ones not applied.
   Resolve the conflict in `<dir>`, keeping the patch's intent and its tests,
   stage the files and run `git -C <dir> am --continue`. Then apply each
   later entry of `series.txt`, in its order, with
   `git -C <dir> am <absolute path of nix/gascity-main/gascity-<name>.patch>`,
   and resolve any further conflict the same way. A conflict that the patch's
   own intent does not settle refuses the week; never redesign a patch to
   finish the rebase. A patch that upstream has merged is skipped
   (`git -C <dir> am --skip`) and not applied: remove its line from
   `series.txt` and its patch file, and retire its ledger row in
   `docs/upstream/departures.md`. Only when every retained entry is applied
   write the patch files with `nix/gascity-series.sh export --line main <dir>`,
   which refuses a checkout whose commits after `series-base` are not as many
   as the entries of `series.txt`. A patch is never edited by hand.
3. Run `nix/gascity-series.sh base-test --line main <dir>`, which runs the
   suite on main without the series. Each failure it prints that
   `nix/gascity-main/test-baseline.txt` lacks is investigated. Enter it with
   its reason (an environment the routine lacks, a test that fails at random),
   or refuse the week. Check the build's test subset in `nix/gascity.nix`
   against main's tests by name, since upstream renames tests, and keep
   `must-pass.txt` true to them.
4. Run `nix/gascity-series.sh test --line main <dir>`, which runs the suite
   with the series and fails on any failure outside the baseline and on any
   must-pass test that failed.
5. Build `.#gc-unwrapped-main`, which prints
   `<next patch>-main.<commit date>+<series>` as its version.

Prove the build in a scratch city by the proving's weekly form: the checks
that main's reads agree between the lanes, that a write from bd beside the
supervisor shows within a patrol interval, that no `gc` process writes to the
metrics spool, the counts above, the embedded packs' digests, what the pack's
programs parse, what main leaves behind in `GC_HOME` and the city's `.gc`, and
the way back rehearsed with work in flight. These are checks 1, 3 and 8 to 13
of the [design's proving](superpowers/specs/2026-11-22-gc-main-lane-design.md#the-proving).
Run the others as well where the week's diff touches what they test, each
judged on the diff's files.

Deliver the week as any other merge, by [Upgrade](#upgrade), or for the
[pinned city](#a-pinned-city) by its procedure, and under
[Readings, deploys and lane changes](#readings-deploys-and-lane-changes).
The benchmark's triggered reading of the new side is then judged twice: against
the previous side, and against R2, the stage 2 reading kept in `docs/evidence/`
and fixed as the reference. The move's first stage 1 ended without a stage 2,
so there is no R2 yet. Both use the same rule: every timed measure's median
is at most 1.2 times the reference's, and each bd rate is at most 1.2 times
R2's. A week that fails either is turned back by reverting
`nix/gascity-main/` to the week before and delivering the revert the same way.

Three kinds of week are refused, and go to the operator through the liaison
with the proving's findings:

- a week that raises the bd floor in `deps.env`;
- a week that raises the beads library's version in `go.mod`;
- a week whose proving finds a change to the stores' schema.

Each of these touches the stores that the way back reads. A week that changes
only the Go version is delivered as usual, since 1.5.1's closure is kept by its
GC root, unless its proving finds that it changes what the way back reads.

A week that is refused, fails the routine or fails a check leaves the city on
its build. Record it on a bead labelled `gc-main-lane`; where upstream is at
fault, the Mayor files it upstream. Two weeks refused in a row go to the
liaison.

Each week's bead records its cost: the conflicts met, the patches reworked and
the hours spent. The costs are the measure of whether following main is worth
keeping, so three conflicting rebases in a row reopen the fork question, which
goes to the operator through the liaison with those costs, since a fork is the
operator's to decide.

## Renaming a city

`weforge-city-move` stops a city, carries its directories and state to a new
name, and starts it there. It journals each step outside the city so that a
failure can return the work already done. The [identity inventory](upstream/city-identity.md)
explains which addresses it carries or rewrites and which records keep their
history. Use the installed program under the account that owns the city.

Prepare the machine before preparing the move. Where the machine holds the
city's store by path, deploy a generation that supports the store at either
the earlier or the later path, following whichever directory exists. Its
mounts and local backing directory must survive the rename and a boot at
either location; declaring two independent copies is not enough. Update the
host's backup paths and tmpfiles rules for the later city and worktrees paths
as well. Read back that generation and its mounts before proceeding. This
keeps the store available after a restart or a return of the move; the
generation itself moves nothing. Keep its identity as the oldest generation
the machine may boot while the city is at the later path.

Prepare the tracked city rename as one commit, including the configuration
that names the city and its absolute paths. Make that commit available in
the city's checkout, descending from its current HEAD, while leaving the
checkout clean on its default branch at the earlier configuration. The move
applies that commit with `git merge --ff-only` after moving the directories,
so the tracked configuration changes with the runtime state.

In the commands below, replace `<path>` with the city's absolute earlier
path, `<name>` with its new name, `<sha>` with that commit and `<log>` with an
absolute log filename. `<later-path>` is `<path>`'s parent joined with
`<name>`. In the readback commands, `<rig>` is a rig's name, `<scope>` is the
absolute city or rig directory at its later path, and `<prefix>` is that
scope's bead-store prefix. Replace the angle-bracket placeholders before
running the commands, quoting substituted paths where the shell needs it.
Run the preflight first:

```sh
weforge-city-move check --city <path> --to <name> --commit <sha>
```

It prints the proposed moves and rewrites without changing the city. Exit 0
means no refusal was found; exit 2 reports refusals to resolve before starting
the move. Arrange for work in flight to stop and for sessions to leave their
handoff notes, since the move stops those sessions, including its launcher's.

Create the log's parent directory outside the city and its worktrees, and
launch both units below from a directory outside those roots. Use the same
account, `GC_HOME` and `XDG_STATE_HOME` for preflight, both units and later
recovery. If either variable overrides its default, pass it explicitly with
`--setenv=GC_HOME="..."` or `--setenv=XDG_STATE_HOME="..."` to every unit:
transient services do not inherit every variable from the launching shell.
The journal is `${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/city-move.json`
(an absolute state path is required for an override). It stays outside the
moved roots so recovery can find it at either city path. Keep that state
directory outside those roots too.

Arm the recovery unit before starting the move, so stopping the launcher's
session cannot prevent the timer from being created:

```sh
systemd-run --user --unit=city-move-backstop --collect --on-active=30min \
  --setenv=PATH="$PATH" \
  --property=StandardOutput=append:<log> --property=StandardError=inherit \
  weforge-city-move recover
```

This second unit runs thirty minutes later. If the move program died, it
returns the unfinished move without a session's help while the account's
user manager lives. It does nothing when a runner is still alive or the move
is already finished or returned. A machine restart in between removes this
transient timer: whoever starts next reads the log and runs
`weforge-city-move recover` first, with the same state environment. Recovery
that had work to return means the attempted move did not finish.

Start the move in its own transient unit, which outlives the session that
starts it:

```sh
systemd-run --user --unit=city-move --collect --setenv=PATH="$PATH" \
  --property=StandardOutput=append:<log> --property=StandardError=inherit \
  weforge-city-move run --city <path> --to <name> --commit <sha>
```

Launching the unit does not establish that the move succeeded. Read its log
and the journal's lifecycle status: a completed move has status `finished`,
and a completed return has status `returned`. A failure after stopping the
city returns completed steps in reverse and exits 1; if the return itself
fails, its error names the remaining work. Run `recover` to resume an
interrupted return of a failed move rather than moving directories by hand.

After a finished move, read back these results at the later path:

- `gc cities --json` names the city once, under the new name and path, with
  no registration at the earlier address. `gc --city <later-path> status --json`
  reports the supervised city ready.
- `gc --city <later-path> rig list --json` reports the new city/HQ identity
  and the same rigs. The site binding names the new city, and the registry's
  rig `default_city` associations point to its later path.
- `gc --city <later-path> bd list -n 1` answers in the city scope; repeat
  with `--rig <rig>` for every rig. Each scope's `bd -C <scope> backup status
  --json` reports `<later-path>/.dolt-backup/<prefix>`, so backups follow the
  store that moved with the city.
- The rewritten hooks and live working-directory records use the later
  roots. Continued sessions discover their harness state at the new paths,
  and the liaison discovers its carried notebook where one exists. Historical
  event and conversation text keeps its earlier addresses.

For a rollback decided after success, `weforge-city-move back` returns a
finished move using the same journal. Wait for the move unit to exit before
reusing its name. Launch the return outside the affected sessions and moved
roots, with the same account, state environment and external log:

```sh
systemd-run --user --unit=city-move --collect --setenv=PATH="$PATH" \
  --property=StandardOutput=append:<log> --property=StandardError=inherit \
  weforge-city-move back
```

Before stopping a finished city, `back` checks the applied HEAD, tracked
checkout, carried files, rewritten hooks and journaled worktree pointers.
Drift causes exit 1 with the affected path named, leaving the city running at
its later path and the journal `finished`. Hooks the move left unchanged are
left alone, including any later edits. A removed worktree whose Git pointers
are both gone is accepted. Rewritten hooks whose containing directory is also
gone, as after pruning a worktree or reaping an agent, are skipped and never
recreated. A rewritten hook missing from a directory that still exists is
refused as `rollback hook drift`, as is changed hook JSON. Preserve the later
hook changes separately, then restore the hook's post-move JSON from its
`run.hooks[].after` byte array in the journal before retrying. Do not edit the
journal to bypass the check. A worktree created after the move is named in a
refusal; preserve its work and remove or relocate it with Git before retrying.
Resolve other drift deliberately before retrying, preserving changes made
since the move.

Once these checks pass, the return marks the journal `returning`. If the
return fails or is interrupted, either `back` or `recover` resumes it in the
same environment. A recovery backstop that is still pending may resume it too;
the command above arms no new backstop. If the machine restarts during this
return, whoever starts next runs `back` or `recover` before starting city
work. Read the log and journal for status `returned`, then read back the
earlier registration, stores and sessions.
A machine that holds the store by path must not boot a generation declaring
only the earlier path until `back` has completed: that generation cannot
mount a store that is still at the later path.

## Where the pack's formulas win

Gas City resolves a formula name to the highest formula layer that defines it,
and a `../assets/` prompt or check path to the highest layer whose sibling
`assets/` ships the same relative file. A rig's layers are the city's followed
by the rig's own imports, in the sorted order of their binding names, each
with its transitive imports first. Every rig imports `gc`, the gascity roles
pack, which imports the gascity pack, so the gascity pack's formulas sit above
every city pack in a rig: without more, a rig resolves gascity's `publish` and
`do-work`, and both pointers lose to gascity's own prompts. A city therefore
imports the pack into each rig beside `gc`, which puts the pack's formulas
above gascity's there. A `[defaults.rig.imports]` entry alone does not reach a
rig that has an imports table of its own.

A city that works with Superpowers imports the integration pack the same way,
as `weforge-superpowers`. That binding sorts after `superpowers` and
`weforge-method`, so a rig's four layers run `gc`, `superpowers`,
`weforge-method` and `weforge-superpowers`, and the integration pack's formulas
and assets win over Superpowers' and the WeForge pack's where they share a path.
The two packs never ship the same relative asset path.

Nothing upstream documents this order. It was established on 2026-11-05 from
Gas City 1.5.1's source, `internal/config/pack.go` (`ComputeFormulaLayers` and
the rig import loop), `internal/formula/parser.go` (`winningAssetPath`) and
`internal/formula/resolve.go` (`ResolveWithSource`), and from a scratch city
under the same release with the same packs and pins, whose rig resolved
gascity's `publish` and `do-work` until it imported the pack. The check is
`gc formula --rig <rig> show publish --json`, which must name the step
`publish.push` as `Propose the assembled change`; `gc doctor` runs it for every
rig as the pack's check, registered under the city's import binding as
`weforge-method:formulas-win`, and `gc doctor --check weforge-method:formulas-win`
runs it alone. The integration pack's check, registered as
`weforge-superpowers:formulas-win`, reads the compiled Superpowers formulas in
every rig and fails when one that the pack shadows lacks the shadow's check
path. Each pin update of Gas City or of the
gascity packs re-reads that source and reruns the check, since an upstream
change to the order would silently return delivery to upstream's helper.

Contributions prepared for upstream, the two proposals about the publish step and
a rig's layer order among them, are in [docs/upstream](upstream/README.md), with
the order in which the Mayor posts them.

## Verification

In a login shell of the account, confirm that the programs are installed:

    command -v weforge-forge weforge-bridge weforge-merged-check weforge-hand weforge-stop weforge-close weforge-channel weforge-watchdog weforge-wake weforge-derive weforge-evidence-check weforge-capacity weforge-policy weforge-launch weforge-own-pack weforge-wait weforge-benchmark weforge-city-move weforge-packet weforge-item weforge-settings weforge-github-token weforge-identity weforge-github-register weforge-github-send weforge-upgrade

Every name prints a path in the profile's `bin`. The installed factory leaves
`weforge-pin` out: a city pinned through `packs.lock` takes it from the flake's
package `weforge-method`. Then confirm the installed revision. `gc version`
prints Gas City's version and then `weforge-factory <version> <revision>`, and
the revision is the merged commit or a later one (`unknown` is a build that does
not know its commit). `gc supervisor status` answers, and `gc weforge-method
upgrade --check` exits 0 with nothing printed. `gc doctor --check
weforge-method:left-behind` is a check of the city's state: an error while `gc
weforge-method close sweep` would remove something merged work left, and a
warning for what the sweep only lists.

Run `gc weforge-method derive --help` from the city: it must print the
[derive command's help](../commands/derive/help.md). This checks that the pack
exposes the command as well as the factory providing its program.

Run `gc weforge-method capacity --help` from the city: it must print the
[capacity command's help](../commands/capacity/help.md), exposing the card
through the installed pack.

Run `gc weforge-method packet --help` from the city: it must print the
[packet command's help](../commands/packet/help.md), and `weforge-packet
--version` must print the merged commit like the other programs. This checks
that the installed build answers and that the pack exposes the command.

Check the city's orders with `gc --city <city> order list`: `wake-closed`,
`wake-sweep`, `wake-doctor` and `capacity-meter` must each appear once. The
capacity order records provider gauges hourly, with no work gate. The first
run of the event order, `wake-closed`, prints `seeded:` and mails
nothing: it records the current event sequence rather than replaying old
incidents. Later runs read events after that sequence. `wake-sweep` runs every
five minutes for the cases that fire no event, and mails the Mayor one report
of each start of the controller, five minutes after it. `wake-doctor` runs
every 30 minutes and mails the Mayor for each failing check of `gc doctor`
that bears on the watch, and for a `wake-closed` cursor that has stopped
moving; a delivery that leaves one failing reaches the Mayor there.

A bridge run that has gone through every scope exits 0, so gc does not mark it
failed and the supervisor's journal keeps none of its output. Read the run's
outcome from gc instead: the label on the run's bead is `exec` for a run that
went through every scope and `exec-failed` for one that could not run, and
`gc events --type order.skipped` lists each run that declared a failed scope,
with its outcome (`partial` when another scope succeeded, `skipped` when none
did), its reason and each failed scope's cause, with secrets taken out. A run
that declared nothing either found another run holding the lock, or pushed every
scope to its hub and every scope the city names to its forge. Each scope's
`.git/weforge/bridge.json` records what the forge last accepted and how many
runs in a row have failed.

The scopes run side by side. When Dolt has cut a hub's history, the forge
refuses the plain push as `target-moved` and the bridge mirrors the hub under a
lease instead ([ADR 0020](adr/0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md)).
A refusal the bridge cannot resolve fails that scope and mails the Mayor at
once, with what the bridge last published and what the forge holds. Any other
failure mails the Mayor on the third run in a row, with the end of what the
failed command printed. One mail covers the failures until the scope has
succeeded once.

After its push the bridge tidies the scope's Dolt directory: it removes the
`nbs-spool-*` files in `.dolt/tmp` that Dolt's push to a git remote leaves,
rotates `proxy.log` and `server.log` when one is longer than 32 MiB, and prunes
from Dolt's remote caches what nothing has reached for a day. A rotated log's
last 32 MiB is kept as `<log>.1` and the log is emptied in place; the lines
written while it is copied are lost. A spool file younger than ten minutes, or held open or mapped
by a process the bridge can read, is not removed. A line `<scope>: removed
<n> idle spool files` in the run's output says what it did, and a failure to
tidy fails no scope.

Programs that need the city's rigs read them from `city.toml`,
`.gc/site.toml`, the city's `.beads/routes.jsonl` and each rig's
`.beads/metadata.json` ([`rigs`](../src/rigs.rs)) and ask `gc rig list --json`
only for a city whose files do not give them all, such as one with a `[storage]`
binding or a rig whose store prefix the files give two ways.
The capacity card, the wake sweep and the close programs read a store with `bd`
itself, run in the store's directory, where the files name it; `gc bd` checks
every cached pack checkout with git before it runs `bd`, which costs seconds a
call on a loaded machine.

After the city declares the liaison's session, `gc --city <city> session list`
shows `liaison`, and `gc --city <city> mcp list --agent weforge-method.liaison`
names the channel, `weforge-channel`. A city that turns the liaison off sets
`suspended = true` in a patch of the agent, and the session is then absent from
the list.

Where a city names its ping files, the watchdog's first run is the proof of the
channel's configuration. Its
output names its five conditions, and it pings the `city-healthy` check up when
all hold, and down with the reasons when one does not, which reaches the
operator's phone through Healthchecks. The first run also pings
`mayor-escalation` up, and the watchdog keeps it up while no proposal is open.
The account that runs the city must own both files, mode `0400`, and be able to
enter their directory; check with `stat`, and never print a ping file.

To prove that the alert and the recovery both reach the phone, run a drill with
the operator. First they confirm in Healthchecks that the project's integration
also notifies when a check comes back up. From a shell of their own, since a
suspended Mayor cannot wake itself, they run `gc --city <city> session suspend
mayor` and wait for the phone to show `city-healthy` down. The watchdog's first
run that finds the Mayor down only notes it, and the second sends the alert, so
allow two of its intervals and more. Then they run `gc --city <city> session wake
mayor` and wait for the phone to show the check up.

A refusal that comes before the bridge has recorded a publish needs one
replace by hand, run from the scope's checkout:

1. Read what the forge holds: `weforge-forge push-ref refs/dolt/data --lease
   0000000000000000000000000000000000000000` pushes nothing and refuses with
   that commit as `held`.
2. Check that the scope's history keeps what the forge holds. Fetch
   `refs/namespaces/<node>/refs/dolt/data` from the repository's Radicle
   storage into a scratch bare repository's `refs/dolt/data`, clone it with
   `dolt clone git+file://<that repository>`, read its head with `dolt log -n 1`,
   and find that commit in the scope:
   `bd sql --json "SELECT COUNT(*) AS n FROM dolt_log WHERE commit_hash = '<head>'"`
   returns 1.
3. Replace it: `weforge-forge push-ref refs/dolt/data --lease <held>`. The next
   run records what the forge then holds.

If a step fails, inspect what the earlier steps changed on the target before
running anything again.
