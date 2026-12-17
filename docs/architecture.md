# Architecture

Vesuvio is a native macOS app with a Rust history engine and no third-party runtime dependencies.

| Path | Responsibility |
| --- | --- |
| [`App/Vesuvio.swift`](../App/Vesuvio.swift) | Menu bar, popup, global hotkey, pasteboard access, and image previews |
| [`App/Core.h`](../App/Core.h) | C interface connecting Swift to the Rust static library |
| [`src/lib.rs`](../src/lib.rs) | Entry validation, history limits, deduplication, and on-disk serialization |
| [`App/Info.plist`](../App/Info.plist) | macOS bundle configuration and application version |
| [`build.sh`](../build.sh) | Tests, native linking, bundle assembly, and local signing |

## Clipboard data flow

1. The app checks the pasteboard change count on a timer. The engine serializes pasteboard work and access to the Rust core on a background queue, then publishes rows to AppKit on the main thread.
2. The Swift layer rejects known concealed or transient types and selects a supported representation for the first item. It validates image types and dimensions through Image I/O before passing bytes to Rust. It does not evaluate HTML or resolve external image references.
3. The Rust core deduplicates identical captured items, moves recaptured items to the front, and evicts the oldest items when count or byte limits are reached.
4. The popup filters the in-memory rows. Previewing an image decodes a thumbnail of the first frame; copying a result writes the stored representation back to the pasteboard.

## Persistence and recovery

The application starts with in-memory history unless persistence is enabled. When saving, Rust writes a versioned snapshot to a user-only temporary file and renames it over the previous snapshot after flushing. On read, it rejects malformed or oversized snapshots. If an existing file cannot be read, Vesuvio does not silently overwrite it.

The history file is not an interchange format, and permission-based protection does not encrypt its contents. See [Privacy and history](../README.md#privacy-and-history) for user-facing behavior.
