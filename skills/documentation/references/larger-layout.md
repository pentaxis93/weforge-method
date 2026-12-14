# The larger layout

A flat `docs/` lets readers scan the file names and open the one they need.
When readers can no longer find the right document by name, group the
documents by the reader's need, following Diátaxis.

```
docs/
  README.md        index: what each part holds, and where to start
  tutorials/       lessons that take a newcomer to a working result
  how-to/          steps for a reader with a task to finish
  reference/       exact behavior, for a reader who needs to look it up
  explanation/     reasons and relationships, for a reader who wants to understand
  adr/             decision records
```

When adopting this layout, add the index and create only the directories
the project has documents for. Move each document into the part that serves
its reader, and update every link to it in the same change. A maintained
specification, such as a protocol specification, an API contract or a schema,
is reference.

## Sort by the reader's need

The four kinds differ by what the reader is doing: learning or working, doing or
understanding. A tutorial serves a newcomer learning by doing. A how-to guide
serves a reader at work with a task to finish. Reference serves a reader at work
who needs an exact fact. Explanation serves a reader who wants to understand why
the project is the way it is.

In the tree, each document serves one need. A how-to guide that stops to
teach, or a reference page that argues a case, serves neither reader: move the
teaching into a tutorial or an explanation, and link to it.

Structure follows content. Sort the documents the project has, and create no
directory to fill: a project without a tutorial has no `tutorials/`.
