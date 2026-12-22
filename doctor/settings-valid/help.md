The city's settings file, `weforge.toml` at its root, is read by the pack's
programs. An unknown table or key, a value of the wrong type, a
`proposal_deadline` under 24 hours or a file that does not parse makes the
whole file invalid: no autonomy setting in it is on, and no integration is read
from it. The check names each error; correct those lines. The factory's
example, `factory/weforge.example.toml`, shows every table and key. No file is
a valid city with every setting absent.
