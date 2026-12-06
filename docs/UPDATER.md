
# Desktop updates

The app checks for updates on launch and every 12 hours. Users install from Settings when an update is available. Air-gap mode disables the update check.

The Windows publish workflow uploads the full and update installers to the public releases repository. It publishes the update manifest after the installer and signature are available, then marks the update release as latest. The manifest contains the version and the signed MSI URL in the `windows-x86_64` entry.

Current clients read `https://github.com/Lukem121/voicegecko-releases/releases/latest/download/latest.json`directly. The static site redirects legacy updater requests to the same manifest. The installed app still validates the signature against its configured updater public key.

Before a production cutover, verify both the direct manifest and the legacy URL from the previous installed version. Confirm the previous app offers an upgrade and that the current app correctly reports that it is up to date.
