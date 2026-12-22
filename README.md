# Semoga Makmur Mobile (Tauri v2 — iOS & Android)

Wrapper mobile berbasis **Tauri v2** yang membungkus UI webapp lama (`https://app.infiapp.my.id` atau XAMPP lokal) untuk **Android** dan **iOS**.

## Fitur yang Sudah Disiapkan
- **Splash & Pengaturan Server** (`src/index.html`): otomatis mengarah ke `https://app.infiapp.my.id`, bisa diganti ke IP XAMPP lokal (`http://192.168.x.x`).
- **Remote Capabilities** (`src-tauri/capabilities/default.json`): mengizinkan `app.infiapp.my.id` dan IP lokal mengakses plugin native Tauri.
- **Bridge Native Otomatis** (`src-tauri/src/lib.rs` via `on_page_load`):
  - `window.InfiNativeScanner` terhubung ke `tauri-plugin-barcode-scanner` (dipakai langsung oleh `mobile-scanner.js`).
  - `navigator.geolocation` terhubung ke `tauri-plugin-geolocation`.
  - Otomatis menambah class `.ios-pwa` saat berjalan di iOS.
- **CI/CD GitHub Actions** (`.github/workflows/build.yml`): build `.apk` (Android) dan `.ipa` unsigned (iOS).

## Prasyarat Lokal
- Node.js 20+
- Rust (`rustup` + target Android/iOS)
- Android Studio / Android SDK + NDK (untuk build Android)
- Xcode 15+ (khusus macOS, untuk build iOS)

## Perintah Build
```bash
npm install

# Android
npm run android:init
npm run android:build

# iOS (macOS)
npm run ios:init
npm run ios:build
```
