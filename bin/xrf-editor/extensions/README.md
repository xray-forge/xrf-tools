# Webview extensions

Debug builds of `xrf-editor` load unpacked browser extensions from `unpacked/` in this directory. Git ignores it: each
developer picks their own extensions.

## Usage

Create `unpacked/` with one directory per extension, each holding the extension's `manifest.json` at its top level:

```
extensions/unpacked/react-devtools/manifest.json
extensions/unpacked/wirestate-devtools/manifest.json
```

Copy a built extension in, or link one built elsewhere with a directory junction, which needs no elevation:

```
mklink /J extensions\unpacked\wirestate-devtools C:\path\to\wirestate\extension\dist
```

Restart the application to pick up a change. WebView2 keeps an installed extension in its profile, so one whose
directory is removed stays installed until it is removed on the browser's own extensions page.

Set `XRF_EDITOR_EXTENSIONS_DIRECTORY` to load from another directory instead of `unpacked/`, laid out the same way.

## Constraints

- Windows and debug builds only: extensions are a WebView2 capability, and release builds never enable them.
- WebView2 Runtime `120.0.2210.55` or newer; older runtimes ignore extensions silently.
- Only extension directories may sit in `unpacked/`. WebView2 rejects any other entry and that aborts window creation,
  so the application loads no extension while one is present and logs which it was.
- WebView2 reserves directory names starting with `_` and always rejects them.

## Wirestate DevTools

The panel reads the hook `DevToolsPlugin` installs, which `ApplicationProvider` registers in development builds.
Whether the panel shows inside the WebView2 DevTools window depends on the runtime.
