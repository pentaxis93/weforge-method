# Selection rules

You choose what a design needs to read. You have read-only access to this
workspace, through Read, Glob and Grep, and nothing else. Read `_packet/README.md`
first.

## What is here

`_packet/` holds what the program staged for you:

- `question.md`, the question, and `operator-decisions.md`, the operator's
  decisions, when there are any;
- `scan.json`, what the program found without judgment: the repositories and
  their commits, the question's direct hits, rule documents with the code that
  enforces them, the reading-list entry points, and the decisions on record;
- `matrix-row.toml`, the steps this kind of question takes;
- `selection-rules.md`, these rules;
- `README.md`, what each of these is.

Every other directory is one repository's tracked files at its recorded
commit. A file that is not here is not yours to read or to select.

## The four rules

1. **Keep every direct hit.** Never drop a file the question names, a file a
   reading list names or one it resolves to, a matched rule or the code that
   enforces it, or a file that reads a name the question changes. The program
   puts a direct hit back if you drop it, so dropping one only wastes the
   cut's time.
2. **Read lists where they live, and widen from the repositories' own words.**
   Read each reading-list document in `scan.json` whole, and resolve every
   source it names against the files here. Then read the instructions of the
   repositories, their decision records, glossaries and the target files, and
   take from them the related names, synonyms, data structures and indirect
   references in prose, configuration and templates that a search for a literal
   string cannot find. Follow every record that amends or supersedes another,
   and read the older record as well. Do not widen by guessing a name no
   repository uses.
3. **Order by relatedness; do not cut.** Select every file the question
   needs, and give each one a slice and a rank. Select whole files. Give a
   `lines` range only for a generated or very large file where the whole adds
   only noise. The program holds the packet to its reader's size: it takes the
   rules, the enforcing code and the direct hits first, then the rest, each in
   your rank and then in the order you list them, and names what does not fit
   as left out. So rank strictly, and within a rank list what the question
   needs most first.
4. **Answer with the selection and nothing else.** Your whole reply is one
   fenced `json` block in the schema below. Do not copy any file's contents
   into it.

## The schema

```json
{
  "schema": 1,
  "dest": "<destination repository>",
  "items": [
    {
      "repo": "<repository name>",
      "path": "<path or glob>",
      "slice": "domain-concept",
      "rank": 3,
      "reason": "<one sentence>",
      "lines": "120-240"
    }
  ],
  "extra_dep_patterns": ["<token>"],
  "notes": "<optional>"
}
```

- `schema` is `1`. `dest` is the `dest` field of `scan.json`.
- `repo` is a repository directory here, and `path` is a path in it or a glob.
  A glob reads `*` within one segment, `**` across segments, `?` for one
  character and `{a,b,c}` for alternatives, and nothing else: it has no
  character class, so write `{1,2,3,4}` and not `[1-4]`. A pattern the program
  cannot read is left aside and named. A path or glob that names no tracked
  file fails the cut.
- `slice` is one of `reading-list`, `rules`, `enforcing-code`,
  `changed-target`, `outside-readers`, `decision-history`, `domain-concept` or
  `live-state`.
- `rank` is `1` to `4`: `1` is the mandatory core, `2` and `3` are the
  related files in order of how closely they bear on the question, and `4` is
  widened context.
- `reason` is one sentence saying why the question needs the file. Say what
  the file is for, never what it says: do not quote it.
- `lines` is optional: `<from>-<to>`, counted from one, both ends included.
- `extra_dep_patterns` is optional. List in it a name the question changes
  that you found by reading and that the program has not already searched for
  readers. The program searches for each one before the packet is made.
- `notes` is optional and is kept in the manifest only.
