<div align="center">
    <img src="./packaging/icon.svg" alt="Patchbay icon" width="112" height="112">
    <h1>Patchbay</h1>
    <p><strong>The right microphone, speakers and display controls, one click from the menu bar.</strong></p>
    <p>
        <a href="./docs/guide.md">Guide</a> ·
        <a href="https://github.com/x-ryoppippi/patchbay/releases/tag/nightly">Download</a> ·
        <a href="./docs/development.md">Development</a>
    </p>
    <picture>
        <source media="(prefers-color-scheme: dark)" srcset="./docs/images/picker-dark.png">
        <img src="./docs/images/picker-light.png" alt="Patchbay with input gain under the input list and output volume under the output list" width="360">
    </picture>
</div>

## Why Patchbay

- **Always the right device.** Switch inputs and outputs yourself, or let your priority order choose.
- **Bluetooth without the detour.** Connect paired headphones and speakers with a double-click.
- **Your monitor, too.** Volume, brightness and resolution from the panel or the Mac’s hardware keys.
- **Know when you are heard.** A brief alert when a microphone, or optionally a speaker, starts being used.
- **Keyboard first.** Switch, reorder and adjust without reaching for the mouse.

## Install

```sh
brew install --cask x-ryoppippi/tap/patchbay@nightly
```

Requires an Apple silicon Mac running macOS 26 or later. You can also download the signed and notarised DMG or ZIP from the [nightly prerelease](https://github.com/x-ryoppippi/patchbay/releases/tag/nightly) and move the app to Applications, or [build it from source](./docs/development.md).

When upgrading from Device Switcher, quit the old copy once before opening Patchbay. The apps use different bundle IDs. On first launch, Patchbay copies your priorities and remembered display audio levels from `~/Library/Application Support/Audio Switcher` into `~/Library/Application Support/Patchbay`. It keeps any settings already in Patchbay and retries failed copies on the next launch. The originals remain available if you return to the previous version.

Everything else is in the [user guide](./docs/guide.md). The [responsiveness design](./docs/performance.md) and [release process](./docs/releasing.md) are documented alongside it.

Built in Rust with [Rune](https://github.com/anomalyco/rune). [MIT licence](./LICENSE).
