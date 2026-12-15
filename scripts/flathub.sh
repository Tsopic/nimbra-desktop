#!/usr/bin/env bash
# Makes the files of Nimbra's Flathub repo (github.com/flathub/com.riangle.nimbra) for a
# release that is already tagged:
#
#   scripts/flathub.sh <version> <folder>
#
#   <folder>/com.riangle.nimbra.yml   linux/com.riangle.nimbra.yml, built from the release's
#                                     tag and commit instead of the folder on disk, and with
#                                     the Google and Microsoft sign-in clients
#   <folder>/cargo-sources.json       every crate in that tag's Cargo.lock, for the offline
#                                     build Flathub requires
#   <folder>/wpewebkit/nimbra.cmake   that tag's WPE WebKit options, which the manifest's
#                                     wpewebkit module reads
#
# The sign-in clients are public in that repo, on purpose: Flathub builds from public files
# only, and an app installed on a computer cannot keep a secret (Google and Microsoft treat
# such clients as public; PKCE is what protects a sign-in). They are the same ones every
# release binary carries. The usage counts' key is not added: a Flathub build sends none,
# and it has no update feed (Flathub updates it).
#
# The clients come from the environment or, as in scripts/bundle-linux.sh, from
# ~/.config/nimbra/oauth.env. The crates' list is made with flatpak-cargo-generator, pinned
# below, in a virtual environment of its own under ~/.cache/nimbra.
set -euo pipefail
cd "$(dirname "$0")/.."

GENERATOR_COMMIT=9d86d336a39b9af38b86f114b6ce5820fe260f91
APP_ID=com.riangle.nimbra

version="${1:?usage: flathub.sh <version> <folder>}"
out="${2:?usage: flathub.sh <version> <folder>}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "error: not a version: $version" >&2; exit 1; }
tag="v$version"

git fetch --quiet origin "refs/tags/$tag:refs/tags/$tag" 2>/dev/null || true
commit="$(git rev-parse --verify -q "$tag^{commit}")" || { echo "error: no tag $tag" >&2; exit 1; }

OAUTH_ENV="${HOME}/.config/nimbra/oauth.env"
oauth_value() {
  sed -n "s/^[[:space:]]*$1[[:space:]]*=[[:space:]]*//p" "$OAUTH_ENV" 2>/dev/null | head -1 | tr -d '"'
}
google_id="${NIMBRA_BUILTIN_GOOGLE_CLIENT_ID:-$(oauth_value NIMBRA_GOOGLE_CLIENT_ID)}"
google_secret="${NIMBRA_BUILTIN_GOOGLE_CLIENT_SECRET:-$(oauth_value NIMBRA_GOOGLE_CLIENT_SECRET)}"
microsoft_id="${NIMBRA_BUILTIN_MICROSOFT_CLIENT_ID:-$(oauth_value NIMBRA_MICROSOFT_CLIENT_ID)}"

mkdir -p "$out"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

# The manifest: the dev one, from the tag, with its source and the clients changed.
git show "$tag:linux/$APP_ID.yml" >"$scratch/manifest.yml"
python3 - "$scratch/manifest.yml" "$out/$APP_ID.yml" "$tag" "$commit" \
  "$google_id" "$google_secret" "$microsoft_id" <<'PY'
import re, sys
src, dst, tag, commit, google_id, google_secret, microsoft_id = sys.argv[1:8]
for name, value in [("Google client id", google_id), ("Google client secret", google_secret),
                    ("Microsoft client id", microsoft_id)]:
    # Plain YAML scalars only: nothing that could end the string or start another key.
    if not re.fullmatch(r"[A-Za-z0-9._-]+", value):
        sys.exit(f"error: the {name} is empty or has characters it should not")
text = open(src).read()

# The dev manifest's notes are about building it from a checkout; this one says what it is.
body = text[text.index("app-id:"):]
header = (
    "# Nimbra, made by scripts/flathub.sh in github.com/nimbra-mail/desktop for each release:\n"
    "# edit that repo's linux/com.riangle.nimbra.yml, not this file.\n"
    "#\n"
    "# The Google and Microsoft sign-in clients are public on purpose: an app installed on a\n"
    "# computer cannot keep a secret, and every release binary carries the same ones.\n"
)

old_source = re.search(r"      - type: dir\n        path: \.\.\n        skip:\n(?:          - .*\n)+", body)
if not old_source:
    sys.exit("error: the dev manifest's `type: dir` source has changed")
body = body.replace(old_source.group(0),
    "      - type: git\n"
    "        url: https://github.com/nimbra-mail/desktop.git\n"
    f"        tag: {tag}\n"
    f"        commit: {commit}\n", 1)
body = re.sub(r"      # The repo as it is on disk\. For Flathub, .*\n(?:      #.*\n)*", "      # The release's tag.\n", body, count=1)

anchor = '    CARGO_NET_OFFLINE: "true"\n'
if body.count(anchor) != 1:
    sys.exit("error: the dev manifest's build env has changed")
body = body.replace(anchor, anchor +
    "    # The sign-in clients, as in every release build (see the top of this file).\n"
    f'    NIMBRA_BUILTIN_GOOGLE_CLIENT_ID: "{google_id}"\n'
    f'    NIMBRA_BUILTIN_GOOGLE_CLIENT_SECRET: "{google_secret}"\n'
    f'    NIMBRA_BUILTIN_MICROSOFT_CLIENT_ID: "{microsoft_id}"\n', 1)
open(dst, "w").write(header + body)
PY

# The crates.
venv="${XDG_CACHE_HOME:-$HOME/.cache}/nimbra/flathub-venv"
tools="${XDG_CACHE_HOME:-$HOME/.cache}/nimbra/flatpak-builder-tools"
if [ ! -x "$venv/bin/python" ]; then
  python3 -m venv "$venv"
  "$venv/bin/pip" install --quiet aiohttp tomlkit
fi
if [ "$(git -C "$tools" rev-parse HEAD 2>/dev/null)" != "$GENERATOR_COMMIT" ]; then
  rm -rf "$tools"
  git clone --quiet https://github.com/flatpak/flatpak-builder-tools.git "$tools"
  git -C "$tools" checkout --quiet "$GENERATOR_COMMIT"
fi
git show "$tag:Cargo.lock" >"$scratch/Cargo.lock"
"$venv/bin/python" "$tools/cargo/flatpak-cargo-generator.py" "$scratch/Cargo.lock" \
  -o "$out/cargo-sources.json"

# WPE WebKit's options, beside the manifest as in linux/ (a tag from before WPE has none).
if git cat-file -e "$tag:linux/wpewebkit/nimbra.cmake" 2>/dev/null; then
  mkdir -p "$out/wpewebkit"
  git show "$tag:linux/wpewebkit/nimbra.cmake" >"$out/wpewebkit/nimbra.cmake"
  echo "$out/wpewebkit/nimbra.cmake"
fi

echo "$out/$APP_ID.yml"
echo "$out/cargo-sources.json"
