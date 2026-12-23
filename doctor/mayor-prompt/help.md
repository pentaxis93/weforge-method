The Mayor reads a person’s charter and strategy entry through the templates
in the packs the city imports. This check renders the Mayor’s prompt as a
start would, using `gc --city <city> prime --strict mayor`. It discards the
rendered prompt and reports file names, template names and import bindings.
Run `gc doctor` after changing a pack; `weforge-own-pack check --city <city>`
runs this check alone. Neither command starts the Mayor.

Exit 0 means the prompt rendered whole. Exit 1 warns that an owner’s pack
and a factory pack define the same template name. Exit 2 means a template
could not parse, the prompt could not render, or the check could not finish.
Gas City can exit successfully after a template failure, so the check reads
its diagnostics as well as its exit status. It also fails when the render gives
no prompt, as for a suspended city or Mayor: resume it and run the check again.

A fragment appended to the Mayor's prompt, by `append_fragments` or its like,
that is missing or fails to render is left out by Gas City. The check names it
and fails.

The check renders as `gc prime` does outside a session. `.WorkDir` and
`.Branch` are set by a start, so what depends on one is not checked. As a
reminder, the check warns of a person's template that names either in an
action, giving the binding, the file and the value; it does not see one reached
another way, as by `index`. It renders the Mayor's prompt alone: the liaison's and
the hands' prompts render a person's templates too.

A template that does not parse drops its definitions. The charter or entry
can disappear with no sign in the Mayor’s prompt. The check names the file’s
base name and every binding whose template directories contain it. Correct
the template syntax in that file and run the check again.

A render failure gives the Mayor its prompt file’s unrendered text at its
next start. The check names the prompt file, the templates Gas City was
executing and the bindings that define them. Check their calls and referenced
template names, correct the failing definition, and run the check again. The
check withholds the diagnostic’s source text and the rendered prompt.

For a shared-name warning, the binding that sorts last replaces the other’s
text. Rename the owner’s definition and its callers unless that replacement
is intended. The four extension slots, `mayor-charter`, `strategy-tool`,
`city-facts` and `weforge-methodology`, are deliberate shared names and do
not warn. A warning reports the collision; it does not judge the instructions
in a person’s pack.

A pack is the factory’s when the city imports it from a source under the
city’s `factory/` directory. When no pack is, or when a pack is imported from
a remote source, which the check does not open, a passing check adds a line
saying that shared names were not compared, and with what. A template that
does not parse in a pack the check does not open is reported without a
binding.

An import whose directory is absent stops the city’s configuration from
loading before this check can run. Gas City’s `expanded-config-load` check
reports it. Correct the import’s path in `pack.toml` or restore the directory,
then run `gc doctor` again. Paths are resolved relative to the importing
pack; use an absolute path for a pack kept elsewhere. A failed strict prime
call is reported by its first diagnostic line and path, with any template
source tail withheld.
