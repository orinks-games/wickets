# TestFlight builds

`.github/workflows/ios-testflight.yml` builds Wicket's for iPhone and iPad
and, when asked, uploads the build to TestFlight. It runs only by hand.
`docs/ios.md` covers the iOS build itself and the gestures.

| | |
| --- | --- |
| App name | Wicket's |
| Bundle ID | net.orinks.wickets |
| App Store Connect app | 6840618562 |
| Team | Joshua Tubbs, team ID GANLL6R3Q9 |
| Channel | beta |
| Testers | the Internal group only |

## Running it

Actions, iOS TestFlight, Run workflow, or:

```sh
gh workflow run ios-testflight.yml -R orinks-games/wickets                    # verify only
gh workflow run ios-testflight.yml -R orinks-games/wickets -f upload=true     # upload
gh workflow run ios-testflight.yml -R orinks-games/wickets -f upload=true -f build_number=42
```

- `upload` is off by default. Off is a verification run: it checks the
  secrets, imports the certificate, finds the profile, builds with the
  overlay, signs, and keeps the `.ipa` as a run artifact for one day.
  Nothing is sent to Apple.
- `upload=true` also sends the `.ipa` to App Store Connect. The Internal
  group gets every uploaded build once Apple has processed it. The workflow
  never adds a build to an external group and never submits one for beta
  review; do that by hand in App Store Connect if it is ever wanted.
- `build_number` is optional. Without it the build number is the highest
  one already uploaded plus 1.

The version is the workspace version in `Cargo.toml`, cut to three numbers.
Upload runs wait for each other; a run in flight is never cancelled.

## What the run does

1. Checks that every secret is set and that `APPLE_TEAM_ID` is GANLL6R3Q9.
2. Checks out the overlay with `WICKETS_SECRETS_DEPLOY_KEY`, at the commit
   in `.github/overlay-ref` if that file exists, installs it and sets
   `WICKETS_MODE=full`, as `release.yml` does.
3. Installs the `hearken` CLI at the Hearken commit `Cargo.toml` pins.
4. Imports the Apple Distribution certificate into a keychain made for the
   run, and stops unless it holds an `Apple Distribution` identity of team
   GANLL6R3Q9.
5. Runs `hearken release wickets --ios` with `WICKETS_CHANNEL=beta`, and
   `--upload` on an upload run. Hearken finds the active App Store profile
   for the bundle ID that names the certificate, and makes a profile only
   when none is active. It never makes or revokes a certificate.
6. Checks the signed app's bundle ID and team, then deletes the keychain,
   the key file and the profile.

## Secrets

Repository secrets of `orinks-games/wickets`:

| Secret | What it is | Set |
| --- | --- | --- |
| `ASC_KEY_ID` | App Store Connect API key ID | yes |
| `ASC_ISSUER_ID` | App Store Connect issuer ID | yes |
| `ASC_KEY_P8_BASE64` | The API key's `.p8` file, base64 | yes |
| `APPLE_TEAM_ID` | GANLL6R3Q9 | yes |
| `HEARKEN_SEAL_SECRET` | The seal key for saved records, the one `release.yml` uses | yes |
| `WICKETS_SECRETS_DEPLOY_KEY` | Read-only deploy key for the overlay | yes |
| `HEARKEN_TOKEN` | Read access to Hearken. Optional while Hearken is public | not a repository secret |
| `IOS_DISTRIBUTION_P12_BASE64` | The team's existing Apple Distribution certificate and its private key, as a `.p12`, base64 | no |
| `IOS_DISTRIBUTION_P12_PASSWORD` | The `.p12`'s password | no |

The last two are the ones Freight Fate's TestFlight workflow uses, and the
same certificate signs both apps. Copy them from where Freight Fate's were
made:

```sh
# On the Mac whose keychain holds the certificate: export it from Keychain
# Access as distribution.p12, then
openssl pkcs12 -in distribution.p12 -nodes -out distribution.pem
openssl pkcs12 -export -legacy -in distribution.pem -out distribution-legacy.p12
base64 -i distribution-legacy.p12 | gh secret set IOS_DISTRIBUTION_P12_BASE64 -R orinks-games/wickets
gh secret set IOS_DISTRIBUTION_P12_PASSWORD -R orinks-games/wickets
rm distribution.pem distribution-legacy.p12
```

`-legacy` matters: the runner's keychain refuses the newer encryption.
Do not make a new certificate for this. A team has a small number of
distribution certificates, and revoking one breaks every app signed with
it.

The API key needs the App Manager role, or Admin, to read profiles and
upload builds.

## Building a signed copy on a Mac

```sh
rustup target add aarch64-apple-ios
python3 tools/overlay.py
WICKETS_MODE=full WICKETS_CHANNEL=beta hearken release wickets --ios \
  --sign-identity="Apple Distribution: Joshua Tubbs (GANLL6R3Q9)" --profile=Wickets.mobileprovision
```

That writes `dist/wickets-<version>-ios.ipa` and uploads nothing. Add
`--upload`, with `ASC_KEY_ID`, `ASC_ISSUER_ID` and `ASC_KEY_PATH` set, to
send it. The seal key must be where `hearken release` finds it, as for a
desktop release (`docs/releasing.md`).

## What has not been run

The workflow has not run on GitHub yet: the two certificate secrets are
missing. Signing with the distribution certificate, the profile lookup,
the build-number lookup and the upload have not run against Apple.
