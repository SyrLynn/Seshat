<p align="center"><img src="assets/icon.png" width="128" alt=""></p>

# Seshat

A font viewer for Windows, laid out like the system's Character Map, with adjustable sizes for both the characters and a sample text. It is named after Seshat, the ancient Egyptian goddess of writing, mathematics and measurement.

[繁體中文](#繁體中文)

![Seshat main window: font list at the top, character grid in the middle, sample text below](docs/screenshot-en.png)

## Download

Get the zip from [Releases](https://github.com/SyrLynn/Seshat/releases), extract it and run `seshat.exe`. No installation is needed.

## Features

- **Font list**: every installed font, with each style (bold, italic, …) as its own entry, searchable by Chinese or English name.
- **Character grid**: only the characters the font really has, at 8–200 px.
- **Sample text**: type any text and see it in the chosen font, at its own size.
- **Character details**: click a character for its Unicode code point and name, and copy the code (such as `U+0041`). Double-click to add it to the sample text.
- Characters the font lacks appear as its missing-glyph symbol, usually a box, never in another font.
- Color emoji, kerning and ligatures.
- Interface in English (default) and Traditional Chinese.

## Limitations

- Windows only.
- Variable fonts are shown in their default style only.
- `.fon` bitmap fonts are not supported.
- Characters above U+FFFF, such as most emoji, show their code but no name.

## Building

You need [Rust](https://rustup.rs/) 1.95 or later (MSVC toolchain) and the Windows SDK.

```sh
cargo build --release
```

Then run `target/release/seshat.exe`, a single file that needs no installation.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

---

## 繁體中文

Windows 字體查看工具，布局參考系統的「字元對應表」，字元和文字的顯示大小都可以調整。名稱取自古埃及掌管文字、數學與量測的女神 Seshat。

![Seshat 主畫面：上方是字型選單，中間是字元格，下方是文字展示](docs/screenshot-zh.png)

### 下載

到 [Releases](https://github.com/SyrLynn/Seshat/releases) 下載 zip，解壓縮後執行 `seshat.exe`，不需安裝。

### 功能

- **字型選單**：列出所有已安裝的字型，粗體、斜體等樣式各列一項，可用中文或英文名稱搜尋。
- **字元格**：只列出字型真正包含的字元，大小 8～200 px。
- **文字展示**：輸入一段文字，直接以所選字型顯示，大小另外調整。
- **字元資訊**：點選字元會顯示 Unicode 代碼與名稱，並可複製代碼（例如 `U+0041`）。按兩下可把字元加入文字。
- 字型沒有的字顯示為該字型的缺字符號（通常是方框），不會換成別的字型。
- 支援彩色 emoji、字距調整與連字。
- 介面語言：English（預設）、繁體中文，從右上角的 Language 選單切換。

### 限制

- 只支援 Windows。
- 可變字型只顯示預設樣式。
- 不支援 `.fon` 點陣字型。
- U+FFFF 以上的字元（例如多數 emoji）只顯示代碼，沒有名稱。

### 建置

需要 [Rust](https://rustup.rs/) 1.95 以上（MSVC 工具鏈）與 Windows SDK。

```sh
cargo build --release
```

完成後執行 `target/release/seshat.exe`。它是單一執行檔，不需安裝。

### 授權

可任選 [Apache License 2.0](LICENSE-APACHE) 或 [MIT](LICENSE-MIT) 其中一種授權使用。

除非你另外聲明，你提交給本專案的貢獻（依 Apache-2.0 授權的定義）都採用上述雙重授權，不附加其他條款。
