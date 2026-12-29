# Third-party software

Hinagata itself is under the [MIT License](LICENSE). It is built with the libraries in `Cargo.lock`, and every one of them has a license that `deny.toml` accepts.

**Before the first release** this file needs the full texts of those licenses, because the program contains the code. `cargo about` collects them.

## Used directly

| Library | License | What for |
|---|---|---|
| [gpui-kit](https://github.com/longbridge/gpui-kit) | Apache-2.0 | The window |
| [Lucide](https://lucide.dev) | ISC | The icons, inside of `gpui-kit-assets` |
| [rfd](https://github.com/PolyMeilex/rfd) | MIT | The dialogs for files |
| [serde](https://github.com/serde-rs/serde), [serde_json](https://github.com/serde-rs/json) | MIT OR Apache-2.0 | The settings file and the theme |
| [windows-sys](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Language and text size of Windows |

In the AppImage for Linux are also libxkbcommon, libxkbcommon-x11 and libxcb-xkb (MIT and similar licenses) and the [AppImage runtime](https://github.com/AppImage/type2-runtime). Their texts are beside this file in there.
