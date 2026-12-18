<img src="assets/vesuvio.svg" width="112" height="112" alt="Vesuvio volcano icon" />

# Vesuvio

Vesuvio is a macOS menu bar app for retrieving recently copied text and images. Open the history, search for an item, and copy it back to the clipboard without leaving your workflow. History stays in memory unless you choose to save it on your Mac.

![Illustrated Vesuvio demo: open clipboard history, search for a PNG, preview the image, and copy it again to paste it.](assets/vesuvio-demo.gif)

## Quick start

**Requirements:** macOS 14 or later, a current stable Rust toolchain with Cargo, and Apple's Command Line Tools or Xcode.

Build from a local checkout:

```sh
./build.sh
```

The script runs the Rust tests, builds the native app, and prints the path to `Vesuvio.app` on its last line. Move the whole app bundle to your Applications folder before opening it; the build output is temporary. The bundle is ad hoc signed for local use, not notarized for distribution.

Open the app, then copy some text or an image to start a history. Vesuvio does not import the clipboard item that was present at launch. It runs in the menu bar and does not start at login automatically.

## Use the clipboard history

| Action | Control |
| --- | --- |
| Open the history | Click the menu bar icon or press **Control + Option + Command + V** |
| Filter | Type part of the text or an image format such as `PNG` |
| Navigate results | Press **Up Arrow** or **Down Arrow** |
| Copy a result | Click it, press **Return** on the selected row, or press **Command + 1–9** |
| Preview an item | Hover over a row briefly to show its preview. Scroll long text inside the preview. |
| Keep the preview open | Click the pin beside the options button. The preference is remembered next time. |
| Close the panel | Press **Escape** or click outside |
| Open settings | Click the ellipsis in the panel or right-click the menu bar icon |

The preview appears beside the list when there is room, or below it on narrower displays. Hovering does not copy anything. Copying a result puts it back on the clipboard. Paste it in the destination app as usual; Vesuvio does not send keystrokes to other apps.

Vesuvio captures plain text and directly copied **PNG, JPEG, TIFF, and HEIC** images. Image previews are downscaled, but copying an image back restores its original bytes. Vesuvio does not open files or fetch image URLs. If an app provides both rich text and a plain-text representation, Vesuvio can save the plain text, not the formatting. It handles only the first item in a multi-item clipboard.

## Privacy and history

- **Memory by default.** History is limited to 100 items and 48 MiB of clipboard data. Text entries are limited to 64 KiB and images to 12 MiB. Image dimensions are also capped.
- **Persistence is opt-in.** **Save History on This Mac** stores history in `~/Library/Application Support/Vesuvio/history.v1`. The file has user-only permissions but is not encrypted by Vesuvio. Turning the setting off stops future saves without deleting the existing file.
- **Pause when copying sensitive material.** Vesuvio skips known concealed or transient pasteboard types, but ordinary clipboard text may contain passwords or other secrets. Pausing does not erase earlier entries.
- **No account or sync.** Vesuvio does not transmit your history and does not import another clipboard manager’s saved history.

## Troubleshooting

- **History is empty:** Make sure **Pause Capture** is off, then copy new plain text or an image. Copying a file in Finder is not the same as copying its image data.
- **The keyboard shortcut does not open the panel:** Try the menu bar icon. Another app may already be using the shortcut.
- **Saved history did not appear after re-enabling persistence:** If a saved file already exists, Vesuvio preserves it. Quit and reopen Vesuvio to load it.

## Development

See [Contributing](CONTRIBUTING.md) for build checks and commit signing, and [Architecture](docs/architecture.md) for the Swift/Rust boundary and history storage.
