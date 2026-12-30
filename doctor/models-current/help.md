Use this check while the legacy model fragment is in force. In a city using
the generated model lines, `gc weforge-method models refresh --check` checks
the current table and the refresh order reports new catalogue entries.

The city's legacy capacity table names the models its routes may use. This check
compares each family's model with Claude's model list and Codex's visible
cached models, then checks every agent's and provider's resolved model default
against the table. A newer Claude model is the family's latest by creation
time; a newer Codex model has a higher numeric version. Codex's list comes
from `CODEX_HOME/models_cache.json`, or `HOME/.codex/models_cache.json`, and a
list fetched more than fourteen days ago produces a stale warning.

The first line counts newer models, unknown resolved models, stale lists and
unreadable inputs. Details follow; `level` means no findings. Exit 0 means
level, 1 means a warning, and 2 means nothing could be read or the city/table
input is invalid. A failed input does not prevent the other reads. Raw
provider responses and child errors are withheld; failures name a safe kind.

The rule is to run each family's newest model. To take a newer release, the
Mayor updates that model's ID in `capacity.toml`, keeping `[1m]` where the ID
has it, and runs `gc weforge-method policy apply`. A release keeps its line's
proofs, so no `route prove` is run; `gc weforge-method route --help` says what a
line is and how a route is proved.

Run Codex to refresh its cached list. This check reads the facts and changes no
table, route, or meter state. The `wake-doctor` order reads the same two model
lists and tells the Mayor of a newer release, so it need not wait for someone to
run this check.
