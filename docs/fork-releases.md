# Tsopic desktop releases

[Windows x64 installer](https://github.com/Tsopic/nimbra-desktop/releases/latest/download/Nimbra-Setup.exe) · [Apple silicon ZIP](https://github.com/Tsopic/nimbra-desktop/releases/latest/download/Nimbra-macos-arm64.zip) · [SHA-256 checksums](https://github.com/Tsopic/nimbra-desktop/releases/latest/download/SHA256SUMS.txt)

These builds use Nimbra's usual installation and mail data locations. Installing over an existing copy can replace it. Windows may warn about the unsigned installer. The Mac app is ad hoc signed and has no Apple notarization. Download updates from [Releases](https://github.com/Tsopic/nimbra-desktop/releases). The fork ships without in-app updates or bundled Google and Microsoft OAuth credentials.

The repository owner can push to main or manually run **Desktop release** on main. The workflow verifies the pinned engine, builds and tests both platforms, checks the Windows installation and removal, and verifies the Mac bundle. When both jobs pass and the commit still heads main, it publishes a release tagged with the first 12 characters of the commit. Repeating a successful run keeps the existing release. Linux packages are manual builds.

Workflows run only for the owner on this repository's main branch. Pull requests never start builds. Build jobs have read-only repository access. Only the job that publishes the verified packages can write releases.
