# operator-intent: the search for the retired sense

The search of operator-intent's Task 3.5, run by the hand
operator-intent-search on 2026-11-17 at 21:43:10Z. Each repository was fetched
from `rad` first and searched at its main, with its checkout clean and at
`rad/main`. Each hit is read against the spec's "The retired sense"
(`docs/superpowers/specs/2026-11-16-operator-intent-design.md`,
at commit `34ecf013f2b1` in this repository's history).

## The commands

| Repository | Where | Commit | Command |
| --- | --- | --- | --- |
| weforge-method | this repository, at `rad/main` | `6be79da976c93ee39235d00b20cd977a0c7bdd85` | `git grep -n -i -w -E 'words?' -- . ':!docs/superpowers' ':!docs/evidence'` |
| weforge-commons | its checkout, on `main` | `0bea66f82c74f0db280e83b10e532e38c9b8d3d6` | `git grep -n -i -w -E 'words?' -- . ':!docs/superpowers' ':!docs/evidence'` |
| the city | its checkout, on `main`, read-only | `781c4d32017dbbd9bb98e795457645b551438f22` | `git grep -n -i -w -E 'words?' -- . ':!docs/superpowers' ':!docs/evidence'` |

In weforge-method the command ran in a worktree whose `HEAD` was
`rad/main`; the same search of the tree `rad/main` gave the same lines.

## The readings

Each hit below is the command's output line, unchanged, after a tag that
gives its reading:

| Tag | Reading |
| --- | --- |
| `meter` | the capacity card's word for a meter |
| `text` | words as text |
| `file` | a file's word |
| `code` | a code identifier or an argument list |
| `adr` | weforge-commons' ADR 0013 or 0027 |
| `live` | a live use of the retired sense: a finding |

Removing the first seven characters of each line gives the output back.

| Repository | meter | text | file | code | adr | live | Hits |
| --- | --- | --- | --- | --- | --- | --- | --- |
| weforge-method | 14 | 54 | 1 | 82 | 0 | 0 | 151 |
| weforge-commons | 0 | 27 | 2 | 4 | 3 | 1 | 37 |
| the city | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| All | 14 | 81 | 3 | 86 | 3 | 1 | 188 |

## The finding

weforge-commons' ADR 0027, at line 29, says the operator decided the answer
"reversing the count at their own word". That is the operator's say-so
carrying authority, which is the retired sense, in a record that is Accepted
and still holds. It is not the sentence at line 82 that names ADR 0013's uses,
which the change leaves as it stands. It was mailed to the Mayor as soon as it
was read, and the Mayor had the hand make its patch.

The patch is weforge-commons' `0829648`, "Record ADR 0027's capacity decision
as the operator's decision with its reason", head `8b09bb1` on base
`0bea66f`, opened and not merged. It states the decision, which reverses the
operator's decision of 7 November on the count, with its reason in the
record's own words, and drops the two quotations of the operator, which no
rule needed as said. The paragraph holds no other quote of the operator, and
`cargo test` passes. With that patch, line 29's sentence no longer uses the
retired sense, and the search of the patch's head finds in ADR 0027 only the
line, now 83, that names ADR 0013's uses.

Two readings were judged rather than evident:

- weforge-method's `src/wake.rs` line 1253, "the helper's close is the only
  word of it", is read as a file's word: what a record, the helper's close,
  says of a build's end.
- weforge-method's `tests/wake.rs` line 3561, `panic!("unknown word")`, is
  read as the card's word for a meter, which is what the test's `meter`
  helper is given.

## weforge-method

```text
text   agents/liaison/prompt.template.md:41:- You carry the operator's intent to the Mayor by mail, in your own words.
text   agents/liaison/prompt.template.md:168:Mail to the Mayor states the operator's intent in your own words: what must be
text   agents/liaison/prompt.template.md:170:the reason. You say it in your own words for the reason given under
code   commands/capacity/help.md:61:  `projection`, `spare`, `word`, `resets_at`, `as_of`, and `failure`. States are
text   docs/adr/0010-the-superpowers-integration-consults-a-library-skill-when-one-is-installed.md:14:is about or find where it treats a question phrased in other words. Consulting a
text   docs/adr/0015-a-change-s-slug-names-it-in-every-tool.md:20:change has a slug: two or three words in kebab case, chosen when the change is
code   docs/adr/0018-the-weforge-pack-is-founded-at-the-repository-s-root.md:49:`gc weforge-method <words>`; the pilot's migration command is
meter  docs/adr/0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md:134:The sweep also reports room the city leaves unused: a meter whose word on the
meter  docs/adr/0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md:143:readings, which a failed mail then cannot cost. The sweep works the word
meter  docs/adr/0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md:148:own mail covers, and a word flickering at its band's edge pass unmailed. The
meter  docs/adr/0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md:149:mail names the meter and its word, never a figure; the Mayor reads the card.
meter  docs/adr/0026-a-city-s-capacity-is-its-subscriptions-burn-read-by-a-meter-shown-by-a-card-and-steered-by-the-mayor.md:118:reason names the meter and its word, never its figures, because the store is
text   docs/adr/0028-a-person-s-own-pack-is-served-at-named-templates-and-strategy-hooks-and-the-factory-interprets-none-of-it.md:76:pack's, in its own words, and the factory interprets none of it. It names no
text   docs/adr/0029-the-operator-talks-with-a-liaison-which-brings-the-mayor-the-what-and-takes-a-proposal-first.md:39:which a session carries in its own words so that a session that was not in the
text   docs/adr/0029-the-operator-talks-with-a-liaison-which-brings-the-mayor-the-what-and-takes-a-proposal-first.md:101:own words: what must be true, what must not break, what surrounds it and the
text   methodologies/superpowers/README.md:57:  words added after the key. Both also append the parking paragraph below.
text   methodologies/superpowers/README.md:65:  the context path's words and the parking paragraph.
text   methodologies/superpowers/README.md:76:  naming the workflow root, in upstream's words for such a record, as the only
text   methodologies/superpowers/README.md:170:change of one string per formula. The context-path wording, four words in each
code   methodologies/superpowers/assets/workflows/superpowers-code-review/{target}.gap-analysis-review.md:105:or additional positional arguments to `gc bd update`; unquoted words can resolve to
code   methodologies/superpowers/assets/workflows/superpowers-code-review/{target}.process-code-review.md:61:or additional positional arguments to `gc bd update`; unquoted words can resolve to
code   methodologies/superpowers/assets/workflows/superpowers-code-review/{target}.request-code-review.md:92:or additional positional arguments to `gc bd update`; unquoted words can resolve to
code   methodologies/superpowers/assets/workflows/superpowers-task-review/{target}.apply-code-quality-findings.md:20:or additional positional arguments to `gc bd update`; unquoted words can resolve to
code   methodologies/superpowers/template-fragments/gc-role-worker.template.md:61:assignment and close reason. No freeform positional words; `gc bd` treats them
text   nix/gascity-7497.patch:14:  the words upstream's commit changes in it.
code   nix/packs.nix:29:  # shell command words point to the same interpreter the gc wrapper supplies.
text   skills/PROVENANCE.md:33:its attribution and expresses their ideas in its own words:
text   skills/README.md:97:A request that asks only for findings, in words or with `assess`, gets an
text   skills/documentation/SKILL.md:39:explain the important relationships in your own words. Return to the sources
text   skills/documentation/SKILL.md:177:Prefer specific verbs and familiar words; retain precise technical terms where
text   skills/handover/SKILL.md:22:  brainstorm. The handover quotes the operator only where the words are
text   skills/leave-note/SKILL.md:33:- The operator's intent goes in a mail to the Mayor, in your own words.
text   skills/notebook/SKILL.md:83:Run this block. It prints one word:
text   skills/notebook/SKILL.md:297:written. Write what the operator told you in your own words, and quote them only by
text   skills/notebook/SKILL.md:306:| Told | The operator said it | What they said, in your words, and when | `(told YYYY-MM-DD)` |
text   skills/notebook/SKILL.md:445:are what the block searches for, in every file and every object, so name the words as
text   skills/radicle/SKILL.md:209:An issue that a change answers carries the change's slug, two or three words
code   src/bin/test_double.rs:160:    let at = |words: [&str; 2]| args.windows(2).position(|pair| pair == words);
text   src/bridge.rs:1157:    // A root ends at a word boundary, or at a non-boundary when it ends in a
text   src/bridge.rs:1158:    // character that is not part of a word. The text after it stays unconsumed,
text   src/bridge.rs:1498:        // A root that ends in a character outside a word still ends at the path's end.
code   src/capacity/burn.rs:36:    pub word: Option<String>,
code   src/capacity/burn.rs:139:        word: None,
code   src/capacity/burn.rs:208:        row.word = Some("gated".into());
code   src/capacity/burn.rs:214:        row.word = is_longest.then(|| "early".into());
code   src/capacity/burn.rs:247:    row.word = if projection > 100 {
code   src/capacity/burn.rs:319:        assert_eq!(row.word.as_deref(), Some("on pace"));
code   src/capacity/burn.rs:383:        assert_eq!(row.word, None);
code   src/capacity/burn.rs:426:        assert_eq!(row.word.as_deref(), Some("early"));
code   src/capacity/burn.rs:434:        for (projection, word) in [
code   src/capacity/burn.rs:443:            assert_eq!(row.word.as_deref(), Some(word));
code   src/capacity/burn.rs:455:        assert_eq!(result[0].word.as_deref(), Some("ahead"));
code   src/capacity/burn.rs:466:        assert_eq!(row.word.as_deref(), Some("gated"));
code   src/capacity/burn.rs:473:        for (percent, word) in [(49, None), (51, Some("over"))] {
code   src/capacity/burn.rs:483:            assert_eq!(result[1].word.as_deref(), word);
code   src/capacity/burn.rs:494:        assert_eq!(result[1].word, None);
code   src/capacity/burn.rs:509:        assert_eq!(result[0].word, None);
code   src/capacity/burn.rs:510:        assert_eq!(result[1].word.as_deref(), Some("ahead"));
code   src/capacity/card.rs:200:                    "word": row.word,
code   src/capacity/card.rs:333:        if let Some(word) = &row.word {
code   src/capacity/card.rs:334:            result.push_str(&format!("   {word:<7}"));
code   src/capacity/routes.rs:350:    let words: Vec<_> = command
code   src/capacity/routes.rs:354:    let pinned = words.iter().enumerate().find_map(|(i, w)| {
code   src/capacity/routes.rs:356:            words.get(i + 1).copied()
text   src/channel/carrier.rs:6://! error, log line or message carries it, or `curl`'s own words.
text   src/channel/carrier.rs:63:    /// Why, in this program's words, when `curl` did not get to answer.
text   src/channel/carrier.rs:107:    /// It holds more than one word, or something that is not text.
text   src/channel/carrier.rs:160:/// Failures use our own words: curl's output may contain the credential.
text   src/channel/carrier.rs:291:            // curl's own words can name the host; only its status is kept, and
text   src/channel/carrier.rs:292:            // our own words when it never got to run.
text   src/channel/liaison.rs:74:/// What a failed mail says: the way it failed, never its words.
code   src/close/sweep.rs:1190:    let has = |word: &str| argv.iter().any(|arg| arg == word);
text   src/evidence.rs:1://! Read-only evidence gate: no word naming an ID of any city scope may remain,
text   src/move_parts.rs:139:/// says so as a JSON object with a `code`; its words are not matched.
text   src/process.rs:237:        // Its output is the program's own words, which the caller may not want.
code   src/wake.rs:197:    fn words(self) -> &'static str {
code   src/wake.rs:393:                    let words = case.words();
code   src/wake.rs:396:                    let subject = format!("{}: a hand {words}", slug.as_deref().unwrap_or("wake"));
code   src/wake.rs:398:                        "Hand {alias} {words}.\nRead gc --city {} session peek {alias}.",
meter  src/wake.rs:582:    /// running, no close or crash is due. The word is the card's, worked from
meter  src/wake.rs:586:    /// the next part's sling, which the merge's own mail covers, and a word
code   src/wake.rs:662:            .filter(|row| row.word.as_deref() == Some("behind"))
code   src/wake.rs:767:            let words = format!("You have {count} unread mail. Read it with gc mail inbox.");
code   src/wake.rs:769:            self.mail_gc(&["session", "nudge", name, &words])?;
file   src/wake.rs:1253:/// only word of it.
text   src/watchdog.rs:574:/// Whether a failure's words say that the run's time was spent.
text   src/watchdog.rs:840:/// failure the step and why, in words that hold neither the body nor what `gc`
text   template-fragments/weforge-method-mayor.template.md:99:decision, recorded on the bead in your words, and then with `--discard`. No
meter  template-fragments/weforge-method-mayor.template.md:171:write to the store for a hold or a swap names a meter and its word and never
meter  template-fragments/weforge-method-mayor.template.md:231:  rig and the case, or for room the meter and its word, never a store ID. Read the rest in the rig's scope or with
meter  template-fragments/weforge-method-mayor.template.md:333:The card is given again in a reply when a line's stage, a meter's word or a
text   template-fragments/weforge-method-operator-intent.template.md:12:reason. Carry it in your own words, so that a session that was not in the
text   template-fragments/weforge-method-operator-intent.template.md:25:Quote the operator only where the words are themselves the constraint: a name, a
code   tests/capacity_card.rs:289:        "word",
code   tests/capacity_card.rs:300:    assert_eq!(burn["word"], "ahead");
code   tests/capacity_card.rs:414:            for key in ["gone", "projection", "spare", "word"] {
text   tests/channel_send.rs:141:        format!("http://hc.example/ping/{SECRET} trailing words"),
code   tests/channel_store.rs:374:fn words(parts: &[&str]) -> Vec<String> {
code   tests/channel_store.rs:422:        [words(&[
code   tests/channel_store.rs:453:        [words(&[
code   tests/channel_store.rs:485:            words(&[
code   tests/channel_store.rs:494:            words(&[
code   tests/channel_store.rs:522:            words(&[
code   tests/channel_store.rs:533:            words(&[
code   tests/channel_store.rs:545:            words(&["comments", "wf-1", "--json"]),
code   tests/channel_store.rs:546:            words(&[
code   tests/close_sweep.rs:1049:    let words = |list: &[&str]| list.iter().map(|word| word.to_string()).collect::<Vec<_>>();
code   tests/close_sweep.rs:1054:            words(&["bd", "db-proxy-child", "--root"]),
code   tests/close_sweep.rs:1062:            words(&["dolt", "sql-server", "--config"]),
code   tests/close_sweep.rs:1070:            words(&["dolt", "sql-server", "--config"]),
code   tests/close_sweep.rs:1077:        words(&["gc", "__gc-managed-dolt-scope-watchdog"])
code   tests/close_sweep.rs:1085:            words(&["dolt", "sql-server", "--config"]),
code   tests/derive.rs:307:                    .any(|word| word == "update" || word == "create")
text   tests/double.rs:157:    // A name that is no session is refused with gc's own words.
meter  tests/fragment.rs:122:        "its word and never its figures",
meter  tests/fragment.rs:177:        "a meter's word",
text   tests/fragment.rs:416:        "Work that will never merge is discarded on your decision, recorded on the bead in your words, and then with `--discard`.",
meter  tests/fragment.rs:831:        r#"The card is given again in a reply when a line's stage, a meter's word or a route has changed, and whenever the operator asks. It is not on every reply. After the card comes a position header: the arc, the lines in flight, their phases, what runs, what waits on whom, and the open proposals first. Each close of a proposal that you made since the last briefing is named in it, with its reason."#,
text   tests/liaison.rs:265:        &["the reason", "own words", "quoting rule"],
code   tests/liaison.rs:346:    let words = Regex::new(
code   tests/liaison.rs:350:    assert_eq!(words.find(&text).map(|m| m.as_str()), None);
text   tests/move_parts.rs:209:    /// refuses `--readonly` with `code`, in the proxied backend's words, and
text   tests/move_parts.rs:746:    // Catches listing plainly after any failure, or telling the refusal by its words.
text   tests/notebook.rs:295:                "---\nkind: operator\n---\n\nThey keep {} free. Their code word is {}.\n",
text   tests/notebook.rs:303:                "---\nkind: operator\n---\n\nThey keep {} free, mornings too. Their code word is {}.\n",
text   tests/operator_intent.rs:51:        "in your own words, so that a session that was not in the conversation can act on it",
text   tests/operator_intent.rs:62:        "Quote the operator only where the words are themselves the constraint",
text   tests/operator_intent.rs:152:        "Carry it in your own words",
code   tests/pin.rs:523:                        let words = if ["bd", "mail", "import"].contains(&argv[2]) {
code   tests/pin.rs:528:                        format!("gc {place} {}", argv[2..2 + words].join(" "))
code   tests/skills.rs:218:    let words = |name: &str| -> Vec<String> { name.split('-').map(str::to_string).collect() };
code   tests/skills.rs:225:    for word in words(commands[0]) {
code   tests/skills.rs:227:            !words(commands[1]).contains(&word),
code   tests/skills.rs:228:            "{word} is in both command names"
code   tests/skills.rs:238:            !words(HANDOVER).iter().any(|w| words(command).contains(w)),
code   tests/skills.rs:239:            "handover must share no word with {command}"
code   tests/superpowers_pack.rs:223:    for word in ["build-from-convoy-base", "code-review", "finisher"] {
code   tests/superpowers_pack.rs:224:        assert!(description.contains(word), "the description lacks {word}");
code   tests/superpowers_pack.rs:457:    for (path, words) in [
code   tests/superpowers_pack.rs:477:            text.contains(words),
code   tests/superpowers_pack.rs:558:        for words in [
code   tests/superpowers_pack.rs:562:            assert!(text.contains(&words), "{path} lacks {words}");
code   tests/superpowers_pack.rs:577:    for words in [
code   tests/superpowers_pack.rs:583:        assert!(text.contains(words), "{path} lacks {words}");
text   tests/upstream.rs:270:    // The body's last description word loses a letter.
code   tests/wake.rs:1999:            let words = match case {
code   tests/wake.rs:2039:                format!("loop-in-city: a hand {words}")
code   tests/wake.rs:2042:                "Hand loop-in-city-hand {words}.\nRead gc --city {} session peek loop-in-city-hand.",
code   tests/wake.rs:3557:    fn meter(&mut self, word: &str, at: &str) {
code   tests/wake.rs:3558:        let percent = match word {
meter  tests/wake.rs:3561:            _ => panic!("unknown word"),
```

## weforge-commons

```text
text   CONTRIBUTING.md:504:at in Git, in Radicle and in any record that refers to it: two or three words
code   checks/src/lib.rs:42:static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z]+").unwrap());
code   checks/src/lib.rs:244:    WORD.find(&lines.join("\n"))
text   checks/tests/readme.rs:60:/// The first word of the Status section of the record a Decisions row links; or the message
code   checks/tests/records.rs:118:        let word = status
code   checks/tests/records.rs:122:            !word.is_empty(),
text   docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md:175:and the word private as the history they are. The name in their titles and
text   docs/adr/0007-weforge-s-work-is-planned-in-its-issues.md:50:A change has a short name, two or three words in kebab case chosen when its
text   docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md:14:a short name: two or three words in kebab case that are its branch name, the
text   docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md:36:  that the name has one word for it, the slug.
text   docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md:64:words in kebab case pairing the change's subject with its point, as
text   docs/adr/0012-weforge-s-work-is-planned-in-its-beads.md:22:hashes, patch IDs and dependencies drawn in words, kept current by hand.
adr    docs/adr/0013-weforge-s-work-runs-on-its-beads.md:101:| P1 | In a focus slot; at most two changes | The session that fills the slot, at the operator's word |
adr    docs/adr/0013-weforge-s-work-runs-on-its-beads.md:108:whether a slot is open is the operator's word, not a count of P1 epics.
text   docs/adr/0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md:69:from every member's current documents. Historical records keep their words.
file   docs/adr/0021-a-project-s-config-toml-names-its-forge-in-forge-and-its-hub-in-hub.md:48:  already makes it the repository's word about itself. The factory reads it
file   docs/adr/0021-a-project-s-config-toml-names-its-forge-in-forge-and-its-hub-in-hub.md:110:No setting in a session's environment overrules the project's word. The
live   docs/adr/0027-a-city-s-capacity-is-its-subscriptions-burn-and-priority-orders-the-queue.md:29:change `city-capacity`, reversing the count at their own word: it "was only
adr    docs/adr/0027-a-city-s-capacity-is-its-subscriptions-burn-and-priority-orders-the-queue.md:82:word no longer hold; this record's table replaces them.
text   docs/adr/0028-the-operator-s-conversation-with-the-factory-is-the-liaison-s-and-the-mayor-s-proposals-reach-the-operator-through-it.md:53:words. The operator may still talk with the Mayor, and no rule forbids it.
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:13:in the word they use for the unit of work.
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:20:The word spread from the records into CONTRIBUTING, the WeForge pack's
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:23:The term is narrower than the word. In plain speech any edit is a change,
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:27:stage of a change, and the word could not carry the question: "A change can
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:32:- *Keep the word, define it more strictly, and file the rename for a later
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:36:- *A word made for the purpose.* The operator: "It's a very specific
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:38:- *An epic,* the store's word for the record. The store types a part and an
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:39:  arc as epics too, so the word would name three layers at once.
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:41:The industry has a word for the unit from the development side. The branch
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:53:Every text a session or an adopter acts on uses the word: CONTRIBUTING, each
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:58:Accepted records, and past specs, plans and evidence, keep the words they
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:59:were written with. The ordinary word keeps its ordinary use: a change to a
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:67:this record and not yet built writes its texts with the new word.
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:70:so that a reader who meets the old word in a title finds what it means.
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:74:word for a unit of work is one of its types. That type is not used for a
text   docs/adr/0029-the-unit-of-work-is-a-feature.md:81:feature too. That is the industry's own habit with the word, and the reason
text   docs/adr/0030-a-feature-has-three-phases-and-ends-at-the-merge-and-a-deploy-is-its-own-work.md:55:and the factory a release holds has no word for a deploy.
```

## The city

The command printed nothing: every tracked file in which "word" or "words"
occurs is under `docs/superpowers` or `docs/evidence`.
