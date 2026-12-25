# The packet builder

Run an act with `gc weforge-method packet <act>` or `weforge-packet <act>`.
The program cuts the packet a design starts from: it scans the repositories
the city names in `packets.toml`, selects what the design needs to read,
checks every file against the privacy rules, and writes the packet and its
manifest. It reads each file from the commit it pinned, so only committed text
enters a packet. It keeps its ledger of packets under the `dir` that
`packets.toml` names. Every act takes `--city <path>`, which defaults to
`GC_CITY`, and `--config <path>`, which names a `packets.toml` other than the
city's own. The program reads that file before any act runs, so a bad file
stops every act with exit status `2`.

## Acts

- `packet scan --question <file> --kind <kind> --dest <repo> [--slug <slug>] [--repo <name-or-path>]... [--rename <token>]... [--symbol <token>]... [--allow-private <repo>]... [--active-working <name>] [--out <scan.json>]`
  scans the repositories and writes `scan.json`.
- `packet deps --repo <name-or-path>... [--dest <repo>] [--allow-private <repo>]... <pattern>...`
  searches for the readers of each pattern in other repositories.
- `packet build --question <file> --kind <kind> --dest <repo> [--slug <slug>] [--repo <name-or-path>]... [--rename <token>]... [--symbol <token>]... [--allow-private <repo>]... [--active-working <name>] [--decisions <file>] [--provider <name>] [--no-model] [--out <dir>]`
  scans, selects and assembles a packet in one act.
- `packet assemble --plan <selection.json> --scan <scan.json> --question <file> --dest <repo> [--decisions <file>] [--allow-private <repo>]... [--active-working <name>] [--out <dir>]`
  assembles a packet from a selection someone else made.
Use one of `design-change`, `schema-and-rules`, `rename-or-cutover` or
`formulation` for `<kind>`. `--dest` names the repository where the design's
output lands. A repository is named by its name in `packets.toml` or by its
path, and a repository `packets.toml` does not classify is denied. A repository
the cut may not read is not searched for readers of a renamed name.

A design's kind carries the derivation method, the skill
`weforge-method.derivation`, whole, as this build of the program ships it.

## What a cut never reads

No cut reads a file under a `never_include` path of `packets.toml`, the
liaison's notebook or the liaison's store, whichever checkout of the repository
it reads from. Write each as it is: an absolute path with no `..` and no
symbolic link in it, a link in a working tree among them. A repository's `path`
is the root of one of its checkouts, written the same way, and git records each
of its worktrees by such a path too. Otherwise the cut is refused with exit
status `3`, and the message names the line to change.

## The size of a packet

A packet is one file, held to an estimated 200,000 tokens, what the app that
reads it takes; four bytes of ASCII count as a token and every other character
as one. A file is carried once, however many slices name it. Over the size, the rules, the enforcing code and the direct hits
are taken first, then the rest, each group by the plan's rank and order; a cut
with `--no-model` takes the rules, the files the question names, the enforcing
code, the reading lists and the readers. A file that does not fit is named under `### Left out` in the
packet and in the manifest's `left_out`, and the summary's `warnings:` line says
how much is left out. A packet over its size before any file is refused with
exit status `3`.

## A selection the program cannot use

A glob of a selection reads `*`, `**`, `?` and `{a,b,c}`. A pattern the program
cannot read, with a brace left open or a character class, is left aside: the
summary's `warnings:` line names it, and the rest of the selection is used. One
that spells a path the privacy rules refuse refuses the cut all the same. Where
a cut fails after the selector has answered, its reply is kept in
`refused-replies/` beside the ledger, readable by its owner alone, and the error
says where.

## Names on a public destination

On a public destination, the name of every repository `packets.toml` does not
mark public reads `[private repository]` in everything the program writes: the
brief, the operator's and standing decisions, the commit chronology, each
file's reason, the selector's notes and patterns, and the summary. It does not
matter who brought the name in. A name is matched as a word, whatever its
case, by the repository's name in `packets.toml` and by its directory's. A
slug that names one is refused with exit status `3`, and so is a cut in which
a name would still be written. The public files a packet carries, and their
paths, are as they are in their repositories.

## What build prints

`build` prints a short summary and nothing of the packet's body:

```text
packet: <packet-id>
path: <path of the packet>
manifest: <path of the manifest>
files: <count> (est. <tokens> tokens, <bytes> bytes)
repos: <name>@<commit>, ...
selector: <model> (verified: <model>, via <provider>)
warnings: <none or the warnings>
```

The selector's model reads `unverified` where another model ran than the one
asked for. An id with `[1m]` and the same id without it are one model.

## Exit status

`0` means the act finished. `1` means the act or one of its calls failed. `2`
means the arguments or a configuration file are invalid. `3` means a rule
refused the act. Errors go to standard error.
