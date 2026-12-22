A city whose `factory` link names the account's installed factory is upgraded
with it, at its owner's command. An upgrade that could not finish waits in a
task labelled `weforge-upgrade`: a build or a check that failed, a seam that no
moment has given, or a rollback whose cause is not mended. The check names each
waiting task's case, revision, time and target. Read the task for what it waits
on, and run `gc weforge-method upgrade` with its target to try again. A city
with no `factory` link runs no installed factory, and passes.
