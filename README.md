# Vesuvio

A local clipboard history manager for macOS. Its Rust core limits, deduplicates, and serializes clipboard history. A native Swift/AppKit interface provides the menu bar popup, search, and keyboard controls. Vesuvio uses no third-party libraries and does not render HTML.

## Use Vesuvio

- Open **Vesuvio.app**, then copy text or an image. Vesuvio does not collect whatever was already on the clipboard when it started.
- Open the history from the clipboard icon in the menu bar or press **Control + Option + Command + V**. Search by text or image format, use the arrow keys to navigate, and press Return, click an item, or use Command + 1–9 to copy it. Paste in the destination app as usual. The popup closes when it loses focus or you press Escape. Open options from the ellipsis button or by right-clicking the menu bar icon.
- Copied PNG, JPEG, TIFF, and HEIC images retain their original bytes. The preview shows a downscaled first frame. A link, a file selected in Finder, or an HTML image reference is not treated as image data.
- History stays in memory by default, up to 100 items and 48 MiB. Vesuvio skips clipboard items marked as concealed or transient, but does not detect all sensitive text. Use **Pause Capture** to stop collecting new items.
- To keep history across sessions, enable **Save History on This Mac**. The file is restricted to the current user, but Vesuvio does not encrypt it. Turning this setting off stops future saves without deleting the existing file.
- Vesuvio does not change Maccy or import its history. It does not start automatically at login.

## Build and test

Run `./build.sh` on a Mac with Rust and the Apple Command Line Tools. The script builds a locally signed app without notarizing or distributing it. In a graphical session, run `Vesuvio.app/Contents/MacOS/Vesuvio --self-test` from the build output to test the popup, search, image preview, and round-trips on a private test pasteboard. The `--demo` option uses sample content and does not access the general clipboard.

## Contributing

Sign every Git commit with a signing key registered to your GitHub account. Use your personal GitHub identity in this repository.
