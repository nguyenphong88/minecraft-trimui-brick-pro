# BrickRust release to SD

The owner requests copying each completed build to the attached Trimui card. No background service. Finish validation, archive audit and overlay check on E: before installation.

From rust-native, run py -3.14 -B -X utf8 scripts/install_verified_sd.py after generating CHECKPOINT.json and reports/vNNN-final-audit.json and vNNN-merge-check.json for the release. This applies only to the verified release, never intermediate builds.

If no matching card is mounted, retain the release on E: and report that installation was skipped. If multiple cards, unexpected changes, a new file layout or a version gap prevent the automated check, verify the target and actual upgrade manifest separately before any write. Preserve user data. Write only inside Apps/BrickRust on the SD. Back up to private/ on E:, verify all hashes before and after, and retain the per-release SD verification report. A successful copy does not establish hardware acceptance.
