The Mayor reads a person’s charter and strategy entry through the templates
in the packs the city imports. This check renders the Mayor’s prompt as a
start would, using `gc --city <city> prime --strict mayor`. It discards the
rendered prompt and reports file names and template names alone.
Run `gc doctor` after changing a pack; `weforge-own-pack check --city <city>`
runs this check alone. Neither command starts the Mayor.

Exit 0 means the prompt rendered whole. Exit 2 means a template could not
parse, the prompt could not render, or the check could not finish. Gas City can
exit successfully after a template failure, so the check reads its diagnostics
as well as its exit status. It also fails when the render gives no prompt, as
for a suspended city or Mayor: resume it and run the check again.

A fragment appended to the Mayor's prompt, by `append_fragments` or its like,
that is missing or fails to render is left out by Gas City. The check names it
and fails.

The check renders as `gc prime` does outside a session. A start sets `.WorkDir`
and `.Branch`, so what depends on one is not checked. It renders the Mayor's
prompt alone: the liaison's and the hands' prompts render a person's templates
too.

A template that does not parse drops its definitions. The charter or entry
can disappear with no sign in the Mayor’s prompt. The check names the file’s
base name. Correct the template syntax in that file and run the check again.

A render failure gives the Mayor its prompt file’s unrendered text at its
next start. The check names the prompt file and the templates Gas City was
executing. Check their calls and referenced template names, correct the failing
definition, and run the check again.

The check withholds the diagnostic’s source text and the rendered prompt. Where
`gc prime` fails with nothing the check can name, it says so and gives the
command that shows why. An import whose directory is absent stops the city’s
configuration from loading; Gas City’s `expanded-config-load` check reports it.
Correct the import’s path in `pack.toml` or restore the directory, then run
`gc doctor` again. Paths are resolved relative to the importing pack; use an
absolute path for a pack kept elsewhere.
