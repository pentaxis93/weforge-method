The city's policy lets each session run a model and an effort, and the audit
compares what ran with what it let through. This check runs the audit over the
last day (`weforge-policy audit --since 1d`) and warns with its findings. It
reads the same sessions and the same harness records the audit reads, and it
changes and mails nothing: the city's `policy-audit` order mails the Mayor.

The first line is the audit's count, `audit: <n> findings, <n> person, <n>
unread`; each finding follows on a line that begins `finding:`. A person's
change (`person:`) and a session whose record is not found (`unread:`) are not
findings and do not warn. Exit 0 means no findings, 1 a warning, and 2 that the
audit itself failed, with its output after the first line.

In a city whose `capacity.toml` is of today's shape, which has no policy, the
audit says so, the first line is that sentence, and the check is level. A finding that keeps coming back is
a seam in the pack or a reason to change the table; `gc weforge-method policy
audit` in the help of `policy` says what each finding means.
