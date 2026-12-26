# 45. Start Wheel entries from the sealing and Field Notes close

Date: 2026-12-17

## Status

Proposed

The convention is proposed in weforge-commons
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, issue
`47b66747b277eee71bff4d0af973a2cbf304b80d`).

## Context

The operator decided on 17 December 2026 that their sealing itself starts
a Wheel entry. An extra request to carry it could be missed. They also
decided that the public Field Notes must be closed by their word, with
"none" a valid close, so each entry goes up complete. The wear and the
rest of the entry must still be finished.

A separate handoff would recreate the step that went missing. An event
on the archive alone would miss a close recorded after arrival. The city
already sweeps for standing conditions that have no Gas City event, and
its hand already carries the site's entry routine.

## Decision

An opted-in sweep reads complete sealing archives in the inward exchange.
It matches the package's face slug to exactly one working at the circle
checkout's pushed main ref. It reads the working's metadata and the Git
tree entries of its public Field Notes and close. A close contains the
Git blob ID of the public Field Notes or the line `none` when the section
is absent. The circle records it on the operator's word. An edit changes
the blob and requires a fresh close.

With the wear and Field Notes closed, the sweep creates or resumes one
charge per casting and starts the site's hand. It puts the charge on its
bead before assigning and starting it. Its mail to the liaison when
a close is missing names what is still due. An ambiguous sealing goes
to the Mayor. The sweep writes nothing to the exchange or the working
record.

The Wheel's entry routine takes the named archive, checks the complete
entry, and verifies the closes in a fresh sparse intake just before
publication. The routine reports missing material and the live address
to the liaison. Retirement is made only after the liaison confirms the
circle is closed.

## Consequences

The city enables the sweep after the Wheel's entry routine and craft
are available on main. Existing manual entry hands finish first. The
first sealing after deployment supplies the live check: with Field
Notes open it yields a reminder, and the operator's recorded close
leads to a single entry hand without a carry request.

## Amended 2026-12-24: a song that answers a face

A song made later for a closed face is a working of its own: its metadata
holds `answers`, the face's name, and no `face`. It has no face, so nothing
is sealed, and a sweep that waits for an archive never starts its entry. Its
design, escapewheel.org's
`docs/superpowers/specs/2026-12-23-answering-song-design.md`, has the close
of its Field Notes be the word to publish.

So on every sweep, with an archive in the exchange or none, the case reads
the same ref for such workings. One that is not published, with its wear and
Field Notes closed, gets the same charge and hand under its casting, with no
archive named. Closed notes with an open wear are told to the liaison. Before
the notes close nothing is due, and a closed charge ends the matter. The
entry it would already have is looked for at `entries/<number>-<directory>`,
the directory made from the song's title as the Wheel's craft makes one from
a face's name. Dropping diacritics takes Unicode decomposition, so the
programs depend on `unicode-normalization`; a table of accented letters kept
here would miss those nobody thought of. A face's name keeps the conversion
the sealing's kit applies to it, since that names the package matched.

A bead the Mayor has made by hand for such an entry, under the labels the
sweep gives one, is found, and no second hand starts.

## Amended 2026-12-24: the Wheel's folders lose their numbers

The Wheel's workings and entries move from folders led by a number, such as
`3-prana-2` and `entries/3-tide-basin`, to the same names without it, both
repositories within minutes. The case reads a name without its leading number,
so it finds a working, its published entry and the bead of its charge in either
form, and a run during the move starts nothing twice. A casting is known by its
folder's name without the number: its bead's label and its hand take that name,
and a bead labelled before the move keeps its own.

## Amended 2026-12-25: the sealing ends the wear

The operator decided on 25 December 2026 that the sealing of a face itself ends
its wear. Their reason: the sealing already starts the entry, so a second step
adds nothing. So a sealing starts its hand once the working's Field Notes are
closed, with `wear_closed` recorded or not. A working that answers a face has no
sealing and still needs both closes.

Until the notes close, the liaison is told the day of the sealing, from the
archive's name, and whether a draft waits for the operator's yes or no text is
on record. They pass the day to the session that writes the notes, which cannot
see the archive. That session's work can exist and not yet be on main, so the
sweep does not say that nothing was written.

The record's forms do not change. For a working with a face, `none` now records
that the notes held no finding, written on no word of the operator's. For a
working that answers, it is still their word.
