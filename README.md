# Coding Buddy 🦀

Plugin Claude Code untuk belajar **Rust**, **matematika**, dan **fisika**. Kamu bertanya di terminal
Claude Code; penjelasan muncul di **papan web lokal**, dibacakan dengan suara (TTS browser), dan
dilengkapi visual animasi:

- **Memori Rust**: stack & heap langkah demi langkah (`let`, `mut`, move, Copy, `&`/`&mut`, drop)
- **Grafik**: fungsi, titik, vektor, hover untuk membaca nilai
- **Simulasi fisika**: gerak parabola, bandul, pegas, orbit (dengan readout langsung)
- **Kode** dengan baris yang disorot

## Syarat

- Claude Code (terbaru)
- **Rust** (`rustup`, https://rustup.rs) dengan `cargo` di PATH. Server dibangun dari source saat
  pertama kali dipakai (sekitar 1–3 menit, sekali saja).
- Browser modern (Chrome/Edge untuk suara terbaik; suara bahasa Indonesia tergantung OS).

## Instal

Di Claude Code:

```
/plugin marketplace add nasyihulwan/coding-buddy
/plugin install coding-buddy@coding-buddy
```

Lalu restart Claude Code. Sesi pertama menjalankan `cargo build` (hook SessionStart). Kalau server
`buddy` gagal tersambung karena build belum selesai, tunggu sebentar lalu jalankan `/mcp` dan
reconnect `buddy`.

Alternatif dari shell:

```
claude plugin marketplace add nasyihulwan/coding-buddy
claude plugin install coding-buddy@coding-buddy
```

## Pakai

```
/coding-buddy:buddy ownership di Rust
/coding-buddy:buddy turunan dan garis singgung
/coding-buddy:buddy gerak parabola
```

Papan terbuka di `http://127.0.0.1:7878/` (port berikutnya kalau terpakai). Klik
**Aktifkan suara** sekali agar browser boleh membacakan teks. Pilih suara dan kecepatan di header.

## Pengaturan (env var)

| Variabel | Fungsi |
| --- | --- |
| `CODING_BUDDY_PORT` | Port awal papan (default `7878`) |
| `CODING_BUDDY_NO_BROWSER` | Jangan buka browser otomatis |
| `CODING_BUDDY_LOG` | Level log ke stderr (default `info`) |

## Struktur

```
.claude-plugin/marketplace.json     marketplace (repo ini)
plugins/coding-buddy/
  .claude-plugin/plugin.json
  .mcp.json                         MCP server "buddy" (cargo run)
  hooks/hooks.json                  SessionStart: cargo build
  skills/buddy/                     /coding-buddy:buddy
  skills/tutor-rules/               aturan mengajar (otomatis)
  skills/lesson-format/             format papan & visual (otomatis)
  server/                           Rust: rmcp (stdio) + axum WebSocket + web UI
```

## Rencana fase 2

Input suara (bicara langsung ke Claude) lewat Claude Code channels, saat ini masih research preview.

## Lisensi

MIT
