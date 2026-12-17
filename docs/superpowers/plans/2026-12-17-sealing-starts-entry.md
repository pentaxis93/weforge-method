# Start Wheel entries from the sealing

The design is in [ADR 0045](../../adr/0045-start-wheel-entries-from-the-sealing-and-field-notes-close.md).
The city reads both acts and starts the existing entry routine once.

1. Add the `wheel-entries` case in `src/wake/wheel.rs`. Gate it on the
   configured Wheel checkout and circle checkout. List completed archives
   and read package names without unpacking. Read the circle's pushed
   main at one Git revision and match the package name by the sealing's
   slug rule. Probe the wear and Field Notes close. Test absent, exact,
   edited, and explicitly absent Field Notes.
2. Use the existing sweep mail and nudge path for missing gates and
   ambiguous archives. Create one labeled bead per casting, record its
   charge, assign it, and invoke the existing city hand command. Retry
   from the bead after an interruption. Check that the selected archive,
   casting, and working remain tied together in the charge.
3. In the Wheel repository, have the circle record the explicit close as
   part of its own closing. Extend sparse intake and document verification
   before merge and publication. Keep the assigned archive available
   through publication and the live notice. Retire only with circle
   clearance. Exercise the craft check and the intake and close checks.
4. Run WeForge Method's locked flake checks and the Wheel's unlocked
   repository checks. Obtain a cross-family review of both changes, then
   open their Radicle patches. Merge the Wheel's craft outside circle
   hours and confirm both patch heads in canonical main. Enable the
   sweep only after the system build and city pin agree.
