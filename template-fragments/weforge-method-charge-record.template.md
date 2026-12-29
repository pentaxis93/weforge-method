{{ define "weforge-method-charge-record" -}}
The charge's record is a comment on the bead the work belongs to. It tells a
hand what it is charged with and whether it works alone. It has this form:

```text
Charge for <alias>
Works: alone | with a person
Charge: at <path> | below | with the person
```

The first line is fixed, so that a reader finds the record among the notes a
bead collects; `<alias>` is the alias of the hand that is charged.

The second line says who drives, in one of two fixed phrases: `Works: alone`
means the hand carries the charge out by itself, and `Works: with a person`
means a person works in the hand with it.

The third line says where the charge is, in one of three phrases.
`Charge: at <path>` names a file on the city's host. `Charge: below` means the
charge's text follows, from the next line to the comment's end.
`Charge: with the person` means the charge is held where public text cannot
point, and the person who works in the hand brings it.

The comment holds nothing private. A store can be published with its whole history.

The newest comment that opens with `Charge for` and the hand's own alias
governs. A hand that finds no such comment, or one it cannot read by this form,
does not guess: it says so in one line and waits.
{{- end }}
