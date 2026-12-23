# Releasing Nimbra

A release is one command on the maintainer's Mac:

```sh
./scripts/release 0.2.0
```

It writes the version and the changelog, tags the release and pushes the tag. From there GitHub builds everything from
that tag: the Mac app on GitHub's Macs (`.github/workflows/macos.yml`), Windows (`windows.yml`) and Linux
(`linux.yml`). Each signs what it built, attests where it was built, and adds it to the GitHub Release. The Mac build
waits for your approval before it signs anything. Nothing is released by pushing to `main`; only a `v*` tag releases,
and only the maintainer pushes one.

Every file a release ships can be traced to the commit it was built from: see [Verifying a download](#verifying-a-download).

## One-time setup

### On your Mac

1. **The GitHub CLI**, signed in: `gh auth login`. The script tags, pushes and follows the build with it (and, for
   `--local`, updates Homebrew).
2. **For `--local` only** (building on your Mac instead, see [Building on your Mac](#building-on-your-mac)):
   Xcode 26, the Developer ID Application certificate in the login keychain, a notarytool profile and
   `~/.config/nimbra/build.env` and `oauth.env`, as described there.

### On GitHub

**Who can release.** A release starts from a `v*` tag, and the ruleset **"Release tags: admins only"** (Settings ›
Rules › Rulesets) lets only repository admins create, move or delete one; the maintainer is the only admin. Everyone
else with write access is refused when they push one.

**Where the keys are.** Every signing key lives in a protected **environment** (Settings › Environments), never as a
repository secret, so only the job that signs can read it, and only for a release:

| Environment | Used by | Its secrets |
| --- | --- | --- |
| `macos-release` | `macos.yml` › `sign` | the Developer ID and the notary key (below) |
| `windows-release` | `windows.yml` › `publish` | `NIMBRA_WINDOWS_UPDATE_KEY` |
| `linux-release` | `linux.yml` › `publish` | `NIMBRA_APT_SIGNING_KEY`, `NIMBRA_WINDOWS_UPDATE_KEY` |
| `homebrew-tap` | `macos.yml` › `homebrew` | `HOMEBREW_TAP_DEPLOY_KEY` |

Each has:

- **Deployment branches and tags:** only tags matching `v*` (and, for `macos-release`, the branch `main`, for a
  [test run](#try-it-first)). A pull request, a branch or a fork can't reach their secrets, even with a changed
  workflow.
- **Required reviewer:** the maintainer. Each of those jobs waits until you approve it in its run's page (Review
  deployments). A release asks four times: macOS first, Windows and Linux when their builds are done, and Homebrew
  once the Mac release is out.

The secrets:

| Secret | Environment | What it is |
| --- | --- | --- |
| `MACOS_CERTIFICATE_P12` | macos-release | The Developer ID Application identity (certificate and private key) for team `62TSR9B3L6`, with Apple's intermediate, as a base64 `.p12` |
| `MACOS_CERTIFICATE_PASSWORD` | macos-release | That `.p12`'s password |
| `APPLE_API_KEY_P8` | macos-release | An App Store Connect API key with the **Developer** role: the text of its `AuthKey_<id>.p8` |
| `APPLE_API_KEY_ID` | macos-release | Its key ID |
| `APPLE_API_ISSUER_ID` | macos-release | The issuer ID shown above the keys |
| `NIMBRA_WINDOWS_UPDATE_KEY` | windows-release, linux-release | The Ed25519 private key (PEM) that signs the Windows installer's and the Linux tarball's and AppImage's update feeds; its public half is `UPDATE_KEY` in `src/update.rs` |
| `NIMBRA_APT_SIGNING_KEY` | linux-release | The OpenPGP private key (`DFD9 A1F5 CE28 3D88 4C38 6096 E9C5 9CB2 22B3 28D5`) that signs the .rpm packages and the APT, DNF and pacman repositories; its public half is `linux/nimbra-archive-key.asc` |
| `HOMEBREW_TAP_DEPLOY_KEY` | homebrew-tap | The private half of a deploy key (Ed25519) on [nimbra-mail/homebrew-tap](https://github.com/nimbra-mail/homebrew-tap) with write access, and on no other repository. To replace it, make a new key pair, add the public half to the tap (Settings › Deploy keys, Allow write access), set this secret from the private half and delete the old key |

The maintainer keeps a copy of the last two off the repo, in `~/.config/nimbra/` (`windows-update-key.pem`,
`apt-signing-key.asc`, mode 600). GitHub never shows a secret again, so that copy is the only way to put one back.

The builds use repository secrets, which aren't signing keys: `NIMBRA_GOOGLE_CLIENT_ID`,
`NIMBRA_GOOGLE_CLIENT_SECRET`, `NIMBRA_MICROSOFT_CLIENT_ID` (the [sign-in clients](#sign-in-clients)) and
`NIMBRA_POSTHOG_KEY` (see Telemetry in [privacy.md](privacy.md)).

#### Adding or replacing the certificate

From the Mac that has the certificate, with Keychain Access asking you to allow the export:

1. Export the identity as a `.p12` with a strong password. Only the **Developer ID Application** one: in Keychain
   Access › login › My Certificates, select it (with its key) and File › Export Items. Add Apple's "Developer ID
   Certification Authority" intermediate if you can (`security find-certificate -c "Developer ID Certification
   Authority" -p`), so the runner has the whole chain.
2. Upload both, without them ever being printed:

   ```sh
   base64 -i DeveloperID.p12 | tr -d '\n' | gh secret set MACOS_CERTIFICATE_P12 --env macos-release
   gh secret set MACOS_CERTIFICATE_PASSWORD --env macos-release   # asks for it
   ```

3. Delete the `.p12` file.

The certificate expires after five years (Apple Developer › Certificates shows when). Make a new one there, export it
the same way, and replace both secrets. Apps signed before keep working: their signature is timestamped.

#### Adding or replacing the notary key

1. In [App Store Connect](https://appstoreconnect.apple.com) › Users and Access › Integrations › **Team Keys**, generate
   a key named "Nimbra notarization" with the **Developer** role (it can notarize, nothing that changes the account).
2. Download `AuthKey_<id>.p8`. Apple offers it **once**.
3. Upload it with its key ID and the issuer ID shown above the list:

   ```sh
   gh secret set APPLE_API_KEY_P8 --env macos-release < AuthKey_<id>.p8
   gh secret set APPLE_API_KEY_ID --env macos-release --body <key id>
   gh secret set APPLE_API_ISSUER_ID --env macos-release --body <issuer id>
   ```

4. Delete the `.p8` file.

If a key may have leaked, revoke it in the same page and make a new one: nothing else changes.

#### Putting back the Windows and Linux keys

From the copies in `~/.config/nimbra/`, without printing them:

```sh
gh secret set NIMBRA_WINDOWS_UPDATE_KEY --env windows-release < ~/.config/nimbra/windows-update-key.pem
gh secret set NIMBRA_WINDOWS_UPDATE_KEY --env linux-release   < ~/.config/nimbra/windows-update-key.pem
gh secret set NIMBRA_APT_SIGNING_KEY    --env linux-release   < ~/.config/nimbra/apt-signing-key.asc
```

To check a copy is the key in use: `openssl pkey -in ~/.config/nimbra/windows-update-key.pem -pubout` must end in the
bytes of `UPDATE_KEY` (`41ec2d10…9ea4`), and the OpenPGP key's fingerprint must be `DFD9…28D5`.

**Replacing them is not like the Apple keys.** Installed apps trust these two by their public halves, so a new one
reaches people only through an update signed with the old one:

- **The update key:** release a version with the new public key in `UPDATE_KEY`, signed with the old key; switch the
  secret to the new key only for the release after. If the old key is lost or leaked, Windows PCs and Linux tarballs
  and AppImages have to install the next version by hand once.
- **The packages' key:** publish the new public key in `linux/` and on nimbra.me/apt beside the old one, ship a
  release whose .deb and .rpm add it, then sign with the new one. If the old key leaked, say so on the website and
  in the release notes, since people's systems trust it until they remove it.

## What the command does

`./scripts/release <version>` goes through these steps and stops at the first problem. Nothing is committed or pushed
until the checks pass and the notes are written (the version in `Cargo.toml` is put back if it stops).

1. **Checks** that you're on `main`, it's clean (except `CHANGELOG.md`) and up to date with GitHub, CI passed for
   this commit, the version is newer than the last release, and `gh` works.
2. **Changelog.** If `CHANGELOG.md` already has a section for the version, it's used as it is. If not, one is drafted
   from the commits since the last release, `feat:` under New and `fix:`/`perf:` under Fixed, and the script waits
   for you to edit it (it opens `$EDITOR` if set).
3. **Version.** Sets it in `Cargo.toml`, `Cargo.lock` and the Linux metainfo.
4. **Commit and tag.** Commits `chore(release): <version>`, tags `v<version>` (its message says alpha or beta), and
   pushes both.
5. **The build on GitHub.** The tag starts the three release workflows. The script follows the macOS one and prints
   its address: **approve it there** (Review deployments › macos-release). It then:
   - **builds** `Nimbra.app` for Apple silicon and for Intel Macs, unsigned, in a job with no signing key (the crates'
     build scripts run there, so they never see it);
   - **signs** both with the Developer ID (hardened runtime, secure timestamp: `scripts/sign-macos.sh`) in a keychain
     made for the run, **notarizes and staples** them and their disk images with the API key
     (`scripts/notarize-macos.sh`), and checks them with Gatekeeper, all through `scripts/build-macos-release.sh`;
   - **attests** the disk images (`actions/attest-build-provenance`): a signed record, kept by GitHub, of the
     workflow, the commit and the tag each was built from;
   - **publishes** the GitHub Release `v<version>` with `Nimbra-<version>.dmg`, a copy named `Nimbra.dmg`,
     `latest.json`, the Intel Macs' `Nimbra-Intel-<version>.dmg`, a copy named `Nimbra-Intel.dmg` and
     `latest-intel.json`, and `SHA256SUMS.txt`, with
     the changelog section as its notes.

   The Windows and Linux workflows build at the same time, then wait for that release (up to four hours, in a job
   of their own). Once it is out, their `publish` jobs ask for your approval too (windows-release, linux-release:
   open their runs in the Actions tab), then attest and attach their installers, packages and update feeds, and add
   theirs to `SHA256SUMS.txt`, one after the other. The whole Mac build takes about 45 minutes.
6. **Homebrew.** Once the release is out, the workflow's `homebrew` job (after your approval, homebrew-tap) sets the
   new version, the DMG's SHA-256 and the oldest macOS in `Casks/nimbra.rb` of
   [nimbra-mail/homebrew-tap](https://github.com/nimbra-mail/homebrew-tap), commits `chore: nimbra <version>` and
   pushes it with the tap's deploy key, so `brew install --cask nimbra-mail/tap/nimbra` installs the new version. An
   alpha or beta is left out. With `--local` the script does it instead, with your own `gh` sign-in; if that fails,
   the release is still out and it prints the lines to set by hand.

If you close the terminal while it waits, the release still happens: approve the runs on GitHub. A release isn't
complete until all four are approved: without Windows's and Linux's, the release has only the Mac files, and without
Homebrew's, `brew` still installs the last version.

### Try it first

Before relying on the workflow (the first time, or after changing it or a secret), run it by hand on `main`:

```sh
gh workflow run macos.yml --ref main
```

Approve it when it asks. It builds, signs, notarizes and attests, and keeps the disk images as the run's artifact
(`nimbra-macos-release`), but publishes nothing. Download and open them to check:
`gh run download <run> -n nimbra-macos-release`.

`--skip-ci` skips the CI check, for when CI is down and you've run the checks yourself.

### The changelog

Write each user-facing change under `## [Unreleased]` at the top of `CHANGELOG.md` as it lands. The release turns
that section into `## [<version>] - <date>` and uses it as the release notes; without one it drafts the notes from the
`feat`, `fix` and `perf` commits since the last release, for you to review.

### Alpha and beta

```sh
./scripts/release 0.1.0 --alpha
```

marks the GitHub Release as a pre-release titled "Nimbra 0.1.0 alpha" (`--beta` for a beta): the tag's message says so,
and the workflow reads it. The version stays a plain
`0.1.0`, as macOS wants numbers only in an app's version. A pre-release is not what GitHub's "latest release" links
point to, so the README links to the Releases page.

### Updates

Each release also gets a `latest.json` (its version, the DMG's address and SHA-256, and the release page). The website
serves the newest release's copy, alphas included, at `https://nimbra.me/releases/latest.json`, and release builds of
the app check it (`src/update.rs`). A release reaches installed apps within a few minutes of being published and an app
check after that. Only builds made with `NIMBRA_RELEASE=1` know the address; any other build never updates.

The app installs an update only when the download's SHA-256 matches `latest.json`, it is signed by a Developer ID of
team `62TSR9B3L6`, and Apple notarized it. Where it was built doesn't matter to it: a disk image the workflow made and
one made on your Mac pass the same checks.

### Sign-in clients

A release build includes the Google and Microsoft OAuth clients, so that people who download Nimbra can add those
accounts without setting up their own. The workflows pass them from the repository secrets; a `--local` build reads
the three `NIMBRA_*_CLIENT_*` lines from `~/.config/nimbra/oauth.env`. `scripts/bundle-macos.sh` stops a release build
(`NIMBRA_RELEASE=1`) that has any of them missing. None of them is secret (Google treats a desktop app's client
secret as public, and sign-in uses PKCE), but they still stay out of the repo.

## Verifying a download

Anyone can check that a file from a release was built by this repo's workflows from the tagged source, not on someone's
computer:

```sh
gh attestation verify Nimbra-0.2.0.dmg --repo nimbra-mail/desktop
```

It prints the workflow, the commit and the tag the file came from. The same works for `Nimbra-Setup-<version>.exe`, `Nimbra-Portable-<version>.zip`, the
`.deb`, `.rpm`, `.AppImage` and tarballs. On a Mac, `spctl --assess --type open --context context:primary-signature -v
Nimbra-0.2.0.dmg` also shows Apple's notarization, and `SHA256SUMS.txt` in each release lists every file's checksum.

The mail engine, [nimbra-core](https://github.com/nimbra-mail/core), is part of the same build: `Cargo.lock` pins it
to a release tag of that repo, or a merged commit by its hash between core releases (CI rejects anything else), so the
commit a download names also fixes the engine's source.

Releases made before the workflow (0.x up to the first built on GitHub) were built on the maintainer's Mac and have no
attestation.

## Building on your Mac

`--local` builds, signs and notarizes on your Mac instead of GitHub's, before anything is committed, and publishes the
release from there: for when GitHub's Macs can't, or to test the build itself. Its disk images have no attestation, so
prefer the workflow.

```sh
./scripts/release 0.2.0 --local          # build here, then commit, tag and publish
./scripts/release 0.2.0 --dry-run        # build here and stop: the notarized DMGs are in dist/
```

`--skip-intel` leaves the Intel Macs' build out of a local release. It needs, on that Mac:

1. **Xcode 26** (for the icon compiler and `notarytool`).
2. **The Developer ID Application certificate** for team `62TSR9B3L6`, in the login keychain.
   `security find-identity -v -p codesigning` should list `Developer ID Application: Luan Gjokaj (62TSR9B3L6)`.
3. **A notarytool profile** for the same team, saved in the keychain:

   ```sh
   xcrun notarytool store-credentials nimbra --apple-id <your Apple ID> --team-id 62TSR9B3L6
   ```

   It asks for an app-specific password (appleid.apple.com › Sign-In and Security › App-Specific Passwords).
   `xcrun notarytool history --keychain-profile nimbra` should then work. `scripts/notarize-macos.sh` uses the API
   key instead when `NIMBRA_NOTARY_KEY`, `NIMBRA_NOTARY_KEY_ID` and `NIMBRA_NOTARY_ISSUER` are set.
4. **`~/.config/nimbra/build.env`** and **`~/.config/nimbra/oauth.env`** (mode 600, never in the repo):

   ```sh
   # build.env
   NIMBRA_POSTHOG_KEY=phc_…        # the PostHog project key; release builds carry it (see Telemetry in docs/privacy.md)
   NIMBRA_NOTARY_PROFILE=nimbra    # the notarytool profile above (default: nimbra)
   ```

The build (`scripts/build-macos-release.sh`, the same the workflow runs) makes `Nimbra.app`
(`scripts/bundle-macos.sh`), signs, notarizes and staples it, packs `Nimbra-<version>.dmg` (`scripts/dmg-macos.sh`: it
opens on the Inbox zero sky, `assets/dmg/background.png` and `@2x`, laid out by `scripts/dmg-settings.py` with
[dmgbuild](https://dmgbuild.readthedocs.io), installed once into `~/.cache/nimbra`, by the versions and hashes in
`scripts/dmg-requirements.txt`), signs, notarizes and staples that
too, and checks both with Gatekeeper; then the same for Intel Macs (`NIMBRA_MAC_TARGET=x86_64-apple-darwin`, with
rustup's toolchain, since Homebrew's Rust builds only for this Mac). The Intel build reads its own feed,
`latest-intel.json`, straight from the newest release, and under Rosetta the main one instead (`src/update.rs`). It is
not on Homebrew. Export `NIMBRA_PROVISIONING_PROFILE` first to ship notifications that show the sender in place of the
app's icon ([Developing](development.md#building)); the workflow doesn't embed one.

## Versions

Nimbra follows [semantic versioning](https://semver.org). You pick the number:

| Since the last release | Example |
| --- | --- |
| Only fixes | 0.2.0 → 0.2.1 |
| Anything new | 0.2.1 → 0.3.0 |
| Something that breaks (a changed data format, a removed feature) | 0.3.0 → 0.4.0 while on 0.x, then 1.0.0 → 2.0.0 |

## Writing the changelog

`CHANGELOG.md` is what users read, and it becomes the release notes. Each release is a `## [x.y.z] - YYYY-MM-DD`
section with `### New`, `### Changed` and `### Fixed`, each only when it has something. Use "New", never "Added": the
words are for the people reading the release notes.

- One line per change, in user words: what a person notices, not what the code does.
  "Snoozed threads show when they come back", not "add snooze_chip to list.rs".
- Lead with the change in bold when it matters most: `- **Block senders.** Their mail goes straight to Blocked.`
- Add the issue or pull request number where it helps: `(#42)`.
- Credit contributors. When a merged pull request's author is anyone other than the owner (`luangjokaj`), its line
  ends with a thanks linking their GitHub profile, by their login: `Thanks, [slukedev](https://github.com/slukedev).`
  `gh pr view <number> --json author` shows the author. The credit stays when the release turns Unreleased into a
  version.
- Leave out internal changes (refactors, CI, docs) and fixes for bugs that never shipped.

The draft from commits is a starting point. Rewrite its lines the way you'd tell a friend what changed.

## Downloads

Every release has `Nimbra.dmg`, and `Nimbra-Intel.dmg` for Intel Macs. For a link that always gets the newest version, alphas and
betas included, use the website's:

```
https://nimbra.me/download
```

It redirects to the newest release's DMG, found the same way as the update feed. GitHub's
`/releases/latest/download/Nimbra.dmg` (and `Nimbra-Intel.dmg`) skips pre-releases, so it only
works once there is a stable release.

## When something goes wrong

- **A workflow waits.** It needs your approval: open the run (the script prints the macOS one's address; Windows and
  Linux are in the Actions tab) › Review deployments › its environment › Approve and deploy.
- **The Mac's "Publish the release" was cancelled.** Rerun it alone (`gh run rerun <run> --failed`): it uses the
  signed disk images the run already made. If a Windows or Linux publish job is stuck waiting, cancel that run first,
  and rerun it the same way once the release is out.
- **"Push declined" for a tag.** Only admins can push `v*` tags (the "Release tags: admins only" ruleset).
- **Apple rejects the app.** The `sign` job's log has Apple's. The usual causes are a binary signed without the
  hardened runtime or a timestamp, or a certificate other than the Developer ID.
- **Notarization can't sign in** (`401`, "invalid credentials"). The API key was revoked or its secrets don't match:
  make a new one ([Adding or replacing the notary key](#adding-or-replacing-the-notary-key)).
- **"No Developer ID Application identity"**. The certificate secret is missing, expired or another certificate:
  replace it ([Adding or replacing the certificate](#adding-or-replacing-the-certificate)).
- **The workflow failed after the tag was pushed.** Fix the cause (a secret, a flaky runner) and re-run the failed
  jobs: `gh run rerun <run> --failed`. A re-run publishes the release if it isn't out yet, or replaces the Mac files
  in it (keeping the Windows and Linux lines in `SHA256SUMS.txt`). If GitHub's Macs can't build it at all, delete the
  tag (`git push --delete origin v<version>`, `git tag -d v<version>`) only if nothing was published, revert the
  release commit, and release with `--local`.
- **The notary profile doesn't work** (`--local`). Run `xcrun notarytool history --keychain-profile nimbra`; if it
  fails, save the profile again. The keychain item can't be read while the screen is locked.
- **A release went out broken.** Don't delete or move its tag. Fix the problem and release the next patch version.

## Updating WebKit on Linux

The Linux packages carry their own WPE WebKit, which shows every email, so keep it current: move to a new version when
[wpewebkit.org](https://wpewebkit.org/release/) announces one, above all for its security advisories (WSA). A release
never builds WebKit: it downloads the build `linux/wpe.lock` pins and checks its SHA-256, so forgetting this breaks
nothing, it only leaves people on the older WebKit.

1. `scripts/wpe-bump.sh source <version>` (for example `2.56.1`): checks the tarball's signature and writes its version
   and SHA-256 to the lock. Commit and push it on a branch.
2. `scripts/wpe-bump.sh build`: runs the `wpe` workflow on that branch (about two hours, on GitHub's free runners),
   waits for it, and pins the two builds it published as the pre-release `wpe-<version>-<build>`. Commit the lock and
   open a pull request; its Linux checks run the AppImage on Debian, Fedora, openSUSE and Arch with the new WebKit.
3. Merge it, and release as usual.

A change to WebKit's build options or patches (`linux/wpewebkit/`, `patches/wpewebkit-*.patch`) needs a new build
number for the same version: raise `build` in the lock, then step 2. How the build works:
[platforms.md](platforms.md#wpe-webkit).

## Later

- **Attesting nimbra-core's releases** in its own repo, for those who use the engine on its own.
