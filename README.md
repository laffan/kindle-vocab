# Kindle Vocab

A local Tauri 2 desktop library for words looked up on a Kindle. Search by word or book, sort by date or alphabetically, and see the latest recorded sentence and title.

## Run from source

Install Node.js, Rust stable and the [Tauri prerequisites for your OS](https://v2.tauri.app/start/prerequisites/). From the repository root run

```sh
npm ci
npm run tauri dev
```

Use `npm run tauri build` for a release build.

## Import

Leave the app open and connect your Kindle via USB. The app checks mounted drives on startup and every three seconds for `system/vocabulary/vocab.db`. It imports once per connection. Disconnect for at least three seconds before reconnecting.

For MTP devices or other setups without a mounted drive, copy the database to your computer if accessible and select **Import file**. Some devices hide the system folder. The app expects the Kindle WORDS, LOOKUPS and BOOK_INFO tables.

A temporary local copy is read using SQLite and removed after import. The app keeps one entry per spelling and language, with the newest lookup context. Removing words from your Kindle leaves your library intact. Data stays in `library.sqlite` under the OS local app data directory for `com.laffan.kindlevocab`. The file contains plain text, including book excerpts.

## Test

Run the importer test without a device or desktop dependencies.

```sh
cargo test --manifest-path src-tauri/library/Cargo.toml
node --check ui/app.js
```
