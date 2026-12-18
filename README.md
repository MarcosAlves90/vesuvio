# Vesuvio

<img src="assets/vesuvio.svg" width="112" height="112" alt="Vesuvio erupting volcano icon">

Vesuvio makes recently copied text and images searchable from the macOS menu bar. Preview an item and put it back on the clipboard without leaving your workflow.

![Illustrated Vesuvio demo: open clipboard history, search for a PNG, preview the image, and copy it again to paste it.](assets/vesuvio-demo.gif)

- **Find what you copied:** filter clipboard history by plain text or image format.
- **Preview before copying:** view full text or a larger image, and pin the preview when you need it.
- **Copy it again:** restore the selected item to the clipboard and paste it in the destination app as usual.

## Install

Download the [Apple Silicon release and SHA-256 checksum](https://github.com/MarcosAlves90/vesuvio/releases), or build from a local checkout on macOS 14 or later with stable Rust and Apple’s Command Line Tools:

```sh
./build.sh
```

The script runs the Rust tests, builds the native app, and prints the path to `Vesuvio.app`. Move the whole bundle to Applications before opening it. The distributed and local builds are ad hoc signed, not Apple-notarized.

Open Vesuvio, then copy some text or an image. It runs in the menu bar, does not import the clipboard item that was present at launch, and does not start at login automatically.

## Use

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

## Privacy

- **Memory by default.** History is limited to 100 items and 48 MiB of clipboard data. Text entries are limited to 64 KiB and images to 12 MiB. Image dimensions are also capped.
- **Persistence is opt-in.** **Save History on This Mac** stores history in `~/Library/Application Support/Vesuvio/history.v1`. The file has user-only permissions but is not encrypted by Vesuvio. Turning the setting off stops future saves without deleting the existing file.
- **Pause when copying sensitive material.** Vesuvio skips known concealed or transient pasteboard types, but ordinary clipboard text may contain passwords or other secrets. Pausing does not erase earlier entries.
- **No account or sync.** Vesuvio does not transmit your history and does not import another clipboard manager’s saved history.

## Troubleshooting

- **History is empty:** Make sure **Pause Capture** is off, then copy new plain text or an image. Copying a file in Finder is not the same as copying its image data.
- **The keyboard shortcut does not open the panel:** Try the menu bar icon. Another app may already be using the shortcut.
- **Saved history did not appear after re-enabling persistence:** If a saved file already exists, Vesuvio preserves it. Quit and reopen Vesuvio to load it.

## Development

Built with Rust and native macOS UI in Swift and AppKit. See [Contributing](CONTRIBUTING.md) for build checks and commit signing, and [Architecture](docs/architecture.md) for the Swift/Rust boundary and history storage.

Vesuvio is licensed under the [MIT License](LICENSE).

## Related tools

[Monteblanc](https://github.com/MarcosAlves90/monteblanc) turns local dictation into text and can optionally rewrite it before you paste.
