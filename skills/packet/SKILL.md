---
name: packet
description: Use when cutting a packet for a design or a formulation that goes to a session outside the city's host, and when the design or its review shows that a packet left something out.
---

# Packets

A packet is one plain-text file that a session outside the city's host reads in
place of the repositories, which it cannot open. You cut it by hand. A session
on the host reads the repositories itself and gets none.

The liaison cuts the packets of the daily circle's formulations, and a
feature's brainstorm hand those of feature designs
(`weforge-method.design-desk`). Where your conversation is not for the files,
as the liaison's is not, give the cut to a subagent with this skill.

## What the reader must have

- the question, as a brief, and the operator's decisions on it, each with its
  date and reason;
- for a design, the file of `weforge-method.derivation`, whole, and the sources
  its part 1 names;
- for a formulation, what the craft's own reading list names, read where the
  list lives;
- the operator's standing decisions, every comment of the city's record and no
  digest, since a later one adds to or withdraws an earlier one.

Give each file whole, from a commit and never from the working tree, under its
repository, path, and commit:

```sh
git -C "$repo" show "$commit:$path"
```

The app takes about 200,000 tokens, roughly four bytes of English each. All of
the above but the sources always goes in, and of a design's sources the rules,
the code that enforces them, and what the question names. Where the rest does
not fit, list in the packet each file you left out; where even these do not,
narrow the question or have the design derived in the city.

## Before it leaves

What is sent cannot be recalled. See for yourself that an outsider may read all
of it, by *What may go where* in `weforge-method.derivation`: the files, your
own words, and every list.

- **A public destination** is one whose output lands in public text, as every
  design's does. Take files only from repositories you have seen to be public
  on their forge. A private repository is named nowhere: not in a list of files
  or repositories, a note of what was left out, a pattern you searched, a
  history, or a standing decision. Write `[private repository]` for the name,
  and `[store-id]` for a store ID. Then search the whole packet for the name
  and the directory name of every repository of the city's and the host's that
  you have not seen to be public:

  ```sh
  grep -niF -e <name> -e <name> <packet>
  ```

  Only a match in a public file's own text stays. Of what may not go, readers
  of a name the design changes among it, say only that it exists and what it
  bears on, and have the review look there.
- **A private destination** is a formulation that lands in a private
  repository. Give of a private repository only where the operator has put it
  within the app's reach, and then only what the craft's reading list names and
  its circle may read: no other working's private notes, and none of the
  repository's instructions or programs.
- **Never, for any destination:** the operator's reference libraries, the
  liaison's notebook or store, or a secret (`.env`, `.env.*`, `*.key`,
  `*.pem`, `*_rsa`, `/run/secrets`, any token). Such a place is one in every
  checkout of its repository. A path that looks clear can lead there by a
  committed link, so list the commit's links and follow each to its end:

  ```sh
  git -C "$repo" ls-tree -r "$commit" | grep '^120000'
  git -C "$repo" show "$commit:$link"
  ```

  Where one ends in a place never read, or you cannot tell where it ends,
  neither the link nor what it leads to goes in, under any path.

## After the review

Where the design or its review shows that the packet left out something this
skill did not lead you to, file it with the Mayor, naming what was missing. A
formulation has no spec to show it, so ask the operator in one line what its
session asked for.
