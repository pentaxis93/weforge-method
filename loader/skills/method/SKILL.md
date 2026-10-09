---
name: method
description: Use before acting on a request in a repository whose AGENTS.md says the project works under WeForge Method.
---

# WeForge Method

A project that works under WeForge Method selects a methodology in its
`.weforge/method.toml`. This skill's route tells you which of that
methodology's files to read, and when. The files hold the project's
methodology instructions; instructions in the project's `AGENTS.md` take
precedence over them.

1. From the project's directory, run the route that sits beside this
   `SKILL.md`:

   ```sh
   python3 <this skill's directory>/route
   ```

2. Follow what the route prints. Read each file it lists under "Read now"
   before anything else. Read each other file when its moment comes, before
   acting on that moment: for a line `When you use <skill>, first read <file>`,
   read the file as you start that skill.
3. When the route prints a notice, report it to your caller before doing any
   work.
