# AURA — fork optimasi spek Fero

Basis awal: AURA v1.1.6 (cfe9f74), fork larp/VODKA untuk GTX 16 / DXR 1.0 dengan software ray tracing (`LARP_SOFT_RT`).
Referensi upstream: VODKA v0.9.2 (330ec30) untuk frame pacing, diagnostik hitch, profil mod, dan benchmark VIrage. Perbedaan kedua pohon saat dicek 24 Des 2026: 508 berkas, jadi penggabungan dilakukan selektif per fitur, bukan merge borongan.

## Spek target pertama
- Xeon E3-1230 V3 (4-core/8-thread, AVX2), RAM 16 GB dual-channel, GTX 1660 Super 6 GB, SSD NVMe 500 GB.
- Profil Series S, output 1080p, FSR dikunci, frame generation mati untuk angka native.

## Urutan kerja
1. Build AURA v1.1.6 tanpa perubahan di Windows dan buktikan hasilnya sama kelasnya dengan rilis resmi (baseline). Syarat build runtime: Rust sesuai `rust-toolchain.toml` (1.98.1, target x86_64-pc-windows-msvc), Visual Studio Build Tools C++ x64 + Windows SDK, DirectX Shader Compiler x64. Launcher Tauri menambah Node.js 24, pnpm 11, WebView2; NSIS hanya untuk installer.
2. Kunci protokol benchmark: save/rute sama, shader cache hangat, catat fps rata-rata, 1% low, 0.1% low, frame time p99, hitch >50/100 ms, VRAM/RAM puncak, suhu, crash.
3. Preset AURA 6 GB di launcher/settings: FSR, crowd/traffic/draw_scale, tekstur, cardBudget/streamBudget, worker CPU 4-core, peringatan RAM/pagefile.
4. Optimasi satu variabel per build. Patch diterima bila fps rata-rata naik >=5% atau 1% low naik >=10% atau hitch berat turun jelas, tanpa regresi visual besar dan tanpa crash 15 menit.
5. Port selektif perbaikan VODKA v0.9.2 yang belum ada di AURA (terutama frame pacing dan diagnostik hitch), selalu A/B terhadap baseline.
6. Baru turun ke GPU lebih kentang setelah 1660 Super stabil.

## Aturan
- Tidak membundel file game, save, cache shader, atau aset game. Binary yang dibagikan wajib disertai source sesuai GPL-3.0.
- Setiap build diberi identitas commit; hasil benchmark selalu menyebut basis + commit + driver + setting.
