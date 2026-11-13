The city's capacity table names the models its routes may use. This check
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

The Mayor updates `capacity.toml` when choosing a newer identifier and proves
the resulting route before using it. Run Codex to refresh its cached list.
This check reads the facts and changes no table, route or meter state. See
`docs/superpowers/specs/2026-11-12-city-capacity-design.md`, “Models stay
current”, for the rule and the route proof procedure.
