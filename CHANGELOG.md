## 1.4.0
- Auto-detect VS Code, Cursor, Antigravity, and Antigravity IDE integrated terminals to emit `vscode://` / `cursor://` / `antigravity://` / `antigravity-ide://` hyperlinks with line numbers, added `--hyperlink` flag, URL-encoded link paths, and moved trailing padding outside OSC 8 hyperlinks.
- Added `-v` / `--version` flag.

## 1.3.0
- Rewrote git blame parsing to be more efficient and robust, using `--porcelain` and batching TODOs by file.

## 1.2.0
- Renamed executable to `yot`, for brevity.
- Fixed path parsing on Windows.
- Added `--width` arg to set the output width (useful in non-interactive terminals).

## 1.1.0
- Stats line before output (mean/median age).
- Added `--json` output option.
- Added `--reverse` arg to show newest todos instead of oldest.

## 1.0.0
- Initial release.
