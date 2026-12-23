# The packet builder

Run an act with `gc weforge-method packet <act>` or `weforge-packet <act>`.
The program cuts the packet a design starts from: it scans the repositories
the city names in `packets.toml`, selects what the design needs to read,
checks every file against the privacy rules, and writes the packet and its
manifest. It keeps its ledger of packets and misses under the `dir` that
`packets.toml` names. Every act takes `--city <path>`, which defaults to
`GC_CITY`, and `--config <path>`, which names a `packets.toml` other than the
city's own. The program reads that file before any act runs, so a bad file
stops every act with exit status `2`.

## Acts

- `packet scan --question <file|-> --kind <kind> --dest <repo> [--slug <slug>] [--repo <name-or-path>]... [--rename <token>]... [--symbol <token>]... [--allow-private <repo>]... [--active-working <name>] [--out <scan.json>]`
  scans the repositories and writes `scan.json`.
- `packet deps --repo <name-or-path>... [--dest <repo>] [--allow-private <repo>]... <pattern>...`
  searches for the readers of each pattern in other repositories.
- `packet build --question <file|-> --kind <kind> --dest <repo> [--slug <slug>] [--repo <name-or-path>]... [--rename <token>]... [--symbol <token>]... [--allow-private <repo>]... [--active-working <name>] [--decisions <file>] [--provider <name>] [--no-model] [--strict-clean] [--strict-model] [--max-file-bytes <n>] [--max-tokens <n>] [--out <dir>]`
  scans, selects and assembles a packet in one act.
- `packet assemble --plan <selection.json> --scan <scan.json> --question <file|-> --dest <repo> [--decisions <file>] [--allow-private <repo>]... [--active-working <name>] [--strict-clean] [--max-file-bytes <n>] [--max-tokens <n>] [--out <dir>]`
  assembles a packet from a selection someone else made.
- `packet audit <packet-id> --spec <file>`
  checks a finished spec against the packet it came from.
- `packet miss add <packet-id> --kind <recall|precision> --source <source> --material <material> --item <path-or-name> --cause <step>... [--note <text>]`
  records something the packet left out or carried for nothing.
- `packet miss close <miss-id> --disposition <fixed|wontfix> [--fix-commit <sha>] [--fix-repo <name>] [--verified-rerun <packet-id> | --verified-test <test-name>] [--reason <text>]`
  closes a miss once its fix is verified.
- `packet miss list [--open] [--packet <packet-id>]` lists the misses.
- `packet stats [--since <duration>] [--kind <kind>] [--json]` counts the
  packets and their misses.

Use one of `design-change`, `schema-and-rules`, `rename-or-cutover` or
`formulation` for `<kind>`. `--dest` names the repository where the design's
output lands. A repository is named by its name in `packets.toml` or by its
path, and a repository `packets.toml` does not classify is denied.

## The size of a packet

A packet is held to what the app that reads it takes: an estimated 200,000
tokens for the whole of it, in at most ten files. `--max-tokens <n>` holds it
to a smaller size, for a reader with a smaller window; a larger one is refused
with exit status `2`. With no tokenizer at hand, the estimate counts four bytes
of ASCII as a token and every other character as one.

A packet over its size carries what fits. There a file that more than one slice
names is carried once, under the slice the order below reaches first. The rules, the enforcing code and the
direct hits are taken first; within each, in the plan's order: by rank, then
what the plan chose before what the program restored. A cut with `--no-model`
takes the rules, the files the question names, the enforcing code, the reading
lists and the readers in that order. A file that does not fit is named under
`### Left out` in the packet and in the manifest's `left_out`, the next one is
tried, and the summary's `warnings:` line says how much is left out and names
the largest sources. A packet over its size with no file at all, from its
brief, method and standing decisions, is refused with exit status `3`. So is a
`--max-file-bytes` that would cut more than ten files, with exit status `2`.

## A selection the program cannot use

A glob of a selection reads `*`, `**`, `?` and `{a,b,c}`. A pattern the program
cannot read, with a brace left open or a character class, is left aside: the
summary's `warnings:` line and the manifest's `unreadable` name it, and the
rest of the selection is used. One that spells a path the privacy rules refuse
refuses the cut all the same. Where a cut fails after the selector has
answered, its reply is kept in `refused-replies/` beside the ledger, readable
by its owner alone, and the error says where.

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
boundary: <whether readers outside the cut's reach were found>
warnings: <none or the warnings>
```

The selector's model reads `unverified` where another model ran than the one
asked for. An id with `[1m]` and the same id without it are one model.

## Exit status

`0` means the act finished. `1` means the act or one of its calls failed. `2`
means the arguments or a configuration file are invalid. `3` means a rule
refused the act. Errors go to standard error.
