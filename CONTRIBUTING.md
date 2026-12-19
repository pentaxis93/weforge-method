# Contributing to WeForge Method

We keep our code, issues, patches, and reviews on
[Radicle](https://weforge.build/nodes/seed.weforge.build/rad:z2LuffJQq988nTwt4xePkdaD8kpYE),
a peer-to-peer Git forge. Anyone with a Radicle identity can open an
issue or a patch. The GitHub mirror takes no issues or pull requests.

If you don't have a Radicle identity, you can reach us at
<a href="mailto:contact@weforge.build">contact@weforge.build</a>.

## Report a problem or propose a change

Open an issue on Radicle to report a problem or suggest a change. For a
bug, tell us what you did, what you expected, and what happened. For a
proposal, tell us what you want to change and why.

If you've made the change, open a patch on Radicle. Describe what it does
and how you checked it. If it resolves an issue, write
`Resolves issue <issue ID>.` in the patch description.

We may add commits on top of yours and publish them as a new revision
of the same patch. If you have more work to do, start from the latest
revision.

[Radicle's guide to issues and patches](https://radicle.dev/guides/user#2-collaborating-the-radicle-way)
explains how to open issues and work with patches. Our repository ID is
`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`.

## Prepare a change

You can get a checkout with Git alone, without credentials.

```sh
git clone https://seed.weforge.build/z2LuffJQq988nTwt4xePkdaD8kpYE.git
```

On x86-64 Linux, with Nix flakes enabled, run `nix flake check` from
the repository root. On other systems, the command can report success
while skipping all of our checks. Tell us in the patch how you tested
your change.

Include an architecture decision record (ADR) in the same patch if
someone who later encounters your decision would need to know why you
made it to avoid undoing it. This applies to decisions about the public
API and its compatibility guarantees, dependencies, how packages divide
responsibility, and conventions that others must follow. A choice
confined to one package needs no ADR. [ADR 0001](docs/adr/0001-record-architecture-decisions.md)
gives the criteria and the format.

If the decision binds more than one WeForge repository, cite the record
in [weforge-commons](https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY)
or propose one there.

## What happens to a patch

When we take up a patch, we look at the code, tests, documentation,
and commit history together. We may ask you to revise the patch or
rebase it onto the latest `main`.

We review changes before merging, including changes we add ourselves.
If a rebase required resolving conflicts, we review the result again.

We run `nix flake check` on the final version and read the diff against
`main`. We merge by fast-forwarding `main` to the patch's last commit
on Radicle, preserving the authorship of your commits.

Once Radicle records the merge, we mark the issues the patch resolves
as solved. Our [delivery procedure](docs/delivery.md) describes how we
install and verify the change.

## License

This repository is licensed under the MIT License. See [LICENSE](LICENSE).
