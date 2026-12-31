# Security and privacy

Use the latest release. Report a security issue through
[private vulnerability reporting](https://github.com/CBoYXD/aula-studio/security/advisories/new)
when available. If the form is unavailable, open an issue requesting a
private contact method. Keep technical details out of that issue.

Include the version, platform, connection type, affected feature and a
minimal example using fictional settings. Remove personal paths, identifiers,
profiles, macro contents and recordings.

## Local data

- Profiles contain key mappings. Backups may also include macros stored on
  the device. Treat these JSON files as sensitive. Only import files you
  trust and inspect the draft before applying it.
- The macro recorder accepts events from the focused editor while recording.
  The visual key tester keeps positions until the test ends or focus changes.
  Live audio effects analyze the playback monitor locally.
- Setting an effect as the desktop default registers a player under your
  user account. Remove it with `aula anim clear`.
- Run the app as an ordinary desktop user. On Linux, the supplied udev rules
  grant access to the active session for the listed device IDs. Avoid
  system-wide write permission on HID devices.

## Downloads

Compare each download with the release's `SHA256SUMS`. A matching digest
detects corruption. It does not authenticate the publisher. Windows
binaries have no code-signing certificate. The release workflow builds from
a version tag, tests each archive and publishes the two builds together.
