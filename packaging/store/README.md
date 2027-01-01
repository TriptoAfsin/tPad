# Microsoft Store

The **Release** workflow makes two packages, `tPad_1.1.0.0_x64.msix` and `tPad_1.1.0.0_arm64.msix`, in the artifacts `store-x64`
and `store-arm64`. They aren't on the releases page: the Store signs them, and until then Windows won't install them.

The Store doesn't take versions that start with 0, so the first number is one higher there: tPad 0.1.0 is 1.1.0.0.

## The first time

1. Open a developer account at [Partner Center](https://partner.microsoft.com/dashboard) and reserve the name **tPad**.
2. Under **Product identity** it shows three values. Put them in the repository as variables:

   ```sh
   gh variable set STORE_NAME -b "<Package/Identity/Name>"
   gh variable set STORE_PUBLISHER -b "<Package/Identity/Publisher, starting with CN=>"
   gh variable set STORE_PUBLISHER_NAME -b "<Package/Properties/PublisherDisplayName>"
   ```

3. Run `gh workflow run release.yml`, download both store artifacts, and add both packages to one submission.
4. Fill in the listing from [listing.md](listing.md).
5. It asks why tPad needs `runFullTrust`: *"tPad is a desktop program. It opens and saves text files wherever the user picks them."*

## Every update

Raise the version in `rune/Cargo.toml`, release as usual, and add the two new packages to a new submission.

## What differs in the Store version

- Notes are in `%LOCALAPPDATA%\Packages\<package>\LocalState\tPad`. On its first start it copies the notes of a tPad installed with the
  setup program, and leaves the originals.
- **Uninstalling it deletes its notes**, as Windows does with every Store app. The setup program's version keeps them.
- Windows adds the file types itself, all but `.js` and the few others it keeps for itself.
