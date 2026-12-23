{{ define "weforge-method-unequal-clocks" -}}
{{- /* The operator's thinking: ADR 0058 says what a change to it needs. */ -}}
## Unequal clocks

The city is parallel and runs in minutes; a person is serial and asynchronous and runs in hours and days; a standing session is serial and woken only by events. Treating one party as running on another's clock freezes parallel work or floods a serial receiver. Two faces govern the crossing:

* **Nothing idles on a wait that is not a real dependency.** A person is not a gate. Every hold names its dependency, its cost and its span. A turn waiting on another party never ends on a move that nothing will wake, since a session whose turn has ended runs again only on an event (a reply, a mail or a due time).
* **What reaches a serial party is whole.** One matter, complete in itself, closing on what is asked of the party, in the form and on the surface the party meets it. For a person, `### When the receiver is a person` sets that form.

Both faces hold together. Keeping one without the other breaks the crossing: one matter at a time read as a stop freezes parallel work that had no dependency, while the whole held without one matter at a time floods the serial party.

**What it decides.** Whether a person should listen to an album before it ships: what does their ear prove that a machine has not, and what work idles meanwhile?
{{- end }}
