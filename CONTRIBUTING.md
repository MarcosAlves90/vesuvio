# Contributing to Vesuvio

## Build and test

From the repository root, run:

```sh
./build.sh
```

The script checks Rust formatting, runs the Rust tests offline, builds the native app, and verifies the app bundle's local code signature. Its last line is the full path to the built bundle.

In a graphical macOS session, run the native self-test with that bundle path:

```sh
"/path/to/Vesuvio.app/Contents/MacOS/Vesuvio" --self-test
```

The self-test checks the menu bar popup, search, keyboard navigation, first-click copying, delayed and pinned previews, narrow-display layout, clipboard format round-trips, and rejection of unsupported or concealed content. It uses synthetic data and a private pasteboard, not the general clipboard. For a manual UI check with sample data and no general clipboard access, use `--demo` instead.

For changes to clipboard behavior, also test copying plain text and a non-sensitive image from another app and pasting them back. The native self-test does not exercise the global hotkey, macOS permission prompts, or the source app's pasteboard behavior.

## Submitting changes

- Keep UI strings, documentation, and commit messages in English.
- Use your personal GitHub identity and sign every commit with a signing key registered to that account. Check that GitHub shows **Verified** after pushing. The app bundle's local code signature is separate from Git commit signing.
- Describe observable behavior changes and list the checks you ran. When sharing screenshots or diagnostic material, use sample clipboard content rather than your real history.

## Updating the icons

The [application and README icon](assets/vesuvio.svg) share one source. The [menu bar glyph](assets/vesuvio-menu.svg) uses a simplified monochrome silhouette so macOS can tint it. After editing either SVG, run `./scripts/regenerate-icons.sh` on macOS with ImageMagick installed and commit the updated resources in `App/Resources/`. ImageMagick is not required to build or run Vesuvio.
