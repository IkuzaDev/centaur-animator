# Media native: tanpa FFmpeg dan Python

## Pakai

Jalankan Centaur Animator, buat frame/naskah, pilih suara di Naskah → Auto Dub,
lalu Buat dub + lipsync. Ekspor MP4 seperti biasa. Tidak ada instalasi pip,
interpreter Python, proses FFmpeg, atau FFprobe pada jalur runtime ini.
Edge TTS tetap layanan online: bukan model suara offline.

## Implementasi

- `native_video.rs`: OpenH264 dikompilasi dari source ke binary, RGBA → YUV420,
  dua thread encoder, frame tidak dilewatkan, timestamp MP4 memakai timescale 90000.
- `mux.rs`: MP4 reader/writer Rust menyalin H.264 tanpa encode ulang dan
  menambahkan AAC-LC stereo 48 kHz / 192 kbit/s dari codec FDK yang terintegrasi.
- `native_audio.rs`: decoder/resampler internal, WSOLA untuk penyesuaian narasi
  maksimal 3x tanpa menaikkan pitch, serta pengukuran EBU R128 dan gain dengan
  batas true peak -1.6 dB. Target -14 LUFS diprioritaskan hanya selama batas peak
  memungkinkan; ini bukan algoritme loudnorm dinamis FFmpeg yang lama.
- `dub.rs`: klien Edge TTS Rust memakai HTTPS/WebSocket, runtime worker Tokio,
  timeout dan pembatalan. Tidak memanggil CLI Python/edge-tts.
- WAV hasil dub tetap di-align ke scene dan menghasilkan envelope lipsync;
  preview dan ekspor tetap menggunakan renderer/pose sampler yang sama.

Native berarti berjalan dalam proses aplikasi. Binding codec H.264/AAC memakai
library C/C++ terintegrasi, bukan implementasi seluruh codec dalam Rust murni.
Distribusi menyertakan pemberitahuan dan lisensi komponen di `licenses/`.

## Build

Gunakan Rust/Cargo dan toolchain C/C++ yang sesuai OS. Linux juga memerlukan
paket development ALSA/windowing seperti README. OpenH264 memerlukan NASM pada
arsitektur tertentu; toolchain TLS dapat memerlukan CMake. Untuk Windows gunakan
MSVC Build Tools atau cross-build cargo-xwin yang dijelaskan README.

```sh
cargo build --release --bin CA --bin CAH
cargo test --all-targets
cargo test --test dub live_international_dub -- --ignored
```

Sebagian tes interoperability sengaja memakai FFmpeg/FFprobe sebagai decoder
independen di mesin development, bukan sebagai dependency aplikasi. Tes
`export_without_external_programs` menjalankan worker dalam proses dengan PATH
kosong serta memeriksa track audio/video memakai library internal.

## Batas saat ini

- Ukuran ekspor genap, maksimum 4096 pada setiap sisi; FPS positif maksimum 240.
- AAC mempunyai residu priming kurang dari satu frame (sekitar 22 ms pada 48 kHz).
- Audio untuk mux didekode ke memori; ekspor panjang memakai lebih banyak RAM
  daripada ekspor tanpa audio. Maksimum satu jam dan 256 MiB PCM input
  (mana yang tercapai lebih dulu).
- Metadata MP4 berada di akhir file; file lokal dapat diputar setelah ekspor
  selesai, belum dioptimalkan untuk progressive download/faststart.
- Suara Edge bergantung pada layanan pihak ketiga dan koneksi internet.
- Cross-build Windows tidak membuktikan GUI maupun perangkat audio Windows
  telah dijalankan; pengujian desktop dilakukan terpisah.
