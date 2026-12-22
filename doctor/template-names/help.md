A slot that nothing fills renders nothing, so a misspelt name drops what it
holds with no sign: a `city-fact` where the Mayor's prompt calls `city-facts`
leaves the Mayor without the city's facts. This check names each template that
the city's `template-fragments/`, or those of a pack the city imports beside
the factory's, defines and nothing calls. Correct the name to the one the
prompt calls, or remove the definition.

A template is called by a prompt or fragment of the installed factory
(`template "<name>"` or `templateFirst . "<name>"`), by a prompt of the city or
of your own packs, by `append_fragments`, `inject_fragments` or
`global_fragments` in their configuration, or by a template that is itself
called.

An import from a repository is not read, and the check names it as
`not read:`. A city with no `factory` link has no installed prompt to compare
with; the `factory-remainder` check warns of the link.
`weforge-settings template-names --city <city>` prints the same lines.
